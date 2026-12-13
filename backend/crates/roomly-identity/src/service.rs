use crate::models::{
    AuditLogEntry, AuthTokens, CredentialRecord, LoginInput, OrgMember, OrgRole, Organization,
    RefreshTokenRecord, RegisterInput, SessionInfo, UpdateProfileInput, UserProfile,
};
use crate::repo::IdentityRepository;
use chrono::{Duration, Utc};
use roomly_common::{
    AppConfig, AppError, AppResult,
    auth::{generate_opaque_token, hash_password, issue_access_token, sha256_hex, verify_password},
};
use serde_json::json;
use std::sync::Arc;
use uuid::Uuid;

pub struct IdentityAppService {
    repo: Arc<dyn IdentityRepository>,
    config: AppConfig,
}

impl IdentityAppService {
    pub fn new(repo: Arc<dyn IdentityRepository>, config: AppConfig) -> Self {
        Self { repo, config }
    }

    pub async fn register(&self, input: RegisterInput) -> AppResult<AuthTokens> {
        let email = normalize_email(&input.email)?;
        let display_name = validate_display_name(&input.display_name)?;
        let locale = validate_locale(input.locale.as_deref().unwrap_or("en"))?;
        let timezone = input.timezone.unwrap_or_else(|| "UTC".to_string());
        if timezone.trim().is_empty() || timezone.len() > 64 {
            return Err(AppError::bad_request(
                "INVALID_TIMEZONE",
                "Invalid timezone.",
            ));
        }

        let password_hash = hash_password(&input.password)?;
        let user_id = Uuid::now_v7();
        let now = Utc::now();

        let cred = CredentialRecord {
            user_id,
            email: email.clone(),
            password_hash,
            is_active: true,
        };
        let profile = UserProfile {
            user_id,
            email,
            display_name: display_name.clone(),
            avatar_key: None,
            locale,
            timezone,
            created_at: now,
            updated_at: now,
        };

        let slug = format!("org-{}", &user_id.simple().to_string()[..12]);
        let default_org = Organization {
            org_id: Uuid::now_v7(),
            name: format!("{display_name}'s Workspace"),
            slug,
            storage_quota_bytes: 10 * 1024 * 1024 * 1024,
            recording_retention_days: 30,
            created_at: now,
        };

        self.repo
            .create_account(cred, profile.clone(), default_org)
            .await?;

        self.repo
            .append_audit_log(AuditLogEntry {
                user_id: Some(user_id),
                event_type: "USER_REGISTERED".to_string(),
                ip_address: input.ip_address.clone(),
                metadata: json!({}),
                created_at: now,
            })
            .await?;

        self.start_session(profile, input.ip_address, input.user_agent)
            .await
    }

    pub async fn login(&self, input: LoginInput) -> AppResult<AuthTokens> {
        let email = normalize_email(&input.email)?;
        let cred = self
            .repo
            .find_credential_by_email(&email)
            .await?
            .ok_or_else(|| {
                AppError::unauthorized("INVALID_CREDENTIALS", "Invalid email or password.")
            })?;

        if !cred.is_active {
            return Err(AppError::forbidden(
                "ACCOUNT_DISABLED",
                "Account is disabled.",
            ));
        }

        if !verify_password(&input.password, &cred.password_hash)? {
            self.repo
                .append_audit_log(AuditLogEntry {
                    user_id: Some(cred.user_id),
                    event_type: "LOGIN_FAILED".to_string(),
                    ip_address: input.ip_address.clone(),
                    metadata: json!({}),
                    created_at: Utc::now(),
                })
                .await?;
            return Err(AppError::unauthorized(
                "INVALID_CREDENTIALS",
                "Invalid email or password.",
            ));
        }

        let profile = self
            .repo
            .get_profile(cred.user_id)
            .await?
            .ok_or_else(|| AppError::Internal("missing user profile for credential".into()))?;

        self.repo
            .append_audit_log(AuditLogEntry {
                user_id: Some(cred.user_id),
                event_type: "LOGIN_SUCCESS".to_string(),
                ip_address: input.ip_address.clone(),
                metadata: json!({}),
                created_at: Utc::now(),
            })
            .await?;

        self.start_session(profile, input.ip_address, input.user_agent)
            .await
    }

