# Scalability Strategy

## 1. Engineering Targets vs. Verified Capacity

Long-term target envelope:
- **500 concurrent rooms**
- **Up to 1,000 participants per room**
- **Up to 500,000 concurrent participants platform-wide**

These targets will be approached through **progressive, benchmark-gated stages**:

| Stage | Target | Architecture Focus | Verification Gate |
| :--- | :--- | :--- | :--- |
| Stage 1 | 10–100 participants / node | Single LiveKit SFU + Rust Control Plane | Real WebRTC load test (`livekit-cli` / Pion bots) |
| Stage 2 | 500 participants / room & 50 concurrent rooms | Dynacast tuning, 10GbE NIC saturation profiling, Scheduler node packing | Multi-node cluster benchmark with real RTP traffic |
| Stage 3 | 1,000 participants / room | Cascaded SFU (Origin -> Edge fan-out) or verified high-egress edge profile | End-to-end latency < 300 ms, packet loss < 1% |
| Stage 4 | 500 rooms / 50,000–500,000 participants | Regional clusters, NATS JetStream partitioning, PostgreSQL read replicas, automated Media Node autoscaling | Multi-region chaos + scale test |

## 2. Scaling Each Layer Independently

### Control Plane (Rust)
- **API Gateway & Domain Services**: Stateless horizontal replicas behind L7 load balancer. Scaling bottleneck is typically PostgreSQL connection count (`sqlx` pools + PgBouncer in prod) and Argon2id CPU bursts during login storms.
- **Chat Service**: Partitioned horizontally by `room_id` hash or stateless WebSocket pods subscribed to per-room NATS JetStream subjects (`roomly.chat.room.<room_id>`).

### Data & Messaging Layer
- **PostgreSQL**: Separate logical databases/schemas; connection pooling via PgBouncer; read replicas for analytics/history queries; partitioning on `chat.messages` and `analytics.events` by time/room hash as volume grows.
- **NATS JetStream**: 3-node or 5-node clustered JetStream with subject-based partitioning across rooms.
- **Redis**: Used only for ephemeral state (rate limit buckets, node heartbeats cache, presence); never a single source of truth.

### Media Plane (Go / LiveKit)
- **Horizontal Multi-Room Scaling**: Adding commodity Media Nodes immediately adds capacity for more concurrent rooms via the Capacity-Aware Scheduler.
- **Single-Room Scale-Out**: For rooms exceeding single-node egress or CPU envelopes (e.g., 1,000-viewer webinars), a dedicated **Cascaded SFU** relay forwards presenter tracks from the Origin SFU to multiple Edge SFUs.
- **Reconnection Storm Protection**: Jittered exponential backoff (`base * 2^attempt + random_jitter`) on WebSocket and WebRTC reconnects + pre-warmed TURN clusters.
