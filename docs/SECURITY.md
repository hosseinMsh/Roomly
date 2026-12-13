# Security Architecture

## 1. Defense-in-Depth Controls

| Layer | Control | Implementation |
| :--- | :--- | :--- |
| Password Storage | Argon2id with unique 16-byte cryptographic salt per user | `argon2` crate (`m=19456 KiB, t=2, p=1` min) |
| API Authentication | Short-lived JWT (`<= 15m`) + rotating opaque refresh token (`SHA-256` hashed in DB) | `jsonwebtoken` + reuse-detection family revocation |
| Authorization | Multi-tenant RBAC (Org role + Room role) enforced on every handler | Middleware + Room Service authorization |
| Media Plane Isolation | Room-scoped LiveKit JWT (`<= 10m`) with explicit `canPublish` / `canSubscribe` grants | `media-control` mints per-join LiveKit grants |
| Rate Limiting | Redis sliding-window/token-bucket rate limits on auth, join, chat, presign | Per-IP and per-User keys |
| Input & File Validation | Strict length, format, MIME allowlist, max file size checks before DB/S3 writes | Typed request DTO validators |
| Transport Encryption | TLS 1.3 at edge; DTLS-SRTP for WebRTC; mTLS for internal prod mesh | Reverse proxy / Ingress + LiveKit + `coturn` |
| Audit Logging | Immutable append-only audit records for auth failures, token reuse, bans, role changes | `identity.audit_logs` |

## 2. Secret Management Rules
- Never commit `.env` files, private keys, or production credentials. Provide `.env.example` with safe local-dev placeholders.
- Never log `Authorization` headers, passwords, refresh tokens, LiveKit secrets, or presigned URL query signatures.
- Never send S3 credentials, LiveKit API secret, or internal database URLs to the frontend.
