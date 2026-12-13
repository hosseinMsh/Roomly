# Service Specification: Organization (`organization`)

- **Plane**: Control Plane (Rust)
- **Owns Schema**: `orgs` (`organizations`, `memberships`, `invitations`)
- **Responsibilities**:
  - Multi-tenant organization lifecycle (create, update settings, branding, recording retention days, storage quota).
  - Manage tenant memberships and roles (`owner`, `admin`, `member`).
  - Provide fast `CheckMembership` authorization checks to `room` and `storage`.
- **Boundaries & Dependencies**:
  - Owns tenant boundaries; no other service modifies `orgs.*`.
- **Security & Testing**:
  - Strictly prevents cross-tenant visibility or privilege escalation by non-admins.
  - Required tests: tenant isolation, membership role enforcement, last-owner protection (cannot demote/remove final owner).
- **Extension Points**: Per-organization billing tiers, custom domains, SSO configuration.
