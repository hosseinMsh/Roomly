# ADR-0007: Object Storage & Presigned Transfers

- **Status**: Accepted
- **Date**: 2026-12-13

## Context
Classroom file sharing (PDFs, slides, archives) and multi-hour MP4 recordings can reach hundreds of megabytes or gigabytes. Routing large binary streams through Rust API Gateway pods wastes memory, bandwidth, and worker threads.

## Decision
Use **S3-compatible object storage** (MinIO for local development; AWS S3 / Ceph RGW / Cloudflare R2 in production) with **short-lived presigned PUT/GET URLs** and **S3 multipart uploads** for large files.

## Alternatives Considered
- **Local POSIX/NFS volumes**: Fails to scale horizontally and creates a single point of failure.
- **Streaming through API Gateway**: Ties up HTTP server connections and doubles egress traffic.

## Consequences
- API servers handle only lightweight metadata validation and cryptographic URL signing.
- Strict CORS, MIME allowlist, size limit, and org quota checks remain enforced in `storage` service prior to issuing presigned URLs.
