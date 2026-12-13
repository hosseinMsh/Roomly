# Service Specification: Identity (`identity`)

- **Plane**: Control Plane (Rust)
- **Owns Schema**: `identity` (`credentials`, `refresh_tokens`, `sessions`, `audit_logs`)
- **Responsibilities**:
  - Account registration and Argon2id password hashing.
  - Access JWT issuance (`<= 15m` TTL) and verification keys.
  - Single-use rotating refresh tokens (`SHA-256` hashed) with family-wide reuse revocation.
  - Session listing, individual/global session revocation, and immutable security audit logging.
- **Boundaries & Dependencies**:
  - Calls `UserService.CreateProfile` (or emits `identity.user_registered.v1` outbox event) on registration.
  - Never stores display preferences or organization memberships.
- **Security & Testing**:
  - Rate-limited login/register endpoints; constant-time password verification behavior; never logs raw passwords or tokens.
  - Required tests: Argon2id round-trip, token expiration, refresh rotation, reuse detection revoking whole `family_id`, concurrent refresh race safety.
- **Extension Points**: OIDC / SAML SSO providers per organization (`orgs` SSO config).
