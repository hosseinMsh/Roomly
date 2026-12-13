#!/usr/bin/env bash
set -euo pipefail

# Roomly PostgreSQL logical backup script (complemented by WAL archiving in production).
BACKUP_DIR="${BACKUP_DIR:-./backups}"
TIMESTAMP="$(date -u +%Y%m%dT%H%M%SZ)"
TARGET_FILE="${BACKUP_DIR}/roomly-${TIMESTAMP}.sql.gz"

if [[ -z "${DATABASE_URL:-}" ]]; then
  echo "DATABASE_URL must be set." >&2
  exit 1
fi

mkdir -p "${BACKUP_DIR}"
pg_dump "${DATABASE_URL}" --format=plain --no-owner | gzip -c > "${TARGET_FILE}"
echo "Backup created: ${TARGET_FILE}"