    pub async fn refresh(&self, raw_refresh_token: &str) -> AppResult<AuthTokens> {
        let token_hash = sha256_hex(raw_refresh_token);
        let record = self
            .repo
            .find_refresh_token_by_hash(&token_hash)
            .await?
            .ok_or_else(|| {
                AppError::unauthorized("INVALID_REFRESH_TOKEN", "Refresh token is invalid.")
            })?;

        if record.replaced_by_id.is_some() {
            return Err(self.handle_token_reuse(&record).await?);
        }

        if !self.repo.is_session_active(record.session_id).await? {
            return Err(AppError::unauthorized(
                "SESSION_REVOKED",
                "Session has been revoked.",
            ));
        }

        if record.revoked_at.is_some() {
            return Err(self.handle_token_reuse(&record).await?);
        }

        if record.expires_at <= Utc::now() {
            return Err(AppError::unauthorized(
                "REFRESH_TOKEN_EXPIRED",
                "Refresh token has expired.",
            ));
        }

        let new_raw = generate_opaque_token();
        let new_record = RefreshTokenRecord {
            token_id: Uuid::now_v7(),
            family_id: record.family_id,
            session_id: record.session_id,
            user_id: record.user_id,
            token_hash: sha256_hex(&new_raw),
            replaced_by_id: None,
            revoked_at: None,
            expires_at: Utc::now() + Duration::days(self.config.refresh_token_ttl_days),
        };

        self.repo
            .rotate_refresh_token(record.token_id, new_record)
            .await?;

        let (access_token, _) = issue_access_token(
            record.user_id,
            record.session_id,
            &self.config.jwt_secret,
            &self.config.jwt_issuer,
            &self.config.jwt_audience,
            self.config.access_token_ttl_secs,
        )?;

        let user = self
            .repo
            .get_profile(record.user_id)
            .await?
            .ok_or_else(|| AppError::not_found("USER_NOT_FOUND", "User not found."))?;

        Ok(AuthTokens {
            access_token,
            expires_in_secs: self.config.access_token_ttl_secs,
            refresh_token: new_raw,
            session_id: record.session_id,
            user,
        })
    }

    pub async fn logout(&self, user_id: Uuid, session_id: Uuid) -> AppResult<()> {
        self.repo.revoke_session(user_id, session_id).await?;
        Ok(())
    }

    pub async fn is_session_active(&self, session_id: Uuid) -> AppResult<bool> {
        self.repo.is_session_active(session_id).await
    }

    pub async fn list_sessions(&self, user_id: Uuid) -> AppResult<Vec<SessionInfo>> {
        self.repo.list_sessions(user_id).await
    }

    pub async fn revoke_session(&self, user_id: Uuid, session_id: Uuid) -> AppResult<()> {
        let revoked = self.repo.revoke_session(user_id, session_id).await?;
        if !revoked {
            return Err(AppError::not_found(
                "SESSION_NOT_FOUND",
                "Session not found.",
            ));
        }
        Ok(())
    }

    pub async fn get_profile(&self, user_id: Uuid) -> AppResult<UserProfile> {
        self.repo
            .get_profile(user_id)
            .await?
            .ok_or_else(|| AppError::not_found("USER_NOT_FOUND", "User profile not found."))
    }

    pub async fn update_profile(
        &self,
        user_id: Uuid,
        input: UpdateProfileInput,
    ) -> AppResult<UserProfile> {
        let mut profile = self.get_profile(user_id).await?;
        if let Some(name) = input.display_name {
            profile.display_name = validate_display_name(&name)?;
        }
        if let Some(locale) = input.locale {
            profile.locale = validate_locale(&locale)?;
        }
        if let Some(tz) = input.timezone {
            if tz.trim().is_empty() || tz.len() > 64 {
                return Err(AppError::bad_request(
                    "INVALID_TIMEZONE",
                    "Invalid timezone.",
                ));
            }
            profile.timezone = tz;
        }
        if let Some(avatar_key) = input.avatar_key {
            profile.avatar_key = if avatar_key.trim().is_empty() {
                None
            } else {
                Some(avatar_key)
            };
        }
        profile.updated_at = Utc::now();
        self.repo.update_profile(profile).await
    }

    pub async fn create_organization(
        &self,
        owner_user_id: Uuid,
        name: String,
        slug: String,
    ) -> AppResult<Organization> {
        let clean_name = name.trim();
        if clean_name.len() < 2 || clean_name.len() > 100 {
            return Err(AppError::bad_request(
                "INVALID_ORG_NAME",
                "Organization name must be 2-100 characters.",
            ));
        }
        let clean_slug = slug.trim().to_lowercase();
        if clean_slug.len() < 2
            || clean_slug.len() > 50
            || !clean_slug
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        {
            return Err(AppError::bad_request(
                "INVALID_ORG_SLUG",
                "Slug must contain lowercase letters, digits, or hyphens.",
            ));
        }

        let org = Organization {
            org_id: Uuid::now_v7(),
            name: clean_name.to_string(),
            slug: clean_slug,
            storage_quota_bytes: 10 * 1024 * 1024 * 1024,
            recording_retention_days: 30,
            created_at: Utc::now(),
        };
        self.repo
            .create_organization(org.clone(), owner_user_id)
            .await?;
        Ok(org)
    }

