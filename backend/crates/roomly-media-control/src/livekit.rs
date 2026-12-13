use async_trait::async_trait;
use base64::{Engine as _, engine::general_purpose::STANDARD as BASE64};
use chrono::Utc;
use hmac::{Hmac, Mac};
use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation, decode, encode};
use roomly_common::{AppConfig, AppError, AppResult};
use roomly_room::{MediaGrantPolicy, RoomMode};
use serde::{Deserialize, Serialize};
use sha1::Sha1;
use sha2::{Digest, Sha256};
use std::sync::Arc;
use tokio::sync::RwLock;
use uuid::Uuid;

type HmacSha1 = Hmac<Sha1>;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VideoGrant {
    pub room_join: bool,
    pub room: String,
    pub can_publish: bool,
    pub can_subscribe: bool,
    pub can_publish_data: bool,
    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    pub can_publish_sources: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub room_admin: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LiveKitClaims {
    pub iss: String,
    pub sub: String,
    pub name: String,
    pub nbf: i64,
    pub exp: i64,
    pub video: VideoGrant,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sha256: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IceServerConfig {
    pub urls: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credential: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MediaJoinCredentials {
    pub ws_url: String,
    pub token: String,
    pub expires_at_unix: i64,
    pub ice_servers: Vec<IceServerConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LiveKitWebhookEvent {
    pub event: String,
    pub room: Option<serde_json::Value>,
    pub participant: Option<serde_json::Value>,
    pub egress_info: Option<serde_json::Value>,
}

#[async_trait]
pub trait LiveKitClient: Send + Sync {
    async fn create_room(
        &self,
        node_api_url: &str,
        room_id: Uuid,
        max_participants: i32,
        mode: RoomMode,
    ) -> AppResult<()>;

    async fn update_participant_permissions(
        &self,
        node_api_url: &str,
        room_id: Uuid,
        user_id: Uuid,
        grants: MediaGrantPolicy,
    ) -> AppResult<()>;

    async fn remove_participant(
        &self,
        node_api_url: &str,
        room_id: Uuid,
        user_id: Uuid,
    ) -> AppResult<()>;

    async fn delete_room(&self, node_api_url: &str, room_id: Uuid) -> AppResult<()>;
}

/// LiveKit Twirp HTTP API client using signed server-to-server admin JWTs.
pub struct HttpLiveKitClient {
    http: reqwest::Client,
    api_key: String,
    api_secret: String,
}

impl HttpLiveKitClient {
    pub fn new(api_key: String, api_secret: String) -> Self {
        Self {
            http: reqwest::Client::new(),
            api_key,
            api_secret,
        }
    }

    fn mint_admin_token(&self, room_name: Option<&str>) -> AppResult<String> {
        let now = Utc::now().timestamp();
        let claims = serde_json::json!({
            "iss": self.api_key,
            "nbf": now - 5,
            "exp": now + 120,
            "video": {
                "roomCreate": true,
                "roomList": true,
                "roomAdmin": true,
                "room": room_name.unwrap_or(""),
            }
        });
        encode(
            &Header::new(Algorithm::HS256),
            &claims,
            &EncodingKey::from_secret(self.api_secret.as_bytes()),
        )
        .map_err(|e| AppError::Internal(format!("livekit admin jwt error: {e}")))
    }

    async fn twirp_post(
        &self,
        node_api_url: &str,
        method: &str,
        room_name: Option<&str>,
        body: serde_json::Value,
    ) -> AppResult<()> {
        let token = self.mint_admin_token(room_name)?;
        let url = format!(
            "{}/twirp/livekit.RoomService/{}",
            node_api_url.trim_end_matches('/'),
            method
        );
        let resp = self
            .http
            .post(url)
            .bearer_auth(token)
            .json(&body)
            .send()
            .await
            .map_err(|e| AppError::unavailable("MEDIA_NODE_UNREACHABLE", e.to_string()))?;

        if !resp.status().is_success() {
            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();
            return Err(AppError::unavailable(
                "MEDIA_CONTROL_ERROR",
                format!("LiveKit {method} failed ({status}): {text}"),
            ));
        }
        Ok(())
    }
}

#[async_trait]
impl LiveKitClient for HttpLiveKitClient {
    async fn create_room(
        &self,
        node_api_url: &str,
        room_id: Uuid,
        max_participants: i32,
        _mode: RoomMode,
    ) -> AppResult<()> {
        let name = room_id.to_string();
        self.twirp_post(
            node_api_url,
            "CreateRoom",
            Some(&name),
            serde_json::json!({
                "name": name,
                "empty_timeout": 300,
                "departure_timeout": 20,
                "max_participants": max_participants,
            }),
        )
        .await
    }

    async fn update_participant_permissions(
        &self,
        node_api_url: &str,
        room_id: Uuid,
        user_id: Uuid,
        grants: MediaGrantPolicy,
    ) -> AppResult<()> {
        let name = room_id.to_string();
        self.twirp_post(
            node_api_url,
            "UpdateParticipant",
            Some(&name),
            serde_json::json!({
                "room": name,
                "identity": user_id.to_string(),
                "permission": {
                    "can_publish": grants.can_publish,
                    "can_subscribe": grants.can_subscribe,
                    "can_publish_data": grants.can_publish_data,
                }
            }),
        )
        .await
    }

    async fn remove_participant(
        &self,
        node_api_url: &str,
        room_id: Uuid,
        user_id: Uuid,
    ) -> AppResult<()> {
        let name = room_id.to_string();
        self.twirp_post(
            node_api_url,
            "RemoveParticipant",
            Some(&name),
            serde_json::json!({
                "room": name,
                "identity": user_id.to_string(),
            }),
        )
        .await
    }

    async fn delete_room(&self, node_api_url: &str, room_id: Uuid) -> AppResult<()> {
        let name = room_id.to_string();
        self.twirp_post(
            node_api_url,
            "DeleteRoom",
            Some(&name),
            serde_json::json!({ "room": name }),
        )
        .await
    }
}

/// Deterministic in-memory LiveKit mock for local runs without LiveKit Server and unit tests.
#[derive(Default)]
pub struct MockLiveKitClient {
    pub provisioned_rooms: RwLock<Vec<(String, Uuid, i32)>>,
    pub permission_updates: RwLock<Vec<(Uuid, Uuid, MediaGrantPolicy)>>,
    pub removed_participants: RwLock<Vec<(Uuid, Uuid)>>,
}

#[async_trait]
impl LiveKitClient for MockLiveKitClient {
    async fn create_room(
        &self,
        node_api_url: &str,
        room_id: Uuid,
        max_participants: i32,
        _mode: RoomMode,
    ) -> AppResult<()> {
        self.provisioned_rooms.write().await.push((
            node_api_url.to_string(),
            room_id,
            max_participants,
        ));
        Ok(())
    }

    async fn update_participant_permissions(
        &self,
        _node_api_url: &str,
        room_id: Uuid,
        user_id: Uuid,
        grants: MediaGrantPolicy,
    ) -> AppResult<()> {
        self.permission_updates
            .write()
            .await
            .push((room_id, user_id, grants));
        Ok(())
    }

    async fn remove_participant(
        &self,
        _node_api_url: &str,
        room_id: Uuid,
        user_id: Uuid,
    ) -> AppResult<()> {
        self.removed_participants
            .write()
            .await
            .push((room_id, user_id));
        Ok(())
    }

    async fn delete_room(&self, _node_api_url: &str, _room_id: Uuid) -> AppResult<()> {
        Ok(())
    }
}

pub struct MediaControlService {
    client: Arc<dyn LiveKitClient>,
    config: AppConfig,
}

impl MediaControlService {
    pub fn new(client: Arc<dyn LiveKitClient>, config: AppConfig) -> Self {
        Self { client, config }
    }

    pub async fn provision_room(
        &self,
        node_api_url: &str,
        room_id: Uuid,
        max_participants: i32,
        mode: RoomMode,
    ) -> AppResult<()> {
        self.client
            .create_room(node_api_url, room_id, max_participants, mode)
            .await
    }

    pub async fn update_participant_permissions(
        &self,
        node_api_url: &str,
        room_id: Uuid,
        user_id: Uuid,
        grants: MediaGrantPolicy,
    ) -> AppResult<()> {
        self.client
            .update_participant_permissions(node_api_url, room_id, user_id, grants)
            .await
    }

    pub async fn remove_participant(
        &self,
        node_api_url: &str,
        room_id: Uuid,
        user_id: Uuid,
    ) -> AppResult<()> {
        self.client
            .remove_participant(node_api_url, room_id, user_id)
            .await
    }

    /// Mint a short-lived room-scoped LiveKit JWT and time-limited coturn TURN credentials.
    pub fn issue_join_credentials(
        &self,
        room_id: Uuid,
        user_id: Uuid,
        display_name: &str,
        ws_url: &str,
        grants: MediaGrantPolicy,
        is_admin: bool,
    ) -> AppResult<MediaJoinCredentials> {
        let now = Utc::now().timestamp();
        let exp = now + 600; // 10-minute bounded media token lifetime

        let publish_sources = if grants.can_publish {
            vec![
                "camera".to_string(),
                "microphone".to_string(),
                "screen_share".to_string(),
                "screen_share_audio".to_string(),
            ]
        } else {
            Vec::new()
        };

        let claims = LiveKitClaims {
            iss: self.config.livekit_api_key.clone(),
            sub: user_id.to_string(),
            name: display_name.to_string(),
            nbf: now - 5,
            exp,
            video: VideoGrant {
                room_join: true,
                room: room_id.to_string(),
                can_publish: grants.can_publish,
                can_subscribe: grants.can_subscribe,
                can_publish_data: grants.can_publish_data,
                can_publish_sources: publish_sources,
                room_admin: if is_admin { Some(true) } else { None },
            },
            sha256: None,
        };

        let token = encode(
            &Header::new(Algorithm::HS256),
            &claims,
            &EncodingKey::from_secret(self.config.livekit_api_secret.as_bytes()),
        )
        .map_err(|e| AppError::Internal(format!("livekit token mint error: {e}")))?;

        let ice_servers = self.build_turn_ice_servers(user_id, now + 3600)?;

        Ok(MediaJoinCredentials {
            ws_url: ws_url.to_string(),
            token,
            expires_at_unix: exp,
            ice_servers,
        })
    }

    /// Verify LiveKit webhook Authorization JWT and SHA-256 payload digest.
    pub fn verify_webhook(
        &self,
        auth_header: &str,
        raw_body: &[u8],
    ) -> AppResult<LiveKitWebhookEvent> {
        let token = auth_header.strip_prefix("Bearer ").unwrap_or(auth_header);

        #[derive(Deserialize)]
        struct WebhookClaims {
            iss: String,
            sha256: String,
        }

        let mut validation = Validation::new(Algorithm::HS256);
        validation.set_issuer(&[&self.config.livekit_api_key]);
        validation.validate_aud = false;

        let decoded = decode::<WebhookClaims>(
            token,
            &DecodingKey::from_secret(self.config.livekit_api_secret.as_bytes()),
            &validation,
        )
        .map_err(|_| AppError::unauthorized("INVALID_WEBHOOK_SIG", "Invalid webhook JWT."))?;

        if decoded.claims.iss != self.config.livekit_api_key {
            return Err(AppError::unauthorized(
                "INVALID_WEBHOOK_ISS",
                "Invalid webhook issuer.",
            ));
        }

        let mut hasher = Sha256::new();
        hasher.update(raw_body);
        let expected_b64 = BASE64.encode(hasher.finalize());
        let expected_hex = hex::encode(Sha256::digest(raw_body));

        if decoded.claims.sha256 != expected_b64 && decoded.claims.sha256 != expected_hex {
            return Err(AppError::unauthorized(
                "WEBHOOK_BODY_MISMATCH",
                "Webhook body hash mismatch.",
            ));
        }

        serde_json::from_slice(raw_body)
            .map_err(|e| AppError::bad_request("INVALID_WEBHOOK_JSON", e.to_string()))
    }

    fn build_turn_ice_servers(
        &self,
        user_id: Uuid,
        expiry_unix: i64,
    ) -> AppResult<Vec<IceServerConfig>> {
        if self.config.turn_urls.is_empty() {
            return Ok(Vec::new());
        }
        let username = format!("{expiry_unix}:{user_id}");
        let mut mac = HmacSha1::new_from_slice(self.config.turn_shared_secret.as_bytes())
            .map_err(|e| AppError::Internal(format!("turn hmac key error: {e}")))?;
        mac.update(username.as_bytes());
        let credential = BASE64.encode(mac.finalize().into_bytes());

        Ok(vec![IceServerConfig {
            urls: self.config.turn_urls.clone(),
            username: Some(username),
            credential: Some(credential),
        }])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mints_room_scoped_livekit_token_and_verifies_webhook() {
        let cfg = AppConfig::for_testing();
        let svc = MediaControlService::new(Arc::new(MockLiveKitClient::default()), cfg.clone());
        let room_id = Uuid::now_v7();
        let user_id = Uuid::now_v7();

        let creds = svc
            .issue_join_credentials(
                room_id,
                user_id,
                "Student Ali",
                &cfg.livekit_ws_url,
                MediaGrantPolicy {
                    can_publish: false,
                    can_subscribe: true,
                    can_publish_data: true,
                },
                false,
            )
            .unwrap();

        let mut val = Validation::new(Algorithm::HS256);
        val.validate_aud = false;
        let decoded = decode::<LiveKitClaims>(
            &creds.token,
            &DecodingKey::from_secret(cfg.livekit_api_secret.as_bytes()),
            &val,
        )
        .unwrap();

        assert_eq!(decoded.claims.video.room, room_id.to_string());
        assert!(!decoded.claims.video.can_publish);
        assert!(decoded.claims.video.can_subscribe);
        assert!(!creds.ice_servers.is_empty());

        // Webhook verification test
        let body = br#"{"event":"room_started","room":{"name":"test"}}"#;
        let hash_b64 = BASE64.encode(Sha256::digest(body));
        let now = Utc::now().timestamp();
        let wh_jwt = encode(
            &Header::new(Algorithm::HS256),
            &serde_json::json!({
                "iss": cfg.livekit_api_key,
                "nbf": now - 5,
                "exp": now + 60,
                "sha256": hash_b64,
            }),
            &EncodingKey::from_secret(cfg.livekit_api_secret.as_bytes()),
        )
        .unwrap();

        let evt = svc
            .verify_webhook(&format!("Bearer {wh_jwt}"), body)
            .unwrap();
        assert_eq!(evt.event, "room_started");

        // Tampered body fails
        assert!(
            svc.verify_webhook(&format!("Bearer {wh_jwt}"), b"{}")
                .is_err()
        );
    }
}
