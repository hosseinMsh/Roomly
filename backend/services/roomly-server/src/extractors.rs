use crate::state::AppState;
use axum::{
    extract::FromRequestParts,
    http::{header, request::Parts},
};
use roomly_common::{
    AppError,
    auth::{AccessTokenClaims, verify_access_token},
};
use std::sync::Arc;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct AuthUser {
    pub user_id: Uuid,
    pub session_id: Uuid,
}

impl FromRequestParts<Arc<AppState>> for AuthUser {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &Arc<AppState>,
    ) -> Result<Self, Self::Rejection> {
        let auth_header = parts
            .headers
            .get(header::AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .ok_or_else(|| {
                AppError::unauthorized("MISSING_AUTH_HEADER", "Authorization header is required.")
            })?;

        let token = auth_header.strip_prefix("Bearer ").ok_or_else(|| {
            AppError::unauthorized("INVALID_AUTH_SCHEME", "Bearer token required.")
        })?;

        let claims: AccessTokenClaims = verify_access_token(
            token,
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

        Ok(Self {
            user_id: claims.sub,
            session_id: claims.sid,
        })
    }
}
