use crate::{extractors::AuthUser, state::AppState};
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
};
use chrono::{DateTime, Utc};
use roomly_common::{AppError, AppResult};
use roomly_media_control::MediaJoinCredentials;
use roomly_room::{CreateInviteInput, CreateRoomInput, ParticipantRole, Room, RoomMode};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, atomic::Ordering};
use uuid::Uuid;

#[derive(Deserialize)]
pub struct CreateRoomBody {
    pub title: String,
    pub mode: RoomMode,
    pub max_participants: Option<i32>,
    pub chat_enabled: Option<bool>,
    pub recording_enabled: Option<bool>,
    pub scheduled_start_at: Option<DateTime<Utc>>,
}

#[derive(Deserialize)]
pub struct StartRoomBody {
    pub preferred_region: Option<String>,
}

#[derive(Deserialize)]
pub struct SetRoleBody {
    pub role: ParticipantRole,
}

#[derive(Deserialize)]
pub struct HandRaiseBody {
    pub raise: bool,
}

#[derive(Deserialize)]
pub struct ResolveHandRaiseBody {
    pub approve: bool,
}

#[derive(Serialize)]
pub struct JoinRoomResponse {
    pub room: Room,
    pub role: ParticipantRole,
    pub can_publish: bool,
    pub can_subscribe: bool,
    pub media: MediaJoinCredentials,
}

#[derive(Serialize)]
pub struct InviteResponse {
    pub invite_id: Uuid,
    pub token: String,
    pub role: ParticipantRole,
    pub expires_at: DateTime<Utc>,
}

pub async fn create_room(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
    Path(org_id): Path<Uuid>,
    Json(body): Json<CreateRoomBody>,
) -> AppResult<impl IntoResponse> {
    if state
        .identity
        .check_org_membership(org_id, user.user_id)
        .await?
        .is_none()
    {
        return Err(AppError::forbidden(
            "NOT_ORG_MEMBER",
            "You must be a member of the organization to create a room.",
        ));
    }

    let room = state
        .room
        .create_room(CreateRoomInput {
            org_id,
            host_user_id: user.user_id,
            title: body.title,
            mode: body.mode,
            max_participants: body.max_participants,
            chat_enabled: body.chat_enabled,
            recording_enabled: body.recording_enabled,
            scheduled_start_at: body.scheduled_start_at,
        })
        .await?;

    Ok((StatusCode::CREATED, Json(room)))
}

pub async fn list_org_rooms(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
    Path(org_id): Path<Uuid>,
) -> AppResult<impl IntoResponse> {
    if state
        .identity
        .check_org_membership(org_id, user.user_id)
        .await?
        .is_none()
    {
        return Err(AppError::forbidden(
            "NOT_ORG_MEMBER",
            "Organization membership required.",
        ));
    }
    let rooms = state.room.list_org_rooms(org_id).await?;
    Ok(Json(rooms))
}

pub async fn get_room(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
    Path(room_id): Path<Uuid>,
) -> AppResult<impl IntoResponse> {
    let room = state.room.get_room(room_id).await?;
    if state
        .identity
        .check_org_membership(room.org_id, user.user_id)
        .await?
        .is_none()
    {
        return Err(AppError::forbidden(
            "ROOM_ACCESS_DENIED",
            "You do not belong to this room's organization.",
        ));
    }
    Ok(Json(room))
}

pub async fn start_room(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
    Path(room_id): Path<Uuid>,
    body: Option<Json<StartRoomBody>>,
) -> AppResult<impl IntoResponse> {
    let room = state.room.get_room(room_id).await?;
    let preferred_region = body.and_then(|b| b.0.preferred_region);

    let (node, _decision) = match state
        .scheduler
        .allocate_room(
            room_id,
            room.mode,
            room.max_participants.min(50),
            preferred_region.as_deref(),
        )
        .await
    {
        Ok(res) => {
            state
                .metrics
                .scheduler_allocations_total
                .fetch_add(1, Ordering::Relaxed);
            res
        }
        Err(err) => {
            state
                .metrics
                .scheduler_rejections_total
                .fetch_add(1, Ordering::Relaxed);
            return Err(err);
        }
    };

    state
        .media_control
        .provision_room(&node.api_url, room_id, room.max_participants, room.mode)
        .await?;

    let updated = state
        .room
        .start_room(room_id, user.user_id, node.node_id)
        .await?;
    Ok(Json(updated))
}

pub async fn end_room(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
    Path(room_id): Path<Uuid>,
) -> AppResult<impl IntoResponse> {
    let updated = state.room.end_room(room_id, user.user_id).await?;
    Ok(Json(updated))
}

