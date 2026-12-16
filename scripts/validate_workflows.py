#!/usr/bin/env python3
"""Parse GitHub workflow YAML and check the expected minimal structure (requires PyYAML)."""
from pathlib import Path
import sys

try:
    import yaml
except ImportError:
    print("PyYAML is required; install the pinned CI version with: python3 -m pip install PyYAML==6.0.5", file=sys.stderr)
    raise SystemExit(2)

ROOT = Path(__file__).resolve().parents[1]
files = sorted((ROOT / ".github/workflows").glob("*.yml")) + sorted((ROOT / ".github/workflows").glob("*.yaml"))
if not files:
    raise SystemExit("No GitHub workflow YAML files found")
for path in files:
    try:
        data = yaml.load(path.read_text(encoding="utf-8"), Loader=yaml.BaseLoader)
    except yaml.YAMLError as exc:
        raise SystemExit(f"Invalid YAML in {path.relative_to(ROOT)}: {exc}")
    if not isinstance(data, dict) or not data.get("name") or not data.get("on") or not data.get("jobs"):
        raise SystemExit(f"Workflow lacks name/on/jobs mapping: {path.relative_to(ROOT)}")
    for job_id, job in data["jobs"].items():
        if not isinstance(job, dict) or "runs-on" not in job:
            raise SystemExit(f"Workflow job {job_id!r} lacks runs-on: {path.relative_to(ROOT)}")
print(f"PASS: {len(files)} workflow YAML file(s) parse and contain name/on/jobs.")
