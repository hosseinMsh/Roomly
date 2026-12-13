# Capacity Planning & Media Node Sizing

## 1. Why Fixed Participant Limits Fail

A server handling 100 audio-only webinar viewers consumes a tiny fraction of the CPU and network egress required by 100 interactive participants all publishing 720p video simultaneously ($N \times (N-1)$ fan-out). Therefore, Roomly **never** uses a static `max_participants_per_node` constant.

Instead, every Media Node exposes live telemetry and is scheduled against **scenario-specific benchmark profiles**.

## 2. Telemetry Exposed by Every Media Node

The Go `roomly-media-agent` reports the following metrics every 5 seconds (heartbeat) and on-demand:

| Metric | Unit | Source |
| :--- | :--- | :--- |
| `cpu_utilization_pct` | `%` (0–100) | Host `/proc/stat` / cgroup CPU |
| `memory_used_bytes` / `memory_total_bytes` | Bytes | Host/cgroup memory |
| `network_ingress_bps` | Bits/sec | NIC interface counters |
| `network_egress_bps` | Bits/sec | NIC interface counters |
| `nic_capacity_bps` | Bits/sec | Configured link speed (e.g., 1 Gbps, 10 Gbps) |
| `active_rooms` | Count | LiveKit local room list |
| `active_participants` | Count | LiveKit local participant sum |
| `published_tracks` | Count (audio/video/screen) | LiveKit track stats |
| `subscribed_tracks` | Count | LiveKit SFU fan-out count |
| `packet_loss_pct` | `%` | Aggregated RTCP receiver/sender reports |
| `jitter_ms` | Milliseconds (p95) | Aggregated RTP jitter |
| `media_latency_ms` | Milliseconds (p95 RTT/2) | ICE/RTCP RTT telemetry |
| `health_status` | `healthy` / `degraded` / `draining` / `unhealthy` | Local self-check + operator drain flag |

## 3. Benchmark Profiles (Initial Reference Baselines — Must Be Calibrated Locally)

| Profile | Room Mode | Assumed Avg Publisher Streams | Assumed Avg Egress / Participant | Estimated Headroom Weight |
| :--- | :--- | :--- | :--- | :--- |
| `audio_only` | Audio Meeting | 1–3 active Opus streams (40 kbps) | ~80 kbps | Very low CPU, very low NIC |
| `interactive_meeting` | Mode A | 4–8 active video publishers (simulcast) | ~1.8 Mbps (Dynacast) | High fan-out CPU + NIC |
| `large_classroom` | Mode B | 1 teacher camera + 1 screen share + 1 audio | ~1.4 Mbps | Medium-high NIC, low transcode CPU |
| `webinar` | Mode C | 2 presenter cameras + 1 screen share | ~1.6 Mbps | Dominated by NIC egress & packet/sec |

## 4. Scheduler Capacity Formula

For a candidate node $n$ with safety margin $M$ (default `0.20`, i.e., reserve 20% headroom for bursts and OS overhead):

$$\text{usable\_cpu}_n = (1 - M) \times 100 - \text{cpu\_utilization\_pct}_n$$
$$\text{usable\_egress\_bps}_n = (1 - M) \times \text{nic\_capacity\_bps}_n - \text{network\_egress\_bps}_n$$
$$\text{usable\_mem\_bytes}_n = (1 - M) \times \text{memory\_total\_bytes}_n - \text{memory\_used\_bytes}_n$$

A node is **eligible** for a new room of profile $P$ with expected initial participant count $k$ only if:
1. `health_status == healthy` (never `draining`, `degraded`, or `unhealthy`).
2. `heartbeat_age_sec <= max_heartbeat_age_sec` (default `15s`).
3. `packet_loss_pct <= 2.0%` and `jitter_ms <= 30.0 ms`.
4. `usable_cpu_n >= profile_cpu_cost(P, k)` AND `usable_egress_bps_n >= profile_egress_cost(P, k)` AND `usable_mem_bytes_n >= profile_mem_cost(P, k)`.

The Scheduler scores eligible nodes by **least-loaded normalized score** (balancing CPU, memory, and egress headroom) and records every allocation decision in `scheduler.allocation_decisions`.
