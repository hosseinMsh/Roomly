# Operations Guide: Scaling & Draining Media Nodes

## 1. Adding a New Media Node
1. Provision a compute/network-optimized node with public UDP/TCP reachability (`7880-7882`, `50000-60000/udp`) and apply Linux UDP buffer sysctls.
2. Deploy `livekit-server` + `roomly-media-agent` configured with the node's `region`, `nic_capacity_bps`, and `SCHEDULER_GRPC_ADDR`.
3. `roomly-media-agent` registers automatically with `scheduler` and begins 5s capacity heartbeats.
4. Confirm node appears as `healthy` in `GET /api/v1/admin/scheduler/nodes`.

## 2. Draining a Node Safely (Zero Disrupted Classes)
1. Call `POST /api/v1/admin/scheduler/nodes/<node_id>/drain`.
2. Scheduler sets status to `draining`; zero new live rooms are placed on the node.
3. Poll `active_rooms` until `0` (ongoing classes finish naturally).
4. Stop `roomly-media-agent` and `livekit-server`, perform OS/binary maintenance, and re-register as `healthy`.

## 3. Calibrating Capacity Profiles
Never change `capacity_profiles` constants based on guesswork. Run `benchmarks/` (`BM-01`..`BM-05`) on the target hardware instance type and update profile CPU/egress weights based on measured p95 latency and packet loss.
