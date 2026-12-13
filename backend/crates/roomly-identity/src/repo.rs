use crate::models::{
    AuditLogEntry, CredentialRecord, OrgMember, OrgRole, Organization, RefreshTokenRecord,
    SessionInfo, UserProfile,
};
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use roomly_common::{AppError, AppResult};
use sqlx::{PgPool, Row};
use std::collections::HashMap;
use tokio::sync::RwLock;
use uuid::Uuid;

#[async_trait]
pub trait IdentityRepository: Send + Sync {
    async fn create_account(
        &self,
        cred: CredentialRecord,
        profile: UserProfile,
        default_org: Organization,
    ) -> AppResult<()>;

    async fn find_credential_by_email(&self, email: &str) -> AppResult<Option<CredentialRecord>>;
    async fn get_profile(&self, user_id: Uuid) -> AppResult<Option<UserProfile>>;
    async fn update_profile(&self, profile: UserProfile) -> AppResult<UserProfile>;

    async fn create_session_and_token(
        &self,
        session: SessionInfo,
        token: RefreshTokenRecord,
    ) -> AppResult<()>;

    async fn find_refresh_token_by_hash(
        &self,
        token_hash: &str,
    ) -> AppResult<Option<RefreshTokenRecord>>;

    async fn rotate_refresh_token(
        &self,
        old_token_id: Uuid,
        new_token: RefreshTokenRecord,
    ) -> AppResult<()>;

    async fn revoke_token_family(&self, family_id: Uuid) -> AppResult<()>;
    async fn is_session_active(&self, session_id: Uuid) -> AppResult<bool>;
    async fn list_sessions(&self, user_id: Uuid) -> AppResult<Vec<SessionInfo>>;
    async fn revoke_session(&self, user_id: Uuid, session_id: Uuid) -> AppResult<bool>;

    async fn append_audit_log(&self, entry: AuditLogEntry) -> AppResult<()>;
    async fn list_audit_logs(&self, user_id: Uuid) -> AppResult<Vec<AuditLogEntry>>;

    async fn create_organization(&self, org: Organization, owner_user_id: Uuid) -> AppResult<()>;
    async fn list_user_organizations(&self, user_id: Uuid) -> AppResult<Vec<Organization>>;
    async fn get_membership(&self, org_id: Uuid, user_id: Uuid) -> AppResult<Option<OrgRole>>;
    async fn upsert_membership(&self, member: OrgMember) -> AppResult<()>;
    async fn list_org_members(&self, org_id: Uuid) -> AppResult<Vec<OrgMember>>;
}

#[derive(Default)]
struct MemoryState {
    credentials_by_email: HashMap<String, CredentialRecord>,
    profiles: HashMap<Uuid, UserProfile>,
    sessions: HashMap<Uuid, SessionInfo>,
    refresh_tokens_by_id: HashMap<Uuid, RefreshTokenRecord>,
    token_id_by_hash: HashMap<String, Uuid>,
    audit_logs: Vec<AuditLogEntry>,
    orgs: HashMap<Uuid, Organization>,
    org_slugs: HashMap<String, Uuid>,
    memberships: HashMap<(Uuid, Uuid), OrgMember>,
}

/// Thread-safe in-memory repository preserving identical invariants for unit and HTTP tests.
#[derive(Default)]
pub struct InMemoryIdentityRepo {
    state: RwLock<MemoryState>,
}

impl InMemoryIdentityRepo {
    pub fn new() -> Self {
        Self::default()
    }
}

