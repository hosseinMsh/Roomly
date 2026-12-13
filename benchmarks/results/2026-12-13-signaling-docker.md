# Benchmark Result — Docker Compose Full Stack Control-Plane Signaling (2026-12-13)

## Scope & Setup
- **Stack**: `docker compose -f infra/docker/docker-compose.yml --profile app up --build -d`
  - `roomly-server` (`--release` build inside Docker)
  - `postgres:16-alpine` (real SQLx migrations & schema-isolated repositories)
  - `nats:2.10-alpine` (JetStream connected)
  - `redis:7-alpine`
  - `livekit/livekit-server:v1.8` (`CreateRoom` Twirp calls & verified `room_started` webhooks)
  - `roomly-media-agent` (`media-docker-1`, live 5s heartbeats)
  - `roomly-frontend` (Nginx reverse proxy on `http://localhost:5173`)
- **What This Does NOT Test**: Real WebRTC RTP/SRTP audio/video traffic (`benchmarks/media_load.sh` with `livekit-cli` is required for media-plane capacity).

## Measured Results (`python3 benchmarks/signaling_load.py --url http://localhost:5173 --skip-node-register --rooms 3 --users-per-room 5`)

| Metric | Measured Value |
| :--- | :--- |
| Concurrent Rooms | 3 |
| Users / Room | 5 (15 total concurrent users) |
| Total Elapsed Time | 0.124 s |
| Errors | 0 |
| Room Join p50 Latency | 12.37 ms |
| Room Join p95 Latency | 14.84 ms |
| Persistent Chat POST p50 Latency | 7.34 ms |
| Persistent Chat POST p95 Latency | 10.12 ms |
