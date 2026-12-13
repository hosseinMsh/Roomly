# Service Specification: Scheduler (`scheduler`)

- **Plane**: Control Plane (Rust)
- **Owns Schema**: `scheduler` (`media_nodes`, `capacity_profiles`, `node_heartbeats`, `allocation_decisions`)
- **Responsibilities**:
  - Maintain registry of Media Nodes and scenario-based benchmark profiles (`audio_only`, `interactive_meeting`, `large_classroom`, `webinar`).
  - Ingest live telemetry from Go `roomly-media-agent` instances (CPU, RAM, ingress/egress bps, active rooms/participants/tracks, packet loss, jitter, RTT, health status).
  - Compute headroom with configurable safety margins (default 20%) and allocate new live rooms to optimal healthy, non-draining nodes.
  - Support operator node draining (`healthy` -> `draining`) and automatic stale-heartbeat eviction (`unhealthy`).
  - Persist every allocation decision for audit and capacity analysis.
- **Boundaries & Dependencies**:
  - Never migrates active live rooms automatically across nodes unless explicit migration support is enabled and verified.
- **Security & Testing**:
  - Node registration/heartbeat authenticated via shared internal service credential / mTLS.
  - Required tests: overloaded node rejection, draining node exclusion, stale heartbeat exclusion, mode-profile cost calculation, tie-breaking least-loaded selection.
- **Extension Points**: Multi-region latency-aware placement, Stage 3 cascaded SFU edge-node allocation.