#[async_trait]
impl IdentityRepository for InMemoryIdentityRepo {
    async fn create_account(
        &self,
        cred: CredentialRecord,
        profile: UserProfile,
        default_org: Organization,
    ) -> AppResult<()> {
        let mut guard = self.state.write().await;
        if guard.credentials_by_email.contains_key(&cred.email) {
            return Err(AppError::conflict(
                "EMAIL_ALREADY_EXISTS",
                "An account with this email already exists.",
            ));
        }
        if guard.org_slugs.contains_key(&default_org.slug) {
            return Err(AppError::conflict(
                "ORG_SLUG_EXISTS",
                "Organization slug already exists.",
            ));
        }
        let org_id = default_org.org_id;
        let user_id = cred.user_id;
        guard.credentials_by_email.insert(cred.email.clone(), cred);
        guard.profiles.insert(user_id, profile);
        guard
            .org_slugs
            .insert(default_org.slug.clone(), default_org.org_id);
        guard.orgs.insert(org_id, default_org);
        guard.memberships.insert(
            (org_id, user_id),
            OrgMember {
                org_id,
                user_id,
                role: OrgRole::Owner,
                created_at: Utc::now(),
            },
        );
        Ok(())
    }

    async fn find_credential_by_email(&self, email: &str) -> AppResult<Option<CredentialRecord>> {
        let guard = self.state.read().await;
        Ok(guard.credentials_by_email.get(email).cloned())
    }

    async fn get_profile(&self, user_id: Uuid) -> AppResult<Option<UserProfile>> {
        let guard = self.state.read().await;
        Ok(guard.profiles.get(&user_id).cloned())
    }

    async fn update_profile(&self, profile: UserProfile) -> AppResult<UserProfile> {
        let mut guard = self.state.write().await;
        guard.profiles.insert(profile.user_id, profile.clone());
        Ok(profile)
    }

    async fn create_session_and_token(
        &self,
        session: SessionInfo,
        token: RefreshTokenRecord,
    ) -> AppResult<()> {
        let mut guard = self.state.write().await;
        guard.sessions.insert(session.session_id, session);
        guard
            .token_id_by_hash
            .insert(token.token_hash.clone(), token.token_id);
        guard.refresh_tokens_by_id.insert(token.token_id, token);
        Ok(())
    }

    async fn find_refresh_token_by_hash(
        &self,
        token_hash: &str,
    ) -> AppResult<Option<RefreshTokenRecord>> {
        let guard = self.state.read().await;
        let Some(id) = guard.token_id_by_hash.get(token_hash) else {
            return Ok(None);
        };
        Ok(guard.refresh_tokens_by_id.get(id).cloned())
    }

    async fn rotate_refresh_token(
        &self,
        old_token_id: Uuid,
        new_token: RefreshTokenRecord,
    ) -> AppResult<()> {
        let mut guard = self.state.write().await;
        let new_id = new_token.token_id;
        let session_id = new_token.session_id;
        if let Some(old) = guard.refresh_tokens_by_id.get_mut(&old_token_id) {
            if old.replaced_by_id.is_some() || old.revoked_at.is_some() {
                return Err(AppError::unauthorized(
                    "REFRESH_TOKEN_REUSE",
                    "Refresh token reuse detected.",
                ));
            }
            old.replaced_by_id = Some(new_id);
        }
        if let Some(session) = guard.sessions.get_mut(&session_id) {
            session.last_seen_at = Utc::now();
        }
        guard
            .token_id_by_hash
            .insert(new_token.token_hash.clone(), new_id);
        guard.refresh_tokens_by_id.insert(new_id, new_token);
        Ok(())
    }

    async fn revoke_token_family(&self, family_id: Uuid) -> AppResult<()> {
        let mut guard = self.state.write().await;
        let now = Utc::now();
        let mut affected_sessions = Vec::new();
        for tok in guard.refresh_tokens_by_id.values_mut() {
            if tok.family_id == family_id {
                tok.revoked_at = Some(now);
                affected_sessions.push(tok.session_id);
            }
        }
        for sid in affected_sessions {
            if let Some(session) = guard.sessions.get_mut(&sid) {
                session.revoked_at = Some(now);
            }
        }
        Ok(())
    }

    async fn is_session_active(&self, session_id: Uuid) -> AppResult<bool> {
        let guard = self.state.read().await;
        Ok(guard
            .sessions
            .get(&session_id)
            .is_some_and(|s| s.revoked_at.is_none()))
    }

