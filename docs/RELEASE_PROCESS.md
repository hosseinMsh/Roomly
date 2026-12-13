# Release Process

## 1. Versioning
Roomly follows Semantic Versioning (`MAJOR.MINOR.PATCH`). Control-plane crates, Go media agent, and frontend share synchronized release tags (`vX.Y.Z`).

## 2. Pre-Release Validation Gates
1. All CI pipelines green (`cargo test`, `cargo clippy -- -D warnings`, `go test -race`, `pnpm typecheck`, `pnpm test`, Docker image builds).
2. Database migrations verified forward-compatible against previous release snapshot.
3. No unresolved critical/high security vulnerabilities.
4. `CHANGELOG.md` updated from `[Unreleased]` to `[vX.Y.Z]` with release date.
5. `docs/PROJECT_STATUS.md` updated.

## 3. Rollout Order
1. Apply database migrations (`expand` phase).
2. Deploy Control Plane services (`identity` -> `room`/`scheduler` -> `media-control`/`chat`/`storage` -> `gateway`).
3. Drain and upgrade Media Nodes rolling one-by-one (`draining` -> wait active rooms end -> upgrade -> `healthy`).
4. Deploy Frontend static bundle to CDN/edge.
5. Verify `/healthz`, `/readyz`, synthetic join probe, and Grafana error-rate dashboards.
