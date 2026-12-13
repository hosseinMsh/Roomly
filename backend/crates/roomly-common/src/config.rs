use serde::Deserialize;
use std::env;

/// Runtime configuration loaded from environment variables with safe dev defaults.
#[derive(Debug, Clone, Deserialize)]
pub struct AppConfig {
    pub env: String,
    pub http_addr: String,
    pub grpc_addr: String,
    pub database_url: Option<String>,
    pub redis_url: Option<String>,
    pub nats_url: Option<String>,
    pub jwt_secret: String,
    pub jwt_issuer: String,
    pub jwt_audience: String,
    pub access_token_ttl_secs: i64,
    pub refresh_token_ttl_days: i64,
    pub livekit_api_key: String,
    pub livekit_api_secret: String,
    pub livekit_ws_url: String,
    pub livekit_http_url: String,
    pub turn_urls: Vec<String>,
    pub turn_shared_secret: String,
    pub s3_endpoint: String,
    pub s3_region: String,
    pub s3_bucket_files: String,
    pub s3_bucket_recordings: String,
    pub s3_access_key: String,
    pub s3_secret_key: String,
    pub scheduler_safety_margin: f64,
    pub scheduler_heartbeat_max_age_secs: i64,
}

impl AppConfig {
    pub fn from_env() -> Self {
        let env_name = env::var("ROOMLY_ENV").unwrap_or_else(|_| "development".to_string());
        let turn_raw = env::var("TURN_URLS")
            .unwrap_or_else(|_| "turn:localhost:3478?transport=udp".to_string());

        Self {
            env: env_name,
            http_addr: env::var("ROOMLY_HTTP_ADDR").unwrap_or_else(|_| "0.0.0.0:8080".to_string()),
            grpc_addr: env::var("ROOMLY_GRPC_ADDR").unwrap_or_else(|_| "0.0.0.0:9090".to_string()),
            database_url: env::var("DATABASE_URL").ok().filter(|s| !s.is_empty()),
            redis_url: env::var("REDIS_URL").ok().filter(|s| !s.is_empty()),
            nats_url: env::var("NATS_URL").ok().filter(|s| !s.is_empty()),
            jwt_secret: env::var("JWT_SECRET")
                .unwrap_or_else(|_| "dev-only-change-me-32-bytes-minimum-secret".to_string()),
            jwt_issuer: env::var("JWT_ISSUER").unwrap_or_else(|_| "roomly-identity".to_string()),
            jwt_audience: env::var("JWT_AUDIENCE").unwrap_or_else(|_| "roomly-api".to_string()),
            access_token_ttl_secs: env::var("ACCESS_TOKEN_TTL_SECS")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(900),
            refresh_token_ttl_days: env::var("REFRESH_TOKEN_TTL_DAYS")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(30),
            livekit_api_key: env::var("LIVEKIT_API_KEY").unwrap_or_else(|_| "devkey".to_string()),
            livekit_api_secret: env::var("LIVEKIT_API_SECRET")
                .unwrap_or_else(|_| "devsecret_change_me_at_least_32_characters".to_string()),
            livekit_ws_url: env::var("LIVEKIT_WS_URL")
                .unwrap_or_else(|_| "ws://localhost:7880".to_string()),
            livekit_http_url: env::var("LIVEKIT_HTTP_URL")
                .unwrap_or_else(|_| "http://localhost:7880".to_string()),
            turn_urls: turn_raw
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect(),
            turn_shared_secret: env::var("TURN_SHARED_SECRET")
                .unwrap_or_else(|_| "dev_turn_shared_secret_change_me".to_string()),
            s3_endpoint: env::var("S3_ENDPOINT")
                .unwrap_or_else(|_| "http://localhost:9000".to_string()),
            s3_region: env::var("S3_REGION").unwrap_or_else(|_| "us-east-1".to_string()),
            s3_bucket_files: env::var("S3_BUCKET_FILES")
                .unwrap_or_else(|_| "roomly-files".to_string()),
            s3_bucket_recordings: env::var("S3_BUCKET_RECORDINGS")
                .unwrap_or_else(|_| "roomly-recordings".to_string()),
            s3_access_key: env::var("S3_ACCESS_KEY").unwrap_or_else(|_| "minioadmin".to_string()),
            s3_secret_key: env::var("S3_SECRET_KEY")
                .unwrap_or_else(|_| "minioadmin_dev_only".to_string()),
            scheduler_safety_margin: env::var("SCHEDULER_SAFETY_MARGIN")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(0.20),
            scheduler_heartbeat_max_age_secs: env::var("SCHEDULER_HEARTBEAT_MAX_AGE_SECS")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(15),
        }
    }

    pub fn for_testing() -> Self {
        Self {
            env: "test".to_string(),
            http_addr: "127.0.0.1:0".to_string(),
            grpc_addr: "127.0.0.1:0".to_string(),
            database_url: None,
            redis_url: None,
            nats_url: None,
            jwt_secret: "test-secret-key-with-at-least-32-bytes-length".to_string(),
            jwt_issuer: "roomly-identity".to_string(),
            jwt_audience: "roomly-api".to_string(),
            access_token_ttl_secs: 900,
            refresh_token_ttl_days: 30,
            livekit_api_key: "testkey".to_string(),
            livekit_api_secret: "testsecret_with_at_least_32_characters_here".to_string(),
            livekit_ws_url: "ws://localhost:7880".to_string(),
            livekit_http_url: "http://localhost:7880".to_string(),
            turn_urls: vec!["turn:localhost:3478?transport=udp".to_string()],
            turn_shared_secret: "test_turn_shared_secret".to_string(),
            s3_endpoint: "http://localhost:9000".to_string(),
            s3_region: "us-east-1".to_string(),
            s3_bucket_files: "roomly-files".to_string(),
            s3_bucket_recordings: "roomly-recordings".to_string(),
            s3_access_key: "minioadmin".to_string(),
            s3_secret_key: "minioadmin_dev_only".to_string(),
            scheduler_safety_margin: 0.20,
            scheduler_heartbeat_max_age_secs: 15,
        }
    }
}
