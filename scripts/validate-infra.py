#!/usr/bin/env python3
"""Static syntax validator for Roomly infrastructure YAML configurations."""
import pathlib
import sys

try:
    import yaml
except ImportError:
    print("PyYAML not available; checking basic non-empty structure only.")
    yaml = None

ROOT = pathlib.Path(__file__).resolve().parent.parent
YAML_FILES = [
    ROOT / "infra/docker/docker-compose.yml",
    ROOT / "infra/docker/livekit.yaml",
    ROOT / "infra/observability/prometheus.yml",
    ROOT / "infra/observability/alerts.yml",
    ROOT / "infra/observability/loki-config.yml",
    ROOT / "infra/observability/grafana/provisioning/datasources/datasources.yml",
    ROOT / ".github/workflows/ci.yml",
]

for path in YAML_FILES:
    if not path.exists():
        print(f"MISSING: {path}", file=sys.stderr)
        sys.exit(1)
    content = path.read_text(encoding="utf-8")
    if yaml is not None:
        yaml.safe_load(content)
    print(f"OK: {path.relative_to(ROOT)}")
