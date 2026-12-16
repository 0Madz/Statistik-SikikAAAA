#!/usr/bin/env python3
"""Enforce the repository's agent path ownership policy."""
from __future__ import annotations

import argparse
import fnmatch
import json
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
POLICY = ROOT / ".github" / "ownership.yml"


def load_policy() -> dict[str, list[str]]:
    # ownership.yml is deliberately JSON, which is a strict subset of YAML.
    value = json.loads(POLICY.read_text(encoding="utf-8"))
    if not isinstance(value, dict) or any(not isinstance(v, list) for v in value.values()):
        raise ValueError("ownership policy must map branch prefixes to lists of path globs")
    return value


def allowed(branch: str, path: str, policy: dict[str, list[str]]) -> bool:
    prefix = next((p for p in policy if branch.startswith(p)), None)
    if prefix is None:
        return True  # human or session branch: policy is intentionally unrestricted
    clean = path.removeprefix("./")
    if prefix == "agent-app/" and clean.startswith("android-app/engine-bridge/"):
        return False
    return any(fnmatch.fnmatchcase(clean, pattern) for pattern in policy[prefix])


def changed_files(base: str, head: str) -> list[str]:
    result = subprocess.run(
        ["git", "diff", "--name-only", "-z", f"{base}...{head}"],
        cwd=ROOT, check=True, capture_output=True,
    )
    return [p.decode("utf-8", "surrogateescape") for p in result.stdout.split(b"\0") if p]


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--branch", default=None, help="branch name; defaults to current branch")
    parser.add_argument("--base", help="git base revision (exclusive); requires --head")
    parser.add_argument("--head", help="git head revision; requires --base")
    parser.add_argument("--files", nargs="*", help="explicit paths for local checks/tests")
    args = parser.parse_args()
    if bool(args.base) != bool(args.head):
        parser.error("--base and --head must be supplied together")
    branch = args.branch or subprocess.check_output(
        ["git", "branch", "--show-current"], cwd=ROOT, text=True
    ).strip()
    try:
        policy = load_policy()
        files = args.files if args.files is not None else (
            changed_files(args.base, args.head) if args.base else []
        )
    except (OSError, ValueError, subprocess.CalledProcessError) as exc:
        print(f"ownership guard error: {exc}", file=sys.stderr)
        return 2
    violations = [path for path in files if not allowed(branch, path, policy)]
    if violations:
        print(f"Ownership violation on branch {branch!r}:")
        for path in violations:
            print(f"  - {path}")
        print("Move the change into an owned path or coordinate through a GitHub Issue labeled for the owning agent.")
        return 1
    print(f"Ownership guard passed: branch={branch!r}, checked={len(files)} path(s).")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
