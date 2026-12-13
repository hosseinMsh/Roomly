# Service Specification: Media SFU (`media-sfu`)

- **Plane**: Media Plane (Go)
- **Components**: LiveKit Server (Go / Pion WebRTC) + `roomly-media-agent` (Go)
- **Responsibilities**:
  - LiveKit SFU routes WebRTC audio, video, screen share, and data packets with Opus DTX, simulcast/SVC, and Dynacast.
  - `roomly-media-agent` gathers real-time host CPU, RAM, NIC ingress/egress bps, LiveKit active rooms, participants, tracks, packet loss, jitter, and RTT, streaming heartbeats to the Rust `scheduler` service and exposing Prometheus `/metrics` + `/healthz` + `/drain`.
- **Boundaries & Dependencies**:
  - Zero direct PostgreSQL access; communicates exclusively with `scheduler` (gRPC/HTTP), Redis (LiveKit coordination), and WebRTC clients.
- **Security & Testing**:
  - Validates room-scoped LiveKit JWTs before ICE/DTLS setup; runs `go vet` and `go test -race`.
- **Extension Points**: Go-based Cascaded SFU relay bridge (Origin -> Edge) for 1,000+ viewer webinars.
