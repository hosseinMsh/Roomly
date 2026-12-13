#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

echo "=== 1. Infra static validation ==="
python3 "${ROOT}/scripts/validate-infra.py"

echo "=== 2. Rust Control Plane checks ==="
(cd "${ROOT}/backend" && cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace)

echo "=== 3. Go Media Agent checks ==="
if command -v go >/dev/null 2>&1; then
  (cd "${ROOT}/media" && test -z "$(gofmt -l .)" && go vet ./... && go test -race ./...)
else
  echo "SKIP: go binary not installed on host"
fi

echo "=== 4. Frontend checks ==="
(cd "${ROOT}/frontend" && pnpm typecheck && pnpm lint && pnpm test && pnpm build)

echo "=== All available validation checks passed ==="
