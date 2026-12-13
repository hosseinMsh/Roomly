# Network Architecture

## 1. Traffic Separation

| Traffic Class | Protocol / Port | Path |
| :--- | :--- | :--- |
| Public REST API & Auth | HTTPS (`443`) | Client -> Edge LB -> Rust API Gateway (`8080`) |
| Chat & Room Signaling | WSS (`443`) | Client -> Edge LB -> Rust Chat / Gateway (`8080`) |
| LiveKit WebSocket Signaling | WSS (`443` / `7880`) | Client -> Media LB / Node -> LiveKit Server |
| WebRTC Media (ICE/DTLS/SRTP) | UDP (`50000–60000` or `7882` ICE/UDP mux) + TCP (`7881`) | Client <-> Media Node directly (or via TURN) |
| TURN Fallback | STUN/TURN UDP `3478`, TCP `3478`, TURNS TLS `443`/`5349` | Client <-> `coturn` <-> Media Node |
| Internal Service RPC | gRPC / HTTP2 (private VPC) | Control Plane <-> Control Plane & Media Nodes |
| Event Bus | NATS (`4222` TLS in prod) | Control Plane <-> NATS JetStream |

## 2. Firewall & NAT Traversal

- **Preferred Path**: Direct UDP ICE host/srflx candidate to Media Node (`ICE/UDP` port mux `7882` or ephemeral UDP range `50000-50100` in Docker dev, `50000-60000` in prod).
- **Fallback 1**: ICE over TCP (`7881`) when UDP is blocked by enterprise firewalls.
- **Fallback 2**: TURN over TLS (`turns:443`) via `coturn` using short-lived HMAC-SHA1 time-limited credentials (`use-auth-secret`) issued per room join.

## 3. QoS & Kernel Tuning (Production Media Nodes)

On Linux Media Nodes, production deployments apply sysctl tuning to prevent UDP socket buffer drops during packet bursts:
- `net.core.rmem_max = 26214400`
- `net.core.wmem_max = 26214400`
- `net.core.netdev_max_backlog = 16384`
- DSCP EF (`46`) / AF41 (`34`) marking for audio vs. video RTP packets where network infrastructure honors QoS.
