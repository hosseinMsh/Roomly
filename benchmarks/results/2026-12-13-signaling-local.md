# Benchmark Result — Local Control-Plane Signaling (2026-12-13)

## Scope & Caveats
- **Component Tested**: `roomly-server` (unoptimized `debug` build, in-memory repository adapters, `MockLiveKitClient`) via `benchmarks/signaling_load.py`.
- **Host**: macOS (`aarch64-apple-darwin`).
- **What This Does NOT Test**: PostgreSQL disk I/O, NATS JetStream network fan-out, and real WebRTC RTP/SRTP audio/video traffic (for Media Plane capacity, run `benchmarks/media_load.sh` against LiveKit Server).

## Measured Results (`--rooms 5 --users-per-room 10`)

| Metric | Measured Value |
| :--- | :--- |
| Concurrent Rooms | 5 |
| Users / Room | 10 (50 total concurrent users) |
| Total Elapsed Time (including Argon2id registrations) | 2.629 s |
| Errors | 0 |
| Room Join p50 Latency | 2.61 ms |
| Room Join p95 Latency | 4.37 ms |
| Persistent Chat POST p50 Latency | 2.38 ms |
| Persistent Chat POST p95 Latency | 4.52 ms |

## Issues Uncovered & Fixed During Benchmark
1. First 12 hex characters of UUIDv7 collided under concurrent sub-millisecond registration for default org slug generation -> fixed to use full UUIDv7 `simple()` string.
2. Global `"auth:register"` rate-limit bucket rejected concurrent registrations from distinct test clients -> fixed to key by client IP with environment-aware burst limits.
