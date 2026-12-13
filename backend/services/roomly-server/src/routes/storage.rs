use crate::{extractors::AuthUser, state::AppState};
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
};
use roomly_common::{AppError, AppResult};
use roomly_storage::PresignUploadInput;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use uuid::Uuid;

#[derive(Deserialize)]
pub struct PresignBody {
    pub filename: String,
    pub content_type: String,
    pub size_bytes: i64,
}

#[derive(Deserialize)]
pub struct CompleteRecordingBody {
    pub duration_secs: i64,
    pub size_bytes: i64,
}

#[derive(Serialize)]
pub struct DownloadUrlResponse {
    pub download_url: String,
    pub expires_in_secs: u64,
}

pub async fn presign_upload(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
    Path(room_id): Path<Uuid>,
    Json(body): Json<PresignBody>,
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
            "Organization membership required.",
        ));
    }

    let org_quota = state
        .identity
        .list_user_organizations(user.user_id)
        .await?
        .into_iter()
        .find(|o| o.org_id == room.org_id)
        .map_or(10 * 1024 * 1024 * 1024, |o| o.storage_quota_bytes);

    let res = state
        .storage
        .presign_upload(PresignUploadInput {
            org_id: room.org_id,
            room_id,
            uploader_user_id: user.user_id,
            filename: body.filename,
            content_type: body.content_type,
            size_bytes: body.size_bytes,
            org_quota_bytes: org_quota,
        })
        .await?;

    Ok((StatusCode::CREATED, Json(res)))
}

pub async fn complete_upload(
    State(state): State<Arc<AppState>>,
    _user: AuthUser,
    Path((room_id, file_id)): Path<(Uuid, Uuid)>,
) -> AppResult<impl IntoResponse> {
    let file = state.storage.complete_upload(room_id, file_id).await?;
    Ok(Json(file))
}

pub async fn list_files(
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
            "Organization membership required.",
        ));
    }
    let files = state.storage.list_room_files(room_id).await?;
    Ok(Json(files))
}

pub async fn presign_download(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
    Path((room_id, file_id)): Path<(Uuid, Uuid)>,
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
            "Organization membership required.",
        ));
    }
    let download_url = state.storage.presign_download(room_id, file_id).await?;
    Ok(Json(DownloadUrlResponse {
        download_url,
        expires_in_secs: 300,
    }))
}

pub async fn list_recordings(
    State(state): State<Arc<AppState>>,
    _user: AuthUser,
    Path(room_id): Path<Uuid>,
) -> AppResult<impl IntoResponse> {
    let list = state.storage.list_room_recordings(room_id).await?;
    Ok(Json(list))
}

pub async fn start_recording(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
    Path(room_id): Path<Uuid>,
) -> AppResult<impl IntoResponse> {
    let room = state.room.get_room(room_id).await?;
    if room.host_user_id != user.user_id {
        return Err(AppError::forbidden(
            "MODERATOR_REQUIRED",
            "Only the host/teacher can start recording.",
        ));
    }
    let rec = state.storage.start_recording(room.org_id, room_id).await?;
    Ok((StatusCode::CREATED, Json(rec)))
}

pub async fn complete_recording(
    State(state): State<Arc<AppState>>,
    _user: AuthUser,
    Path((_room_id, recording_id)): Path<(Uuid, Uuid)>,
    Json(body): Json<CompleteRecordingBody>,
) -> AppResult<impl IntoResponse> {
    let rec = state
        .storage
        .complete_recording(recording_id, body.duration_secs, body.size_bytes, 30)
        .await?;
    Ok(Json(rec))
}
