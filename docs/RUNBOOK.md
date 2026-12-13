# Operational Runbook Index

This runbook links platform operators to step-by-step procedures under `docs/operations/`.

| Scenario | Guide |
| :--- | :--- |
| Running the stack locally | [Local Development](operations/local-development.md) |
| Deploying and upgrading production | [Production Deployment](operations/production-deployment.md) |
| Adding, benchmarking, and draining Media Nodes | [Scaling Media Nodes](operations/scaling-media-nodes.md) |
| Handling outages, degraded media, or security events | [Incident Response](operations/incident-response.md) |
| PostgreSQL, MinIO/S3, and configuration recovery | [Backup and Recovery](operations/backup-and-recovery.md) |
| Common WebRTC, ICE/TURN, DB, and NATS diagnostics | [Troubleshooting](operations/troubleshooting.md) |

## Quick Triage Commands
- **Check gateway health**: `curl -fsS http://localhost:8080/readyz`
- **Check NATS JetStream**: `curl -fsS http://localhost:8222/jsz`
- **Check Scheduler node view**: `GET /api/v1/admin/scheduler/nodes`
- **Drain overloaded Media Node**: `POST /api/v1/admin/scheduler/nodes/<node_id>/drain`
