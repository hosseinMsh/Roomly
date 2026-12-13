use crate::error::{AppError, AppResult};
use argon2::{
    Argon2,
    password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString, rand_core::OsRng},
};
use chrono::Utc;
use dashmap::DashMap;
use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation, decode, encode};
use rand::RngCore;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::time::{Duration, Instant};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccessTokenClaims {
    pub sub: Uuid,
    pub sid: Uuid,
    pub iss: String,
    pub aud: String,
    pub iat: i64,
    pub exp: i64,
}

/// Hash a plaintext password with Argon2id and a unique random salt.
pub fn hash_password(password: &str) -> AppResult<String> {
    if password.len() < 8 {
        return Err(AppError::bad_request(
            "WEAK_PASSWORD",
            "Password must be at least 8 characters long.",
        ));
    }
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();
    argon2
        .hash_password(password.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|e| AppError::Internal(format!("argon2 hash failure: {e}")))
}

/// Verify a plaintext password against a stored Argon2id PHC string.
pub fn verify_password(password: &str, hash: &str) -> AppResult<bool> {
    let parsed = PasswordHash::new(hash)
        .map_err(|e| AppError::Internal(format!("invalid stored password hash: {e}")))?;
    Ok(Argon2::default()
        .verify_password(password.as_bytes(), &parsed)
        .is_ok())
}

/// Generate a cryptographically random opaque token (hex-encoded 256-bit).
pub fn generate_opaque_token() -> String {
    let mut bytes = [0u8; 32];
    rand::thread_rng().fill_bytes(&mut bytes);
    hex::encode(bytes)
}

/// Hash an opaque token with SHA-256 for safe database storage.
pub fn sha256_hex(input: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(input.as_bytes());
    hex::encode(hasher.finalize())
}

/// Issue a signed HS256 JWT access token with bounded lifetime.
pub fn issue_access_token(
    user_id: Uuid,
    session_id: Uuid,
    secret: &str,
    issuer: &str,
    audience: &str,
    ttl_secs: i64,
) -> AppResult<(String, i64)> {
    let now = Utc::now().timestamp();
    let exp = now + ttl_secs;
    let claims = AccessTokenClaims {
        sub: user_id,
        sid: session_id,
        iss: issuer.to_string(),
        aud: audience.to_string(),
        iat: now,
        exp,
    };
    let token = encode(
        &Header::new(Algorithm::HS256),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
    .map_err(|e| AppError::Internal(format!("jwt encoding error: {e}")))?;
    Ok((token, exp))
}

/// Verify and decode a JWT access token.
pub fn verify_access_token(
    token: &str,
    secret: &str,
    issuer: &str,
    audience: &str,
) -> AppResult<AccessTokenClaims> {
    let mut validation = Validation::new(Algorithm::HS256);
    validation.set_issuer(&[issuer]);
    validation.set_audience(&[audience]);
    validation.leeway = 5;

    decode::<AccessTokenClaims>(
        token,
        &DecodingKey::from_secret(secret.as_bytes()),
        &validation,
    )
    .map(|data| data.claims)
    .map_err(|_| AppError::unauthorized("INVALID_TOKEN", "Access token is invalid or expired."))
}

/// Fixed-window in-memory rate limiter (complemented by Redis in multi-replica deployments).
#[derive(Debug, Default)]
pub struct RateLimiter {
    buckets: DashMap<String, (u32, Instant)>,
}

impl RateLimiter {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn check_and_increment(&self, key: &str, limit: u32, window: Duration) -> AppResult<()> {
        let now = Instant::now();
        let mut entry = self.buckets.entry(key.to_string()).or_insert((0, now));
        if now.duration_since(entry.1) >= window {
            *entry = (1, now);
            return Ok(());
        }
        if entry.0 >= limit {
            return Err(AppError::RateLimited {
                message: "Too many requests; please retry shortly.".to_string(),
            });
        }
        entry.0 += 1;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn argon2_round_trip() {
        let hash = hash_password("CorrectHorseBatteryStaple!").expect("hash ok");
        assert!(verify_password("CorrectHorseBatteryStaple!", &hash).expect("verify ok"));
        assert!(!verify_password("WrongPassword", &hash).expect("verify ok"));
    }

    #[test]
    fn jwt_issue_and_verify() {
        let user_id = Uuid::now_v7();
        let sid = Uuid::now_v7();
        let secret = "super-secret-signing-key-at-least-32-bytes";
        let (tok, _) =
            issue_access_token(user_id, sid, secret, "roomly-identity", "roomly-api", 60)
                .expect("issue ok");

        let claims =
            verify_access_token(&tok, secret, "roomly-identity", "roomly-api").expect("verify ok");
        assert_eq!(claims.sub, user_id);
        assert_eq!(claims.sid, sid);
    }

    #[test]
    fn rate_limiter_blocks_after_limit() {
        let limiter = RateLimiter::new();
        for _ in 0..3 {
            limiter
                .check_and_increment("ip:1.2.3.4", 3, Duration::from_secs(60))
                .expect("under limit");
        }
        let err = limiter
            .check_and_increment("ip:1.2.3.4", 3, Duration::from_secs(60))
            .unwrap_err();
        assert!(matches!(err, AppError::RateLimited { .. }));
    }
}
