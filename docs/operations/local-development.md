# Operations Guide: Local Development

## 1. Full Docker Compose Stack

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
- Prometheus (`localhost:9090`) & Grafana (`localhost:3001`)

## 2. Running Control Plane & Frontend Natively

```bash
# Control plane
cd backend && cargo run --bin roomly-server

# Frontend
cd frontend && pnpm install && pnpm dev
```

## 3. Running Without Docker (Restricted Host Fallback)

When Docker, PostgreSQL, or LiveKit are unavailable on a workstation:
- Rust unit tests (`cargo test --workspace`) run natively using in-memory / mock trait adapters and SQLite/test doubles where configured, while PostgreSQL integration tests are gated behind `DATABASE_URL` and documented clearly.
- Frontend unit and component tests (`pnpm test`, `pnpm typecheck`, `pnpm lint`) run natively with Node.js.
- Local `redis-server` can be started natively on `127.0.0.1:6379` when installed.
