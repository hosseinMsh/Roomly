use crate::{extractors::AuthUser, state::AppState};
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
};
use roomly_common::{AppError, AppResult};
use roomly_identity::{LoginInput, OrgRole, RegisterInput, UpdateProfileInput};
use serde::Deserialize;
use std::{
    sync::{Arc, atomic::Ordering},
    time::Duration,
};
use uuid::Uuid;

#[derive(Deserialize)]
pub struct RefreshBody {
    pub refresh_token: String,
}

#[derive(Deserialize)]
pub struct CreateOrgBody {
    pub name: String,
    pub slug: String,
}

#[derive(Deserialize)]
pub struct AddOrgMemberBody {
    pub user_id: Uuid,
    pub role: OrgRole,
}

pub async fn register(
    State(state): State<Arc<AppState>>,
    headers: axum::http::HeaderMap,
    Json(body): Json<RegisterInput>,
) -> AppResult<impl IntoResponse> {
    let client_ip = headers
        .get("x-forwarded-for")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.split(',').next())
        .map(str::trim)
        .unwrap_or("local");
    let limit = if state.config.env == "production" {
        30
    } else {
        10_000
    };
    state.rate_limiter.check_and_increment(
        &format!("auth:register:{client_ip}"),
        limit,
        Duration::from_secs(60),
    )?;
    let tokens = state.identity.register(body).await?;
    Ok((StatusCode::CREATED, Json(tokens)))
}

pub async fn login(
    State(state): State<Arc<AppState>>,
    Json(body): Json<LoginInput>,
) -> AppResult<impl IntoResponse> {
    state.rate_limiter.check_and_increment(
        &format!("auth:login:{}", body.email),
        20,
        Duration::from_secs(60),
    )?;
    match state.identity.login(body).await {
        Ok(tokens) => Ok(Json(tokens)),
        Err(err) => {
            state
                .metrics
                .auth_failures_total
                .fetch_add(1, Ordering::Relaxed);
            Err(err)
        }
    }
}

pub async fn refresh(
    State(state): State<Arc<AppState>>,
    Json(body): Json<RefreshBody>,
) -> AppResult<impl IntoResponse> {
    let tokens = state.identity.refresh(&body.refresh_token).await?;
    Ok(Json(tokens))
}

pub async fn logout(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
) -> AppResult<impl IntoResponse> {
    state.identity.logout(user.user_id, user.session_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn list_sessions(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
) -> AppResult<impl IntoResponse> {
    let sessions = state.identity.list_sessions(user.user_id).await?;
    Ok(Json(sessions))
}

pub async fn revoke_session(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
    Path(session_id): Path<Uuid>,
) -> AppResult<impl IntoResponse> {
    state
        .identity
        .revoke_session(user.user_id, session_id)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn get_me(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
) -> AppResult<impl IntoResponse> {
    let profile = state.identity.get_profile(user.user_id).await?;
    Ok(Json(profile))
}

pub async fn update_me(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
    Json(body): Json<UpdateProfileInput>,
) -> AppResult<impl IntoResponse> {
    let profile = state.identity.update_profile(user.user_id, body).await?;
    Ok(Json(profile))
}

pub async fn create_org(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
    Json(body): Json<CreateOrgBody>,
) -> AppResult<impl IntoResponse> {
    let org = state
        .identity
        .create_organization(user.user_id, body.name, body.slug)
        .await?;
    Ok((StatusCode::CREATED, Json(org)))
}

pub async fn list_orgs(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
) -> AppResult<impl IntoResponse> {
    let orgs = state.identity.list_user_organizations(user.user_id).await?;
    Ok(Json(orgs))
}

pub async fn list_org_members(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
    Path(org_id): Path<Uuid>,
) -> AppResult<impl IntoResponse> {
    let members = state
        .identity
        .list_org_members(org_id, user.user_id)
        .await?;
    Ok(Json(members))
}

pub async fn add_org_member(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
    Path(org_id): Path<Uuid>,
    Json(body): Json<AddOrgMemberBody>,
) -> AppResult<impl IntoResponse> {
    let member = state
        .identity
        .add_org_member(org_id, user.user_id, body.user_id, body.role)
        .await?;
    Ok((StatusCode::CREATED, Json(member)))
}

#[allow(dead_code)]
fn _unused(_: AppError) {}
