# Object Storage & Recording Architecture

## 1. S3-Compatible Storage Design

Roomly stores classroom materials, user avatars, and room recordings in S3-compatible object storage (MinIO in local development; AWS S3, Ceph RGW, or S3-compatible storage in production).

### Bucket Layout
- `roomly-files`: Classroom handouts, attachments, and shared documents (`orgs/<org_id>/rooms/<room_id>/files/<file_id>/<filename>`).
- `roomly-recordings`: Completed MP4/WebM recordings and thumbnails (`orgs/<org_id>/rooms/<room_id>/recordings/<recording_id>/...`).

## 2. Presigned Upload & Download Flow

Application servers **never** proxy large file binaries:
1. Client sends `POST /api/v1/rooms/:room_id/files/presign-upload` with `filename`, `content_type`, and `size_bytes`.
2. Storage Service verifies room membership, org storage quota, MIME allowlist (e.g., PDF, DOCX, PPTX, PNG, JPEG, TXT, ZIP), and max size (`<= 100 MB` single PUT; `> 100 MB` multipart upload).
3. Storage Service creates a `pending` metadata row in `storage.files` and returns a 5-minute S3 `PUT` presigned URL.
4. Client uploads directly to S3, then calls `POST /api/v1/rooms/:room_id/files/:file_id/complete` to verify object existence (`HeadObject`) and mark the file `available`.
5. Downloads request a 5-minute S3 `GET` presigned URL with `Content-Disposition: attachment` and `X-Content-Type-Options` protections.

## 3. Recording & Retention Policies

- Recording requests trigger LiveKit Egress (`RoomComposite` or `TrackComposite`) writing segments/MP4 directly to `roomly-recordings`.
- Egress completion webhooks update `storage.recordings` with duration, byte size, and `expires_at = created_at + org.recording_retention_days`.
- A scheduled cleanup job deletes expired objects from S3 before marking metadata `expired`.
