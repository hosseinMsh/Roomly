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

## 4. Known Docker Audit Fixes & Host Verification Note
- **Static Dockerfile & Compose Audit (2026-12-13)**:
  - Added root `.dockerignore` to exclude `backend/target/` and `frontend/node_modules/` from container build contexts.
  - Updated `backend/Dockerfile` to `rust:bookworm` (supporting Rust 2024 edition and modern `Cargo.lock` dependencies) and added `curl` for container healthchecks.
  - Updated `frontend/Dockerfile` to copy `pnpm-workspace.yaml` (`allowBuilds: esbuild`) and added `frontend/nginx.conf` for `/api/` and `/ws/` proxying + SPA routing.
  - Updated `infra/docker/docker-compose.yml` to check MinIO via `curl -fsS http://localhost:9000/minio/health/live`, removed the shell-based healthcheck on `livekit` (scratch-based image lacks `sh`/`wget`), and added the `--profile app` services.
- **Runtime Verification Status**: Because `docker` and `docker-compose` are not installed on the current macOS development workstation, `docker compose up` has **not** yet been executed at runtime and must be verified on a Docker-enabled host or CI runner.
