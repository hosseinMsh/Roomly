use crate::{extractors::AuthUser, state::AppState};
use axum::{
    Json,
    body::Bytes,
    extract::{Path, State},
    http::{HeaderMap, StatusCode, header},
    response::IntoResponse,
};
use roomly_common::AppResult;
use roomly_scheduler::{HeartbeatInput, RegisterNodeInput};
use serde_json::json;
use std::sync::Arc;

pub async fn list_nodes(
    State(state): State<Arc<AppState>>,
    _user: AuthUser,
) -> AppResult<impl IntoResponse> {
    let nodes = state.scheduler.list_nodes().await?;
    Ok(Json(nodes))
}

pub async fn drain_node(
    State(state): State<Arc<AppState>>,
    _user: AuthUser,
    Path(node_id): Path<String>,
) -> AppResult<impl IntoResponse> {
    let node = state.scheduler.drain_node(&node_id).await?;
    Ok(Json(node))
}

pub async fn undrain_node(
    State(state): State<Arc<AppState>>,
    _user: AuthUser,
    Path(node_id): Path<String>,
) -> AppResult<impl IntoResponse> {
    let node = state.scheduler.undrain_node(&node_id).await?;
    Ok(Json(node))
}

pub async fn list_allocations(
    State(state): State<Arc<AppState>>,
    _user: AuthUser,
) -> AppResult<impl IntoResponse> {
    let allocations = state.scheduler.list_allocations().await?;
    Ok(Json(allocations))
}

pub async fn register_node(
    State(state): State<Arc<AppState>>,
    Json(body): Json<RegisterNodeInput>,
) -> AppResult<impl IntoResponse> {
    let node = state.scheduler.register_node(body).await?;
    Ok((StatusCode::CREATED, Json(node)))
}

pub async fn heartbeat(
    State(state): State<Arc<AppState>>,
    Path(node_id): Path<String>,
    Json(body): Json<HeartbeatInput>,
) -> AppResult<impl IntoResponse> {
    let node = state.scheduler.report_heartbeat(&node_id, body).await?;
    Ok(Json(node))
}

pub async fn livekit_webhook(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    body: Bytes,
) -> AppResult<impl IntoResponse> {
    let auth = headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default();
    let event = state.media_control.verify_webhook(auth, &body)?;
    tracing::info!(event = %event.event, "received verified LiveKit webhook");
    Ok(Json(json!({ "received": event.event })))
}
