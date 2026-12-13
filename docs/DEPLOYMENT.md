# Deployment Architecture

## 1. Local Development Topology (Docker Compose)

Local development brings up the full infrastructure stack via `infra/docker/docker-compose.yml`:
- `postgres`: PostgreSQL 16 (`5432`)
- `redis`: Redis 7 (`6379`)
- `nats`: NATS 2.10 with JetStream (`4222`, HTTP monitor `8222`)
- `minio`: MinIO S3-compatible storage (`9000`, console `9001`) + bucket init job
- `livekit`: LiveKit Server (`7880` WS, `7881` TCP, `7882/udp` ICE mux)
- `coturn`: TURN/STUN server (`3478`)
- `prometheus` (`9091`), `grafana` (`3001`), `loki` (`3100`): Observability profile (`--profile observability`)
- `roomly-server` (`8080`/`9090`), `media-agent` (`9100`), `frontend` (`5173`): Full-containerized application profile (`--profile app`)

Control-plane Rust binaries and frontend Vite dev server can run natively on the host for rapid edit-compile-test cycles or inside Docker via `--profile app`.

## 2. Production Topology (Kubernetes)

- **Control Plane Namespace (`roomly-control`)**: HorizontalPodAutoscaler-backed Deployments for `gateway`, `identity`, `room`, `scheduler`, `chat`, `media-control`, `storage`, `worker` with `PodDisruptionBudget` (`minAvailable: 2`).
- **Media Plane Node Pool (`roomly-media`)**: Dedicated compute/network-optimized nodes (`hostNetwork: true` or LoadBalancer UDP/TCP port mapping) running LiveKit SFU + `roomly-media-agent` sidecar. Nodes scale horizontally; draining marks the node unavailable in Scheduler before Kubernetes cordon/termination.
- **Stateful Data Tier**: Managed HA PostgreSQL (or CloudNativePG), 3-node NATS JetStream StatefulSet, Redis Sentinel/Cluster, and multi-AZ S3 object storage.
- **Ingress & TLS**: Envoy/NGINX Ingress terminating TLS 1.3 for HTTPS/WSS; dedicated L4/DNS or Anycast routing for LiveKit WebRTC & `coturn` TURNS (`443`).