    async fn list_sessions(&self, user_id: Uuid) -> AppResult<Vec<SessionInfo>> {
        let guard = self.state.read().await;
        let mut list: Vec<_> = guard
            .sessions
            .values()
            .filter(|s| s.user_id == user_id)
            .cloned()
            .collect();
        list.sort_by_key(|a| std::cmp::Reverse(a.created_at));
        Ok(list)
    }

    async fn revoke_session(&self, user_id: Uuid, session_id: Uuid) -> AppResult<bool> {
        let mut guard = self.state.write().await;
        let now = Utc::now();
        let Some(session) = guard.sessions.get_mut(&session_id) else {
            return Ok(false);
        };
        if session.user_id != user_id {
            return Ok(false);
        }
        session.revoked_at = Some(now);
        for tok in guard.refresh_tokens_by_id.values_mut() {
            if tok.session_id == session_id {
                tok.revoked_at = Some(now);
            }
        }
        Ok(true)
    }

    async fn append_audit_log(&self, entry: AuditLogEntry) -> AppResult<()> {
        let mut guard = self.state.write().await;
        guard.audit_logs.push(entry);
        Ok(())
    }

    async fn list_audit_logs(&self, user_id: Uuid) -> AppResult<Vec<AuditLogEntry>> {
        let guard = self.state.read().await;
        Ok(guard
            .audit_logs
            .iter()
            .filter(|e| e.user_id == Some(user_id))
            .cloned()
            .collect())
    }

    async fn create_organization(&self, org: Organization, owner_user_id: Uuid) -> AppResult<()> {
        let mut guard = self.state.write().await;
        if guard.org_slugs.contains_key(&org.slug) {
            return Err(AppError::conflict(
                "ORG_SLUG_EXISTS",
                "Organization slug already exists.",
            ));
        }
        let org_id = org.org_id;
        guard.org_slugs.insert(org.slug.clone(), org_id);
        guard.orgs.insert(org_id, org);
        guard.memberships.insert(
            (org_id, owner_user_id),
            OrgMember {
                org_id,
                user_id: owner_user_id,
                role: OrgRole::Owner,
                created_at: Utc::now(),
            },
        );
        Ok(())
    }

    async fn list_user_organizations(&self, user_id: Uuid) -> AppResult<Vec<Organization>> {
        let guard = self.state.read().await;
        let mut result = Vec::new();
        for (org_id, uid) in guard.memberships.keys() {
            if *uid == user_id
                && let Some(org) = guard.orgs.get(org_id)
            {
                result.push(org.clone());
            }
        }
        result.sort_by_key(|a| a.created_at);
        Ok(result)
    }

    async fn get_membership(&self, org_id: Uuid, user_id: Uuid) -> AppResult<Option<OrgRole>> {
        let guard = self.state.read().await;
        Ok(guard.memberships.get(&(org_id, user_id)).map(|m| m.role))
    }

    async fn upsert_membership(&self, member: OrgMember) -> AppResult<()> {
        let mut guard = self.state.write().await;
        guard
            .memberships
            .insert((member.org_id, member.user_id), member);
        Ok(())
    }

    async fn list_org_members(&self, org_id: Uuid) -> AppResult<Vec<OrgMember>> {
        let guard = self.state.read().await;
        Ok(guard
            .memberships
            .iter()
            .filter(|((oid, _), _)| *oid == org_id)
            .map(|(_, m)| m.clone())
            .collect())
    }
}

/// PostgreSQL-backed repository executing schema-isolated queries.
pub struct PgIdentityRepo {
    pool: PgPool,
}

