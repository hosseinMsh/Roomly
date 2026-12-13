# Operations Guide: Local Development

## 1. Backing Infrastructure Only (Recommended for Fast Rust/Frontend Iteration)

```bash
cp .env.example .env
docker compose -f infra/docker/docker-compose.yml up -d
```

Services started:
- PostgreSQL 16 (`localhost:5432`)
- Redis 7 (`localhost:6379`)
- NATS JetStream (`localhost:4222`, monitor `localhost:8222`)
- MinIO (`localhost:9000`, console `localhost:9001`)
- LiveKit Server (`localhost:7880`)
- `coturn` (`localhost:3478`)

Then run the Rust control plane and Vite frontend natively:
```bash
set -a && source .env && set +a
cd backend && cargo run --bin roomly-server
# In a second terminal:
cd frontend && pnpm install && pnpm dev
```

## 2. Full Containerized Stack (`--profile app`)

To run `roomly-server`, `media-agent`, and `frontend` (Nginx on `:5173`) inside Docker alongside the backing services:

```bash
cp .env.example .env
docker compose -f infra/docker/docker-compose.yml --profile app up --build -d
```

Optional observability stack (Prometheus `:9091`, Loki `:3100`, Grafana `:3001`):
```bash
docker compose -f infra/docker/docker-compose.yml --profile observability up -d
```

> [!NOTE]
> Update `infra/docker/livekit.yaml` `webhook.urls` to `http://roomly-server:8080/api/v1/webhooks/livekit` when `roomly-server` runs inside the Compose network (`--profile app`).

## 3. Running Without Docker (Host Fallback)

When Docker, PostgreSQL, or LiveKit are unavailable on a workstation:
- Run `cd backend && cargo run --bin roomly-server` (without `DATABASE_URL`): `roomly-server` boots in `development` mode with in-memory repositories, `MockLiveKitClient`, and an auto-registered `media-local-1` node.
- Run `cd frontend && pnpm dev`: Vite serves `http://localhost:5173` and proxies `/api` and `/ws` to `http://localhost:8080`.
- Run `./scripts/verify-all.sh` to validate Rust (`fmt`, `clippy`, `test`), Frontend (`typecheck`, `lint`, `test`, `build`), and infra configs.

## 4. Docker Registry Mirror Setup & Verification Log
- **Docker Registry Mirrors (`~/.docker/daemon.json`)**: On networks where `registry-1.docker.io` returns `403 Forbidden`, configure `registry-mirrors` (for example `https://docker.arvancloud.ir`, `https://focker.ir`, `https://docker.iranserver.com`) and restart Docker Desktop.
- **Buildx Builder Selection**: Ensure the built-in Docker Engine builder is active (`docker buildx use desktop-linux` on Docker Desktop) so builds do not attempt to pull an external `moby/buildkit:buildx-stable-1` container image.
- **Verified Docker Fixes & Runtime Run (2026-12-13)**:
  - Switched `minio` image tag in `infra/docker/docker-compose.yml` from `RELEASE.2024-11-07T00-52-20Z` (502 on mirror) to `minio/minio:latest`.
  - Updated `backend/services/roomly-server/src/state.rs` so `media-local-1` is auto-registered only when running in-memory (`pg_pool.is_none()`), preventing stale synthetic nodes from competing with live `roomly-media-agent` heartbeats in PostgreSQL.
  - Added `--skip-node-register` and `--media-api-url` to `benchmarks/signaling_load.py` for running against live Docker Compose Media Nodes (`media-docker-1`).
  - Verified full `--profile app` Compose stack (`postgres`, `redis`, `nats`, `minio`, `minio-init`, `livekit`, `coturn`, `roomly-server`, `media-agent`, `frontend`), MinIO SigV4 presigned PUT/GET, LiveKit `CreateRoom` + verified `room_started` webhook, and `go vet` + `go test -race` inside `golang:1.23-alpine`.
