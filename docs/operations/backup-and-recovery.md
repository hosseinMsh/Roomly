# Operations Guide: Backup and Recovery

## 1. PostgreSQL Backups
- **Production**: Continuous WAL archiving (pgBackRest / CloudNativePG) to encrypted S3 bucket + daily base backups.
- **RPO / RTO Targets**: RPO `< 5 minutes`, RTO `< 30 minutes`.
- **Verification**: Automated weekly restore drill into an isolated staging PostgreSQL instance verifying `identity`, `rooms`, `chat`, and `storage` row counts and migration versions.

## 2. Object Storage (MinIO / S3)
- Enable bucket versioning and cross-AZ replication for `roomly-files` and `roomly-recordings`.
- Lifecycle rules handle expired recordings matching `storage.recordings.expires_at`.

## 3. Stateless & Ephemeral Components
- Redis, NATS JetStream ephemeral chat cache, and LiveKit node state do **not** require traditional backups; authoritative state lives in PostgreSQL and S3.
