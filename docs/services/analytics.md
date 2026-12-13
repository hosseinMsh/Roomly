# Service Specification: Analytics (`analytics`)

- **Plane**: Control Plane (Rust)
- **Owns Schema**: `analytics` (`room_metrics_snapshots`, `attendance_records`)
- **Responsibilities**:
  - Subscribe asynchronously to `roomly.rooms.>`, `roomly.media.>`, and scheduler telemetry events.
  - Record participant join/leave timestamps for classroom attendance reports and aggregate QoE trends (packet loss, jitter, active duration).
- **Boundaries & Dependencies**:
  - Read-only event sink; never blocks real-time room operations.
- **Security & Testing**:
  - Tenant-scoped query filters (`org_id`); idempotent event ingestion by `event_id`.
- **Extension Points**: Classroom engagement reports, CSV/PDF attendance export, anomaly alerting.
