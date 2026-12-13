# Operations Guide: Incident Response

## 1. Severity Levels

| Severity | Definition | Response Target |
| :--- | :--- | :--- |
| **SEV-1** | Platform-wide auth/join outage or complete media failure | Immediate (< 5 min) |
| **SEV-2** | Single Media Node failure, degraded audio/video > 2% loss, or chat outage | < 15 min |
| **SEV-3** | Recording delays, notification backlog, non-critical UI bug | Next business block |

## 2. Immediate Triage Playbooks

### Media Node Failure / Packet Loss Spike
1. Inspect Grafana `Media Plane Capacity & QoE` dashboard.
2. Drain affected node immediately (`POST /api/v1/admin/scheduler/nodes/<node_id>/drain`) so new rooms route elsewhere.
3. Verify `coturn` and upstream NIC saturation; check `dmesg` for UDP buffer drops (`netstat -su`).

### Refresh Token Reuse / Auth Anomaly
1. Inspect `identity.audit_logs` for `REFRESH_TOKEN_REUSE_DETECTED` spikes.
2. Confirm family revocation triggered cleanly; tighten rate limits if credential stuffing is detected.
3. Rotate signing keys only via dual-key overlap if key compromise is suspected.