impl PgIdentityRepo {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

fn map_sqlx(err: sqlx::Error) -> AppError {
    if let sqlx::Error::Database(db_err) = &err
        && db_err.is_unique_violation()
    {
        return AppError::conflict("RESOURCE_CONFLICT", "Resource already exists.");
    }
    AppError::Internal(format!("database error: {err}"))
}

#[async_trait]
impl IdentityRepository for PgIdentityRepo {
    async fn create_account(
        &self,
        cred: CredentialRecord,
        profile: UserProfile,
        default_org: Organization,
    ) -> AppResult<()> {
        let mut tx = self.pool.begin().await.map_err(map_sqlx)?;

        sqlx::query(
            "INSERT INTO identity.credentials (user_id, email, password_hash, is_active) VALUES ($1, $2, $3, $4)",
        )
        .bind(cred.user_id)
        .bind(&cred.email)
        .bind(&cred.password_hash)
        .bind(cred.is_active)
        .execute(&mut *tx)
        .await
        .map_err(map_sqlx)?;

        sqlx::query(
            "INSERT INTO users.profiles (user_id, email, display_name, avatar_key, locale, timezone) VALUES ($1, $2, $3, $4, $5, $6)",
        )
        .bind(profile.user_id)
        .bind(&profile.email)
        .bind(&profile.display_name)
        .bind(&profile.avatar_key)
        .bind(&profile.locale)
        .bind(&profile.timezone)
        .execute(&mut *tx)
        .await
        .map_err(map_sqlx)?;

        sqlx::query(
            "INSERT INTO orgs.organizations (org_id, name, slug, storage_quota_bytes, recording_retention_days) VALUES ($1, $2, $3, $4, $5)",
        )
        .bind(default_org.org_id)
        .bind(&default_org.name)
        .bind(&default_org.slug)
        .bind(default_org.storage_quota_bytes)
        .bind(default_org.recording_retention_days)
        .execute(&mut *tx)
        .await
        .map_err(map_sqlx)?;

        sqlx::query(
            "INSERT INTO orgs.memberships (org_id, user_id, role) VALUES ($1, $2, 'owner')",
        )
        .bind(default_org.org_id)
        .bind(cred.user_id)
        .execute(&mut *tx)
        .await
        .map_err(map_sqlx)?;

        tx.commit().await.map_err(map_sqlx)?;
        Ok(())
    }

    async fn find_credential_by_email(&self, email: &str) -> AppResult<Option<CredentialRecord>> {
        let row = sqlx::query(
            "SELECT user_id, email, password_hash, is_active FROM identity.credentials WHERE email = $1",
        )
        .bind(email)
        .fetch_optional(&self.pool)
        .await
        .map_err(map_sqlx)?;

        Ok(row.map(|r| CredentialRecord {
            user_id: r.get("user_id"),
            email: r.get("email"),
            password_hash: r.get("password_hash"),
            is_active: r.get("is_active"),
        }))
    }

