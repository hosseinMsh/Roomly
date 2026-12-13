# Operations Guide: Production Deployment

## 1. Pre-Deployment Checklist
1. Verify database backup snapshot succeeded within the last 1 hour.
2. Confirm Kubernetes secrets (`roomly-secrets`, LiveKit API keys, S3 credentials, JWT signing keys) are mounted via ExternalSecrets / KMS, never in Git.
3. Run database migrations via `roomly-migrate` Job before rolling pods.

## 2. Rollout Procedure
1. Apply `infra/k8s/base/` or overlay manifests (`kubectl apply -k infra/k8s/overlays/prod`).
2. Wait for `roomly-control` Deployments (`gateway`, `room`, `scheduler`, `chat`, `media-control`, `storage`) to pass `/readyz`.
3. Verify Prometheus scrape targets are `UP` and error rate `< 0.1%`.
4. Upgrade Media Nodes one by one using [Scaling Media Nodes](scaling-media-nodes.md) drain procedure.

## 3. Rollback
- Control-plane pods: `kubectl rollout undo deployment/<name> -n roomly-control`.
- Database migrations follow expand-and-contract so previous release binaries stay compatible with expanded columns/tables.