pub async fn join_room(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
    Path(room_id): Path<Uuid>,
) -> AppResult<impl IntoResponse> {
    let room_meta = state.room.get_room(room_id).await?;
    let is_org_member = state
        .identity
        .check_org_membership(room_meta.org_id, user.user_id)
        .await?
        .is_some();

    let (room, role, grants) = state
        .room
        .authorize_join(room_id, user.user_id, is_org_member)
        .await?;

    let node_ws_url = match &room.assigned_node_id {
        Some(node_id) => state
            .scheduler
            .get_node(node_id)
            .await
            .map(|n| n.ws_url)
            .unwrap_or_else(|_| state.config.livekit_ws_url.clone()),
        None => state.config.livekit_ws_url.clone(),
    };

    let profile = state.identity.get_profile(user.user_id).await?;
    let media = state.media_control.issue_join_credentials(
        room_id,
        user.user_id,
        &profile.display_name,
        &node_ws_url,
        grants,
        role.can_moderate(),
    )?;

    Ok(Json(JoinRoomResponse {
        room,
        role,
        can_publish: grants.can_publish,
        can_subscribe: grants.can_subscribe,
        media,
    }))
}

pub async fn list_participants(
    State(state): State<Arc<AppState>>,
    _user: AuthUser,
    Path(room_id): Path<Uuid>,
) -> AppResult<impl IntoResponse> {
    let participants = state.room.list_participants(room_id).await?;
    Ok(Json(participants))
}

pub async fn set_participant_role(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
    Path((room_id, target_user_id)): Path<(Uuid, Uuid)>,
    Json(body): Json<SetRoleBody>,
) -> AppResult<impl IntoResponse> {
    let room = state.room.get_room(room_id).await?;
    let (updated, grants) = state
        .room
        .set_participant_role(room_id, user.user_id, target_user_id, body.role)
        .await?;

    if let Some(node_id) = &room.assigned_node_id
        && let Ok(node) = state.scheduler.get_node(node_id).await
    {
        let _ = state
            .media_control
            .update_participant_permissions(&node.api_url, room_id, target_user_id, grants)
            .await;
    }

    Ok(Json(updated))
}

pub async fn kick_participant(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
    Path((room_id, target_user_id)): Path<(Uuid, Uuid)>,
) -> AppResult<impl IntoResponse> {
    let room = state.room.get_room(room_id).await?;
    state
        .room
        .ban_participant(room_id, user.user_id, target_user_id)
        .await?;

    if let Some(node_id) = &room.assigned_node_id
        && let Ok(node) = state.scheduler.get_node(node_id).await
    {
        let _ = state
            .media_control
            .remove_participant(&node.api_url, room_id, target_user_id)
            .await;
    }

    Ok(StatusCode::NO_CONTENT)
}

pub async fn submit_hand_raise(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
    Path(room_id): Path<Uuid>,
    Json(body): Json<HandRaiseBody>,
) -> AppResult<impl IntoResponse> {
    let hr = state
        .room
        .submit_hand_raise(room_id, user.user_id, body.raise)
        .await?;
    Ok(Json(hr))
}

pub async fn list_hand_raises(
    State(state): State<Arc<AppState>>,
    _user: AuthUser,
    Path(room_id): Path<Uuid>,
) -> AppResult<impl IntoResponse> {
    let list = state.room.list_hand_raises(room_id).await?;
    Ok(Json(list))
}

pub async fn resolve_hand_raise(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
    Path((room_id, student_user_id)): Path<(Uuid, Uuid)>,
    Json(body): Json<ResolveHandRaiseBody>,
) -> AppResult<impl IntoResponse> {
    let room = state.room.get_room(room_id).await?;
    let (hr, grants) = state
        .room
        .resolve_hand_raise(room_id, user.user_id, student_user_id, body.approve)
        .await?;

    if let (Some(g), Some(node_id)) = (grants, &room.assigned_node_id)
        && let Ok(node) = state.scheduler.get_node(node_id).await
    {
        let _ = state
            .media_control
            .update_participant_permissions(&node.api_url, room_id, student_user_id, g)
            .await;
    }

    Ok(Json(hr))
}

pub async fn create_invitation(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
    Path(room_id): Path<Uuid>,
    Json(body): Json<CreateInviteInput>,
) -> AppResult<impl IntoResponse> {
    let (invite, raw_token) = state
        .room
        .create_invitation(room_id, user.user_id, body)
        .await?;
    Ok((
        StatusCode::CREATED,
        Json(InviteResponse {
            invite_id: invite.invite_id,
            token: raw_token,
            role: invite.role,
            expires_at: invite.expires_at,
        }),
    ))
}

pub async fn redeem_invitation(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
    Path(token): Path<String>,
) -> AppResult<impl IntoResponse> {
    let participant = state.room.redeem_invitation(&token, user.user_id).await?;
    Ok(Json(participant))
}
