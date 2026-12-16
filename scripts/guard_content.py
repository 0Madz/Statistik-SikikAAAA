#!/usr/bin/env python3
"""Scan changed repository files for oversized artifacts and high-confidence secrets."""
from __future__ import annotations

import argparse
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
MAX_BYTES = 10 * 1024 * 1024
PATTERNS = (
    ("private-key PEM", re.compile(rb"-----BEGIN (?:RSA |EC |OPENSSH |DSA )?PRIVATE KEY-----")),
    ("GitHub token", re.compile(rb"\b(?:gh[pousr]_[A-Za-z0-9_]{30,}|github_pat_[A-Za-z0-9_]{50,})\b")),
    ("AWS access key", re.compile(rb"\bAKIA[0-9A-Z]{16}\b")),
)


def scan_bytes(data: bytes) -> list[str]:
    return [label for label, pattern in PATTERNS if pattern.search(data)]


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--base", required=True)
    parser.add_argument("--head", required=True)
    args = parser.parse_args()
    try:
        raw = subprocess.run(
            ["git", "diff", "--name-only", "-z", f"{args.base}...{args.head}"],
            cwd=ROOT, check=True, capture_output=True,
        ).stdout
    except subprocess.CalledProcessError as exc:
        print(f"content guard could not read diff: {exc}", file=sys.stderr)
        return 2
    violations = 0
    for item in (p for p in raw.split(b"\0") if p):
        rel = Path(item.decode("utf-8", "surrogateescape"))
        path = ROOT / rel
        if not path.exists() or not path.is_file():
            continue
        size = path.stat().st_size
        if size > MAX_BYTES:
            print(f"FAIL: {rel} is {size} bytes (limit {MAX_BYTES}); store large datasets/artifacts externally.")
            violations += 1
            continue
        try:
            data = path.read_bytes()
        except OSError as exc:
            print(f"FAIL: cannot inspect {rel}: {exc}")
            violations += 1
            continue
        for label in scan_bytes(data):
            print(f"FAIL: {rel} matches high-confidence secret pattern ({label}); value not printed.")
            violations += 1
    if violations:
        return 1
    print("Content guard passed: changed files contain no detected high-confidence secret or oversized file.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
