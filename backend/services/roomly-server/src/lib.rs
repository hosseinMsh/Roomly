#![forbid(unsafe_code)]

pub mod extractors;
pub mod grpc;
pub mod routes;
pub mod state;

use axum::{
    Json, Router,
    extract::State,
    http::{HeaderValue, Method, StatusCode, header},
    response::IntoResponse,
    routing::{delete, get, patch, post},
};
use serde_json::json;
use std::sync::{Arc, atomic::Ordering};
use tower_http::{
    cors::CorsLayer, request_id::MakeRequestUuid, request_id::PropagateRequestIdLayer,
    request_id::SetRequestIdLayer, trace::TraceLayer,
};

pub use state::AppState;

pub fn build_router(state: Arc<AppState>) -> Router {
    let cors = CorsLayer::new()
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PATCH,
            Method::DELETE,
            Method::OPTIONS,
        ])
        .allow_headers([header::AUTHORIZATION, header::CONTENT_TYPE])
        .allow_origin(HeaderValue::from_static("http://localhost:5173"));

    Router::new()
        .route("/healthz", get(healthz))
        .route("/readyz", get(readyz))
        .route("/metrics", get(metrics_handler))
        // Auth & Identity
        .route("/api/v1/auth/register", post(routes::auth::register))
        .route("/api/v1/auth/login", post(routes::auth::login))
        .route("/api/v1/auth/refresh", post(routes::auth::refresh))
        .route("/api/v1/auth/logout", post(routes::auth::logout))
        .route("/api/v1/auth/sessions", get(routes::auth::list_sessions))
        .route(
            "/api/v1/auth/sessions/{session_id}",
            delete(routes::auth::revoke_session),
        )
        // User Profile
        .route("/api/v1/users/me", get(routes::auth::get_me))
        .route("/api/v1/users/me", patch(routes::auth::update_me))
        // Organizations
        .route("/api/v1/organizations", post(routes::auth::create_org))
        .route("/api/v1/organizations", get(routes::auth::list_orgs))
        .route(
            "/api/v1/organizations/{org_id}/members",
            get(routes::auth::list_org_members).post(routes::auth::add_org_member),
        )
        // Rooms & Moderation
        .route(
            "/api/v1/organizations/{org_id}/rooms",
            post(routes::rooms::create_room).get(routes::rooms::list_org_rooms),
        )
        .route("/api/v1/rooms/{room_id}", get(routes::rooms::get_room))
        .route(
            "/api/v1/rooms/{room_id}/start",
            post(routes::rooms::start_room),
        )
        .route("/api/v1/rooms/{room_id}/end", post(routes::rooms::end_room))
        .route(
            "/api/v1/rooms/{room_id}/join",
            post(routes::rooms::join_room),
        )
        .route(
            "/api/v1/rooms/{room_id}/participants",
            get(routes::rooms::list_participants),
        )
        .route(
            "/api/v1/rooms/{room_id}/participants/{user_id}/role",
            post(routes::rooms::set_participant_role),
        )
        .route(
            "/api/v1/rooms/{room_id}/participants/{user_id}/kick",
            post(routes::rooms::kick_participant),
        )
        .route(
            "/api/v1/rooms/{room_id}/hand-raise",
            post(routes::rooms::submit_hand_raise).get(routes::rooms::list_hand_raises),
        )
        .route(
            "/api/v1/rooms/{room_id}/hand-raise/{user_id}/resolve",
            post(routes::rooms::resolve_hand_raise),
        )
        .route(
            "/api/v1/rooms/{room_id}/invitations",
            post(routes::rooms::create_invitation),
        )
        .route(
            "/api/v1/invitations/{token}/redeem",
            post(routes::rooms::redeem_invitation),
        )
        // Chat
        .route(
            "/api/v1/rooms/{room_id}/messages",
            get(routes::chat::get_history).post(routes::chat::post_message),
        )
        .route(
            "/api/v1/rooms/{room_id}/messages/{message_id}",
            delete(routes::chat::delete_message),
        )
        .route("/ws/v1/rooms/{room_id}/chat", get(routes::chat::ws_chat))
        // Storage & Recording
        .route(
            "/api/v1/rooms/{room_id}/files/presign-upload",
            post(routes::storage::presign_upload),
        )
        .route(
            "/api/v1/rooms/{room_id}/files/{file_id}/complete",
            post(routes::storage::complete_upload),
        )
        .route(
            "/api/v1/rooms/{room_id}/files",
            get(routes::storage::list_files),
        )
        .route(
            "/api/v1/rooms/{room_id}/files/{file_id}/download",
            get(routes::storage::presign_download),
        )
        .route(
            "/api/v1/rooms/{room_id}/recordings",
            get(routes::storage::list_recordings),
        )
        .route(
            "/api/v1/rooms/{room_id}/recordings/start",
            post(routes::storage::start_recording),
        )
        .route(
            "/api/v1/rooms/{room_id}/recordings/{recording_id}/complete",
            post(routes::storage::complete_recording),
        )
        // Scheduler Admin, Media Node Heartbeat & LiveKit Webhooks
        .route(
            "/api/v1/admin/scheduler/nodes",
            get(routes::scheduler::list_nodes),
        )
        .route(
            "/api/v1/admin/scheduler/nodes/{node_id}/drain",
            post(routes::scheduler::drain_node),
        )
        .route(
            "/api/v1/admin/scheduler/nodes/{node_id}/undrain",
            post(routes::scheduler::undrain_node),
        )
        .route(
            "/api/v1/admin/scheduler/allocations",
            get(routes::scheduler::list_allocations),
        )
        .route(
            "/api/v1/internal/scheduler/nodes/register",
            post(routes::scheduler::register_node),
        )
        .route(
            "/api/v1/internal/scheduler/nodes/{node_id}/heartbeat",
            post(routes::scheduler::heartbeat),
        )
        .route(
            "/api/v1/webhooks/livekit",
            post(routes::scheduler::livekit_webhook),
        )
        .layer(PropagateRequestIdLayer::x_request_id())
        .layer(SetRequestIdLayer::x_request_id(MakeRequestUuid))
        .layer(TraceLayer::new_for_http())
        .layer(cors)
        .with_state(state)
}

async fn healthz() -> impl IntoResponse {
    Json(json!({ "status": "ok" }))
}

async fn readyz(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    if state.shutting_down.load(Ordering::Relaxed) {
        return (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({ "status": "draining" })),
        );
    }
    if let Some(pool) = &state.pg_pool
        && sqlx::query("SELECT 1").execute(pool).await.is_err()
    {
        return (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({ "status": "db_unavailable" })),
        );
    }
    (StatusCode::OK, Json(json!({ "status": "ready" })))
}

async fn metrics_handler(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    state
        .metrics
        .http_requests_total
        .fetch_add(1, Ordering::Relaxed);
    (
        StatusCode::OK,
        [(header::CONTENT_TYPE, "text/plain; version=0.0.4")],
        state.metrics.render_prometheus(),
    )
}