    pub async fn list_user_organizations(&self, user_id: Uuid) -> AppResult<Vec<Organization>> {
        self.repo.list_user_organizations(user_id).await
    }

    pub async fn check_org_membership(
        &self,
        org_id: Uuid,
        user_id: Uuid,
    ) -> AppResult<Option<OrgRole>> {
        self.repo.get_membership(org_id, user_id).await
    }

    pub async fn add_org_member(
        &self,
        org_id: Uuid,
        actor_user_id: Uuid,
        target_user_id: Uuid,
        role: OrgRole,
    ) -> AppResult<OrgMember> {
        let actor_role = self
            .repo
            .get_membership(org_id, actor_user_id)
            .await?
            .ok_or_else(|| {
                AppError::forbidden(
                    "NOT_ORG_MEMBER",
                    "You are not a member of this organization.",
                )
            })?;

        if !actor_role.can_manage_members() {
            return Err(AppError::forbidden(
                "INSUFFICIENT_ORG_ROLE",
                "Only owners or admins can manage members.",
            ));
        }
        if role == OrgRole::Owner && actor_role != OrgRole::Owner {
            return Err(AppError::forbidden(
                "ONLY_OWNER_CAN_PROMOTE_OWNER",
                "Only an owner can assign the owner role.",
            ));
        }

        // Ensure target user exists
        self.get_profile(target_user_id).await?;

        let member = OrgMember {
            org_id,
            user_id: target_user_id,
            role,
            created_at: Utc::now(),
        };
        self.repo.upsert_membership(member.clone()).await?;
        Ok(member)
    }

    pub async fn list_org_members(
        &self,
        org_id: Uuid,
        actor_user_id: Uuid,
    ) -> AppResult<Vec<OrgMember>> {
        if self
            .repo
            .get_membership(org_id, actor_user_id)
            .await?
            .is_none()
        {
            return Err(AppError::forbidden(
                "NOT_ORG_MEMBER",
                "You are not a member of this organization.",
            ));
        }
        self.repo.list_org_members(org_id).await
    }

    pub async fn list_audit_logs(&self, user_id: Uuid) -> AppResult<Vec<AuditLogEntry>> {
        self.repo.list_audit_logs(user_id).await
    }

    async fn handle_token_reuse(&self, record: &RefreshTokenRecord) -> AppResult<AppError> {
        self.repo.revoke_token_family(record.family_id).await?;
        self.repo
            .append_audit_log(AuditLogEntry {
                user_id: Some(record.user_id),
                event_type: "REFRESH_TOKEN_REUSE_DETECTED".to_string(),
                ip_address: None,
                metadata: json!({ "family_id": record.family_id }),
                created_at: Utc::now(),
            })
            .await?;
        Ok(AppError::unauthorized(
            "REFRESH_TOKEN_REUSE",
            "Refresh token reuse detected; session family revoked.",
        ))
    }

    async fn start_session(
        &self,
        profile: UserProfile,
        ip_address: Option<String>,
        user_agent: Option<String>,
    ) -> AppResult<AuthTokens> {
        let now = Utc::now();
        let session_id = Uuid::now_v7();
        let family_id = Uuid::now_v7();
        let raw_refresh = generate_opaque_token();

        let session = SessionInfo {
            session_id,
            user_id: profile.user_id,
            user_agent,
            ip_address,
            revoked_at: None,
            created_at: now,
            last_seen_at: now,
        };
        let rt = RefreshTokenRecord {
            token_id: Uuid::now_v7(),
            family_id,
            session_id,
            user_id: profile.user_id,
            token_hash: sha256_hex(&raw_refresh),
            replaced_by_id: None,
            revoked_at: None,
            expires_at: now + Duration::days(self.config.refresh_token_ttl_days),
        };

        self.repo.create_session_and_token(session, rt).await?;

        let (access_token, _) = issue_access_token(
            profile.user_id,
            session_id,
            &self.config.jwt_secret,
            &self.config.jwt_issuer,
            &self.config.jwt_audience,
            self.config.access_token_ttl_secs,
        )?;

        Ok(AuthTokens {
            access_token,
            expires_in_secs: self.config.access_token_ttl_secs,
            refresh_token: raw_refresh,
            session_id,
            user: profile,
        })
    }
}

