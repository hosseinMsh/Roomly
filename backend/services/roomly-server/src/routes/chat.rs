use crate::{extractors::AuthUser, state::AppState};
use axum::{
    Json,
    extract::{
        Path, Query, State,
        ws::{Message, WebSocket, WebSocketUpgrade},
    },
    http::StatusCode,
    response::IntoResponse,
};
use futures::{SinkExt, StreamExt};
use roomly_chat::{ChatBusEvent, SendMessageInput};
use roomly_common::{AppError, AppResult, auth::verify_access_token};
use serde::Deserialize;
use std::sync::{Arc, atomic::Ordering};
use uuid::Uuid;

#[derive(Deserialize)]
pub struct HistoryQuery {
    pub after_seq: Option<i64>,
    pub limit: Option<i64>,
}

#[derive(Deserialize)]
pub struct PostMessageBody {
    pub content: String,
}

#[derive(Deserialize)]
pub struct WsAuthQuery {
    pub token: String,
    pub after_seq: Option<i64>,
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum ClientWsFrame {
    Send {
        content: String,
        client_msg_id: Option<String>,
    },
    Ping,
}

async fn ensure_room_chat_access(
    state: &AppState,
    room_id: Uuid,
    user_id: Uuid,
) -> AppResult<String> {
    let room = state.room.get_room(room_id).await?;
    let is_org_member = state
        .identity
        .check_org_membership(room.org_id, user_id)
        .await?
        .is_some();
    let _ = state
        .room
        .authorize_join(room_id, user_id, is_org_member)
        .await?;
    if !room.chat_enabled {
        return Err(AppError::forbidden(
            "CHAT_DISABLED",
            "Chat is currently disabled in this room.",
        ));
    }
    let profile = state.identity.get_profile(user_id).await?;
    Ok(profile.display_name)
}

pub async fn get_history(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
    Path(room_id): Path<Uuid>,
    Query(q): Query<HistoryQuery>,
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
            "You do not have access to this room.",
        ));
    }

    let msgs = state
        .chat
        .history(room_id, q.after_seq.unwrap_or(0), q.limit.unwrap_or(50))
        .await?;
    Ok(Json(msgs))
}

pub async fn post_message(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
    Path(room_id): Path<Uuid>,
    Json(body): Json<PostMessageBody>,
) -> AppResult<impl IntoResponse> {
    let display_name = ensure_room_chat_access(&state, room_id, user.user_id).await?;
    let msg = state
        .chat
        .send_message(SendMessageInput {
            room_id,
            sender_user_id: user.user_id,
            sender_name: display_name,
            content: body.content,
        })
        .await?;
    state
        .metrics
        .chat_messages_persisted_total
        .fetch_add(1, Ordering::Relaxed);
    Ok((StatusCode::CREATED, Json(msg)))
}

pub async fn delete_message(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
    Path((room_id, message_id)): Path<(Uuid, Uuid)>,
) -> AppResult<impl IntoResponse> {
    let room = state.room.get_room(room_id).await?;
    if room.host_user_id != user.user_id {
        return Err(AppError::forbidden(
            "MODERATOR_REQUIRED",
            "Only room host/teacher can delete chat messages.",
        ));
    }
    state.chat.delete_message(room_id, message_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn ws_chat(
    ws: WebSocketUpgrade,
    State(state): State<Arc<AppState>>,
    Path(room_id): Path<Uuid>,
    Query(q): Query<WsAuthQuery>,
) -> AppResult<impl IntoResponse> {
    let claims = verify_access_token(
        &q.token,
        &state.config.jwt_secret,
        &state.config.jwt_issuer,
        &state.config.jwt_audience,
    )?;
    if !state.identity.is_session_active(claims.sid).await? {
        return Err(AppError::unauthorized(
            "SESSION_REVOKED",
            "Session has been revoked.",
        ));
    }

    let display_name = ensure_room_chat_access(&state, room_id, claims.sub).await?;
    let after_seq = q.after_seq.unwrap_or(0);

    Ok(ws.on_upgrade(move |socket| {
        handle_ws_socket(socket, state, room_id, claims.sub, display_name, after_seq)
    }))
}

async fn handle_ws_socket(
    socket: WebSocket,
    state: Arc<AppState>,
    room_id: Uuid,
    user_id: Uuid,
    display_name: String,
    after_seq: i64,
) {
    let (mut sink, mut stream) = socket.split();
    let mut rx = state.chat.subscribe(room_id);

    // Replay missed messages on connect/reconnect
    if let Ok(missed) = state.chat.history(room_id, after_seq, 200).await {
        for msg in missed {
            if let Ok(text) = serde_json::to_string(&ChatBusEvent::MessagePosted { message: msg })
                && sink.send(Message::Text(text.into())).await.is_err()
            {
                return;
            }
        }
    }

    loop {
        tokio::select! {
            evt = rx.recv() => {
                match evt {
                    Ok(event) => {
                        if let Ok(text) = serde_json::to_string(&event)
                            && sink.send(Message::Text(text.into())).await.is_err()
                        {
                            break;
                        }
                    }
                    Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => continue,
                    Err(tokio::sync::broadcast::error::RecvError::Closed) => break,
                }
            }
            frame = stream.next() => {
                match frame {
                    Some(Ok(Message::Text(text))) => {
                        if let Ok(parsed) = serde_json::from_str::<ClientWsFrame>(&text) {
                            match parsed {
                                ClientWsFrame::Ping => {
                                    let _ = sink.send(Message::Text("{\"type\":\"pong\"}".into())).await;
                                }
                                ClientWsFrame::Send { content, client_msg_id } => {
                                    match state.chat.send_message(SendMessageInput {
                                        room_id,
                                        sender_user_id: user_id,
                                        sender_name: display_name.clone(),
                                        content,
                                    }).await {
                                        Ok(msg) => {
                                            state.metrics.chat_messages_persisted_total.fetch_add(1, Ordering::Relaxed);
                                            let ack = serde_json::json!({
                                                "type": "ack",
                                                "client_msg_id": client_msg_id,
                                                "message_id": msg.message_id,
                                                "seq": msg.seq
                                            });
                                            let _ = sink.send(Message::Text(ack.to_string().into())).await;
                                        }
                                        Err(e) => {
                                            let err = serde_json::json!({ "type": "error", "message": e.to_string() });
                                            let _ = sink.send(Message::Text(err.to_string().into())).await;
                                        }
                                    }
                                }
                            }
                        }
                    }
                    Some(Ok(Message::Close(_))) | None | Some(Err(_)) => break,
                    _ => {}
                }
            }
        }
    }
}
