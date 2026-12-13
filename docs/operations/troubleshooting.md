# Operations Guide: Troubleshooting

## 1. WebRTC Connection Fails or Drops
- **Symptom**: Client stuck on `Connecting` or fails after ICE gathering.
- **Checks**:
  1. Verify LiveKit WebSocket endpoint (`ws_url`) returned by `POST /rooms/:id/join` is reachable from the browser.
  2. Check UDP ports (`7882` / `50000-60000`) and `coturn` (`3478`, `443`) firewall rules.
  3. Inspect browser `chrome://webrtc-internals` for `srflx` / `relay` candidate pairs.

## 2. Room Join Returns `503 NO_CAPACITY_AVAILABLE`
- **Checks**:
  1. Call `GET /api/v1/admin/scheduler/nodes` to verify at least one node is `healthy` and `heartbeat_age_sec <= 15`.
  2. Confirm nodes are not stuck in `draining` or exceeding the 20% safety margin (`cpu_utilization_pct > 80%` or `network_egress_bps > 80%`).

## 3. Chat Messages Missing After Reconnect
- **Checks**:
  1. Inspect client `after_seq` query parameter on `GET /api/v1/rooms/:id/messages`.
  2. Verify NATS JetStream stream `ROOMLY_CHAT` health (`curl localhost:8222/jsz`) and PostgreSQL `chat.messages` write latency.