fn normalize_email(raw: &str) -> AppResult<String> {
    let clean = raw.trim().to_lowercase();
    if clean.len() < 5 || !clean.contains('@') || !clean.contains('.') {
        return Err(AppError::bad_request(
            "INVALID_EMAIL",
            "Invalid email address.",
        ));
    }
    Ok(clean)
}

fn validate_display_name(raw: &str) -> AppResult<String> {
    let clean = raw.trim();
    if clean.len() < 2 || clean.len() > 80 {
        return Err(AppError::bad_request(
            "INVALID_DISPLAY_NAME",
            "Display name must be between 2 and 80 characters.",
        ));
    }
    Ok(clean.to_string())
}

fn validate_locale(raw: &str) -> AppResult<String> {
    match raw.trim() {
        "en" | "fa" => Ok(raw.trim().to_string()),
        _ => Err(AppError::bad_request(
            "UNSUPPORTED_LOCALE",
            "Supported locales are 'en' and 'fa'.",
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repo::InMemoryIdentityRepo;

    fn test_service() -> IdentityAppService {
        IdentityAppService::new(
            Arc::new(InMemoryIdentityRepo::new()),
            AppConfig::for_testing(),
        )
    }

    #[tokio::test]
    async fn register_login_refresh_and_reuse_detection() {
        let svc = test_service();
        let reg = svc
            .register(RegisterInput {
                email: "Teacher@Roomly.Test".to_string(),
                password: "StrongPassword123!".to_string(),
                display_name: "Dr. Sara".to_string(),
                locale: Some("fa".to_string()),
                timezone: Some("Asia/Tehran".to_string()),
                ip_address: Some("127.0.0.1".to_string()),
                user_agent: None,
            })
            .await
            .expect("register ok");

        assert_eq!(reg.user.locale, "fa");
        assert_eq!(reg.user.email, "teacher@roomly.test");

        // Login succeeds
        let logged = svc
            .login(LoginInput {
                email: "teacher@roomly.test".to_string(),
                password: "StrongPassword123!".to_string(),
                ip_address: None,
                user_agent: None,
            })
            .await
            .expect("login ok");

        // Refresh rotates token
        let rotated = svc
            .refresh(&logged.refresh_token)
            .await
            .expect("first refresh ok");
        assert_ne!(rotated.refresh_token, logged.refresh_token);

        // Reusing old token triggers family-wide revocation!
        let reuse_err = svc.refresh(&logged.refresh_token).await.unwrap_err();
        assert_eq!(reuse_err.error_code(), "REFRESH_TOKEN_REUSE");

        // Now even the newer token from that same family is rejected because the session family is revoked!
        let subsequent = svc.refresh(&rotated.refresh_token).await.unwrap_err();
        assert_eq!(subsequent.error_code(), "SESSION_REVOKED");

        let logs = svc.list_audit_logs(reg.user.user_id).await.unwrap();
        assert!(
            logs.iter()
                .any(|l| l.event_type == "REFRESH_TOKEN_REUSE_DETECTED")
        );
    }

    #[tokio::test]
    async fn session_revocation_and_org_rbac() {
        let svc = test_service();
        let owner = svc
            .register(RegisterInput {
                email: "owner@roomly.test".into(),
                password: "Password123!".into(),
                display_name: "Owner".into(),
                locale: None,
                timezone: None,
                ip_address: None,
                user_agent: None,
            })
            .await
            .unwrap();

        let member = svc
            .register(RegisterInput {
                email: "member@roomly.test".into(),
                password: "Password123!".into(),
                display_name: "Member".into(),
                locale: None,
                timezone: None,
                ip_address: None,
                user_agent: None,
            })
            .await
            .unwrap();

        let org = svc
            .create_organization(
                owner.user.user_id,
                "Sharif University".into(),
                "sharif-uni".into(),
            )
            .await
            .unwrap();

        // Non-member cannot list members
        let err = svc
            .list_org_members(org.org_id, member.user.user_id)
            .await
            .unwrap_err();
        assert_eq!(err.error_code(), "NOT_ORG_MEMBER");

        // Owner adds member
        svc.add_org_member(
            org.org_id,
            owner.user.user_id,
            member.user.user_id,
            OrgRole::Member,
        )
        .await
        .unwrap();

        assert_eq!(
            svc.list_org_members(org.org_id, member.user.user_id)
                .await
                .unwrap()
                .len(),
            2
        );

        // Revoking owner session disables refresh
        svc.revoke_session(owner.user.user_id, owner.session_id)
            .await
            .unwrap();
        assert!(!svc.is_session_active(owner.session_id).await.unwrap());
        let err = svc.refresh(&owner.refresh_token).await.unwrap_err();
        assert_eq!(err.error_code(), "SESSION_REVOKED");
    }
}