    async fn get_profile(&self, user_id: Uuid) -> AppResult<Option<UserProfile>> {
        let row = sqlx::query(
            "SELECT user_id, email, display_name, avatar_key, locale, timezone, created_at, updated_at FROM users.profiles WHERE user_id = $1",
        )
        .bind(user_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(map_sqlx)?;

        Ok(row.map(|r| UserProfile {
            user_id: r.get("user_id"),
            email: r.get("email"),
            display_name: r.get("display_name"),
            avatar_key: r.get("avatar_key"),
            locale: r.get("locale"),
            timezone: r.get("timezone"),
            created_at: r.get("created_at"),
            updated_at: r.get("updated_at"),
        }))
    }

    async fn update_profile(&self, profile: UserProfile) -> AppResult<UserProfile> {
        sqlx::query(
            "UPDATE users.profiles SET display_name = $2, avatar_key = $3, locale = $4, timezone = $5, updated_at = $6 WHERE user_id = $1",
        )
        .bind(profile.user_id)
        .bind(&profile.display_name)
        .bind(&profile.avatar_key)
        .bind(&profile.locale)
        .bind(&profile.timezone)
        .bind(profile.updated_at)
        .execute(&self.pool)
        .await
        .map_err(map_sqlx)?;
        Ok(profile)
    }

    async fn create_session_and_token(
        &self,
        session: SessionInfo,
        token: RefreshTokenRecord,
    ) -> AppResult<()> {
        let mut tx = self.pool.begin().await.map_err(map_sqlx)?;
        sqlx::query(
            "INSERT INTO identity.sessions (session_id, user_id, user_agent, ip_address, created_at, last_seen_at) VALUES ($1, $2, $3, $4, $5, $6)",
        )
        .bind(session.session_id)
        .bind(session.user_id)
        .bind(&session.user_agent)
        .bind(&session.ip_address)
        .bind(session.created_at)
        .bind(session.last_seen_at)
        .execute(&mut *tx)
        .await
        .map_err(map_sqlx)?;

        sqlx::query(
            "INSERT INTO identity.refresh_tokens (token_id, family_id, session_id, user_id, token_hash, expires_at) VALUES ($1, $2, $3, $4, $5, $6)",
        )
        .bind(token.token_id)
        .bind(token.family_id)
        .bind(token.session_id)
        .bind(token.user_id)
        .bind(&token.token_hash)
        .bind(token.expires_at)
        .execute(&mut *tx)
        .await
        .map_err(map_sqlx)?;

        tx.commit().await.map_err(map_sqlx)?;
        Ok(())
    }

    async fn find_refresh_token_by_hash(
        &self,
        token_hash: &str,
    ) -> AppResult<Option<RefreshTokenRecord>> {
        let row = sqlx::query(
            "SELECT token_id, family_id, session_id, user_id, token_hash, replaced_by_id, revoked_at, expires_at FROM identity.refresh_tokens WHERE token_hash = $1",
        )
        .bind(token_hash)
        .fetch_optional(&self.pool)
        .await
        .map_err(map_sqlx)?;

        Ok(row.map(|r| RefreshTokenRecord {
            token_id: r.get("token_id"),
            family_id: r.get("family_id"),
            session_id: r.get("session_id"),
            user_id: r.get("user_id"),
            token_hash: r.get("token_hash"),
            replaced_by_id: r.get("replaced_by_id"),
            revoked_at: r.get("revoked_at"),
            expires_at: r.get("expires_at"),
        }))
    }

    async fn rotate_refresh_token(
        &self,
        old_token_id: Uuid,
        new_token: RefreshTokenRecord,
    ) -> AppResult<()> {
        let mut tx = self.pool.begin().await.map_err(map_sqlx)?;
        let res = sqlx::query(
            "UPDATE identity.refresh_tokens SET replaced_by_id = $2 WHERE token_id = $1 AND replaced_by_id IS NULL AND revoked_at IS NULL",
        )
        .bind(old_token_id)
        .bind(new_token.token_id)
        .execute(&mut *tx)
        .await
        .map_err(map_sqlx)?;

        if res.rows_affected() == 0 {
            return Err(AppError::unauthorized(
                "REFRESH_TOKEN_REUSE",
                "Refresh token reuse detected.",
            ));
        }

        sqlx::query(
            "INSERT INTO identity.refresh_tokens (token_id, family_id, session_id, user_id, token_hash, expires_at) VALUES ($1, $2, $3, $4, $5, $6)",
        )
        .bind(new_token.token_id)
        .bind(new_token.family_id)
        .bind(new_token.session_id)
        .bind(new_token.user_id)
        .bind(&new_token.token_hash)
        .bind(new_token.expires_at)
        .execute(&mut *tx)
        .await
        .map_err(map_sqlx)?;

        sqlx::query("UPDATE identity.sessions SET last_seen_at = NOW() WHERE session_id = $1")
            .bind(new_token.session_id)
            .execute(&mut *tx)
            .await
            .map_err(map_sqlx)?;

        tx.commit().await.map_err(map_sqlx)?;
        Ok(())
    }

    async fn revoke_token_family(&self, family_id: Uuid) -> AppResult<()> {
        let mut tx = self.pool.begin().await.map_err(map_sqlx)?;
        sqlx::query(
            "UPDATE identity.refresh_tokens SET revoked_at = NOW() WHERE family_id = $1 AND revoked_at IS NULL",
        )
        .bind(family_id)
        .execute(&mut *tx)
        .await
        .map_err(map_sqlx)?;

        sqlx::query(
            "UPDATE identity.sessions SET revoked_at = NOW() WHERE session_id IN (SELECT session_id FROM identity.refresh_tokens WHERE family_id = $1)",
        )
        .bind(family_id)
        .execute(&mut *tx)
        .await
        .map_err(map_sqlx)?;

        tx.commit().await.map_err(map_sqlx)?;
        Ok(())
    }

    async fn is_session_active(&self, session_id: Uuid) -> AppResult<bool> {
        let row = sqlx::query("SELECT revoked_at FROM identity.sessions WHERE session_id = $1")
            .bind(session_id)
            .fetch_optional(&self.pool)
            .await
            .map_err(map_sqlx)?;
        Ok(row.is_some_and(|r| r.get::<Option<DateTime<Utc>>, _>("revoked_at").is_none()))
    }

    async fn list_sessions(&self, user_id: Uuid) -> AppResult<Vec<SessionInfo>> {
        let rows = sqlx::query(
            "SELECT session_id, user_id, user_agent, ip_address, revoked_at, created_at, last_seen_at FROM identity.sessions WHERE user_id = $1 ORDER BY created_at DESC",
        )
        .bind(user_id)
        .fetch_all(&self.pool)
        .await
        .map_err(map_sqlx)?;

        Ok(rows
            .into_iter()
            .map(|r| SessionInfo {
                session_id: r.get("session_id"),
                user_id: r.get("user_id"),
                user_agent: r.get("user_agent"),
                ip_address: r.get("ip_address"),
                revoked_at: r.get("revoked_at"),
                created_at: r.get("created_at"),
                last_seen_at: r.get("last_seen_at"),
            })
            .collect())
    }

    async fn revoke_session(&self, user_id: Uuid, session_id: Uuid) -> AppResult<bool> {
        let mut tx = self.pool.begin().await.map_err(map_sqlx)?;
        let res = sqlx::query(
            "UPDATE identity.sessions SET revoked_at = NOW() WHERE session_id = $1 AND user_id = $2",
        )
        .bind(session_id)
        .bind(user_id)
        .execute(&mut *tx)
        .await
        .map_err(map_sqlx)?;

        if res.rows_affected() == 0 {
            return Ok(false);
        }

        sqlx::query(
            "UPDATE identity.refresh_tokens SET revoked_at = NOW() WHERE session_id = $1 AND revoked_at IS NULL",
        )
        .bind(session_id)
        .execute(&mut *tx)
        .await
        .map_err(map_sqlx)?;

        tx.commit().await.map_err(map_sqlx)?;
        Ok(true)
    }

    async fn append_audit_log(&self, entry: AuditLogEntry) -> AppResult<()> {
        sqlx::query(
            "INSERT INTO identity.audit_logs (user_id, event_type, ip_address, metadata, created_at) VALUES ($1, $2, $3, $4, $5)",
        )
        .bind(entry.user_id)
        .bind(&entry.event_type)
        .bind(&entry.ip_address)
        .bind(&entry.metadata)
        .bind(entry.created_at)
        .execute(&self.pool)
        .await
        .map_err(map_sqlx)?;
        Ok(())
    }

    async fn list_audit_logs(&self, user_id: Uuid) -> AppResult<Vec<AuditLogEntry>> {
        let rows = sqlx::query(
            "SELECT user_id, event_type, ip_address, metadata, created_at FROM identity.audit_logs WHERE user_id = $1 ORDER BY created_at DESC LIMIT 100",
        )
        .bind(user_id)
        .fetch_all(&self.pool)
        .await
        .map_err(map_sqlx)?;

        Ok(rows
            .into_iter()
            .map(|r| AuditLogEntry {
                user_id: r.get("user_id"),
                event_type: r.get("event_type"),
                ip_address: r.get("ip_address"),
                metadata: r.get("metadata"),
                created_at: r.get("created_at"),
            })
            .collect())
    }

    async fn create_organization(&self, org: Organization, owner_user_id: Uuid) -> AppResult<()> {
        let mut tx = self.pool.begin().await.map_err(map_sqlx)?;
        sqlx::query(
            "INSERT INTO orgs.organizations (org_id, name, slug, storage_quota_bytes, recording_retention_days) VALUES ($1, $2, $3, $4, $5)",
        )
        .bind(org.org_id)
        .bind(&org.name)
        .bind(&org.slug)
        .bind(org.storage_quota_bytes)
        .bind(org.recording_retention_days)
        .execute(&mut *tx)
        .await
        .map_err(map_sqlx)?;

        sqlx::query(
            "INSERT INTO orgs.memberships (org_id, user_id, role) VALUES ($1, $2, 'owner')",
        )
        .bind(org.org_id)
        .bind(owner_user_id)
        .execute(&mut *tx)
        .await
        .map_err(map_sqlx)?;

        tx.commit().await.map_err(map_sqlx)?;
        Ok(())
    }

    async fn list_user_organizations(&self, user_id: Uuid) -> AppResult<Vec<Organization>> {
        let rows = sqlx::query(
            "SELECT o.org_id, o.name, o.slug, o.storage_quota_bytes, o.recording_retention_days, o.created_at FROM orgs.organizations o INNER JOIN orgs.memberships m ON o.org_id = m.org_id WHERE m.user_id = $1 ORDER BY o.created_at ASC",
        )
        .bind(user_id)
        .fetch_all(&self.pool)
        .await
        .map_err(map_sqlx)?;

        Ok(rows
            .into_iter()
            .map(|r| Organization {
                org_id: r.get("org_id"),
                name: r.get("name"),
                slug: r.get("slug"),
                storage_quota_bytes: r.get("storage_quota_bytes"),
                recording_retention_days: r.get("recording_retention_days"),
                created_at: r.get("created_at"),
            })
            .collect())
    }

    async fn get_membership(&self, org_id: Uuid, user_id: Uuid) -> AppResult<Option<OrgRole>> {
        let row =
            sqlx::query("SELECT role FROM orgs.memberships WHERE org_id = $1 AND user_id = $2")
                .bind(org_id)
                .bind(user_id)
                .fetch_optional(&self.pool)
                .await
                .map_err(map_sqlx)?;

        Ok(row.and_then(|r| OrgRole::parse(r.get::<&str, _>("role"))))
    }

    async fn upsert_membership(&self, member: OrgMember) -> AppResult<()> {
        sqlx::query(
            "INSERT INTO orgs.memberships (org_id, user_id, role) VALUES ($1, $2, $3) ON CONFLICT (org_id, user_id) DO UPDATE SET role = EXCLUDED.role",
        )
        .bind(member.org_id)
        .bind(member.user_id)
        .bind(member.role.as_str())
        .execute(&self.pool)
        .await
        .map_err(map_sqlx)?;
        Ok(())
    }

    async fn list_org_members(&self, org_id: Uuid) -> AppResult<Vec<OrgMember>> {
        let rows = sqlx::query(
            "SELECT org_id, user_id, role, created_at FROM orgs.memberships WHERE org_id = $1 ORDER BY created_at ASC",
        )
        .bind(org_id)
        .fetch_all(&self.pool)
        .await
        .map_err(map_sqlx)?;

        Ok(rows
            .into_iter()
            .filter_map(|r| {
                Some(OrgMember {
                    org_id: r.get("org_id"),
                    user_id: r.get("user_id"),
                    role: OrgRole::parse(r.get::<&str, _>("role"))?,
                    created_at: r.get("created_at"),
                })
            })
            .collect())
    }
}
