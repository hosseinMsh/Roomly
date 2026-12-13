# Service Specification: Recording (`recording`)

- **Plane**: Media Plane (Go / LiveKit Egress) + Control orchestration (`storage` / `media-control`)
- **Responsibilities**:
  - Execute room composite or track-level recordings via LiveKit Egress workers (`ffmpeg` / headless Chromium / GStreamer pipeline inside LiveKit Egress).
  - Stream completed MP4/WebM media and metadata directly to S3 `roomly-recordings` bucket.
- **Boundaries & Dependencies**:
  - Triggered by `media-control` upon authorized host/teacher command; failure in Egress must never crash or interrupt the live LiveKit room.
- **Security & Testing**:
  - Uses scoped S3 credentials restricted to `roomly-recordings`; emits `recording.ready.v1` or `recording.failed.v1`.
- **Extension Points**: Optional RTMP/LL-HLS live streaming output for ultra-large passive webinar audiences.
