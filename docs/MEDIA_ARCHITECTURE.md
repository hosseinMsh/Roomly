# Media Architecture

## 1. Core Principles

1. **Audio First**: Opus audio (with FEC and DTX enabled) receives the highest DSCP/transport priority. Under bandwidth stress, video layers step down or pause before audio quality degrades.
2. **Selective Subscription & Dynacast**: Receivers never download video tracks that are off-screen, minimized, or hidden in paginated grids. LiveKit `Dynacast` automatically pauses unsubscribed simulcast layers on the publisher side.
3. **Adaptive Simulcast & SVC**:
   - Camera tracks publish 3 simulcast spatial/bitrate tiers (e.g., `q` 180p @ 150 kbps, `h` 360p @ 450 kbps, `f` 720p @ 1.5 Mbps) or VP9/AV1 SVC where browser hardware supports it.
   - Screen-share tracks optimize for text sharpness (high spatial resolution, lower framerate 5–15 fps for slides; dynamic 30 fps when motion is detected).
4. **No Media Through HTTP Gateway**: WebRTC ICE/DTLS/SRTP terminates directly on the assigned Media Node (`media-sfu`) or `coturn` relay.

## 2. Three First-Class Media Modes

### Mode A — Interactive Meeting
- **Publisher Model**: All participants (`host`, `co_host`, `presenter`, `participant`) can publish mic, camera, and screen share.
- **Subscriber Strategy**: Client subscribes to active speakers + currently visible gallery page (max 9–16 video tiles at `360p`/`180p`, pinned/active speaker up to `720p`).
- **Topology**: Single LiveKit SFU node per room.

### Mode B — Large Classroom
- **Publisher Model**: `teacher` and `co_host` publish audio/video/screen. `student` joins with `canPublish = false` (`canPublishData = true` for reactions/chat signals if allowed).
- **Hand-Raise Flow**: Student clicks Raise Hand -> Room Service updates hand queue -> Teacher approves -> `media-control` updates LiveKit participant permissions (`canPublishSources = [microphone, camera]`) without forcing WebRTC reconnect.
- **Topology**: Single SFU node up to node capacity profile; cascaded SFU for oversized classrooms.

### Mode C — Webinar
- **Publisher Model**: Strict presenter list (1–5 speakers). Viewers have `canPublish = false`, `canSubscribe = true`.
- **Viewer Scale Tiers**:
  - **Tier 1 (1–400 viewers)**: Single SFU node fan-out with audio + 1–2 presenter video streams (`<= 2.5 Mbps` outbound per viewer -> ~1 Gbps egress at 400 viewers).
  - **Tier 2 (400–1,000+ viewers via WebRTC)**: **Cascaded SFU Topology** — one Origin SFU receives presenter media and relays once per Edge SFU node over dedicated inter-node tracks/relays, distributing egress across multiple Media Nodes.
  - **Tier 3 (Optional HTTP Delivery — HLS / LL-HLS)**: Evaluated for massive passive viewership (>1,000 viewers where 2–5 s latency is acceptable).

## 3. Single SFU vs. Cascaded SFU vs. HLS / LL-HLS Trade-offs

| Architecture | Typical Glass-to-Glass Latency | Interaction / Hand-Raise | Server Scaling Model | Trade-offs |
| :--- | :--- | :--- | :--- | :--- |
| **Single LiveKit SFU** | 80–200 ms | Instant dynamic permission promotion | Bounded by 1 node's CPU and NIC egress (e.g., 1–10 Gbps) | Simplest operationally; cannot exceed single-machine limits for one room |
| **Cascaded SFU (Origin -> Edge SFUs)** | 120–300 ms | Fast sub-second; viewers promoted on Edge or migrated to Origin | Linear viewer fan-out across Edge SFUs | Requires inter-node track relay coordination and multi-node room state sync |
| **LL-HLS (Low-Latency HLS)** | 2,000–5,000 ms | Poor for live back-and-forth; viewer must switch to WebRTC to speak | CDN-cacheable HTTP segments; massive scale | Breaks sub-second interactivity; adds transcode/packaging latency and egress CPU cost |
| **Standard HLS** | 8,000–20,000 ms | Passive broadcast only | Virtually unlimited via CDN | Unsuitable for interactive classrooms |

> [!NOTE]
> **Critical Constraint**: LiveKit's standard open-source multi-node routing places **each room on a single SFU node** using Redis coordination. Adding more LiveKit nodes increases **concurrent room capacity**, NOT the maximum participant count of a **single** room. Reaching 1,000+ participants in one room on standard commodity servers therefore requires either high-NIC vertical capacity for single-node fan-out (which must be benchmarked) or an explicit **Cascaded SFU relay** design (documented in [ADR-0004](adr/0004-livekit-evaluation.md)).

## 4. Reconnection & TURN Fallback
1. Clients use trickle ICE with STUN + TURN (`udp:3478`, `tcp:3478`, `turns:443`).
2. When packet loss spikes or ICE disconnects, `livekit-client` performs ICE restart automatically while preserving room state.
3. Media permissions and track mute state are re-synchronized via `media-control` upon reconnect.
