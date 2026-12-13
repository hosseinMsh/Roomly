# Service Specification: Storage (`storage`)

- **Plane**: Control Plane (Rust)
- **Owns Schema**: `storage` (`files`, `multipart_uploads`, `recordings`)
- **Responsibilities**:
  - Enforce organization quotas, MIME allowlists, and max size limits before issuing S3 presigned `PUT` / multipart upload URLs.
  - Issue short-lived S3 presigned `GET` URLs after verifying room access.
  - Track recording metadata and enforce retention expiration cleanup.
- **Boundaries & Dependencies**:
  - Never buffers or proxies uploaded file binaries through Rust HTTP handlers.
- **Security & Testing**:
  - Path traversal sanitization on filenames, strict MIME allowlist, quota enforcement, expired object cleanup verification.
- **Extension Points**: Async antivirus/malware scanning worker triggered by `storage.file_uploaded.v1`.
