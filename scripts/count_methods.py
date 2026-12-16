#!/usr/bin/env python3
"""Count implemented/planned methods in a JSON catalog returned by list_methods()."""
from __future__ import annotations

import json
import sys
from pathlib import Path


def count_methods(catalog: object) -> tuple[int, int]:
    if not isinstance(catalog, dict) or not isinstance(catalog.get("methods"), list):
        raise ValueError("catalog must be an object with a methods array")
    implemented = planned = 0
    for index, method in enumerate(catalog["methods"]):
        if not isinstance(method, dict):
            raise ValueError(f"methods[{index}] must be an object")
        status = method.get("status")
        if status == "implemented":
            implemented += 1
        elif status == "planned":
            planned += 1
        else:
            raise ValueError(f"methods[{index}].status must be 'implemented' or 'planned'")
    return implemented, planned


def main(argv: list[str]) -> int:
    if len(argv) != 2:
        print(f"usage: {Path(argv[0]).name} CATALOG_JSON", file=sys.stderr)
        return 2
    path = Path(argv[1])
    try:
        catalog = json.loads(path.read_text(encoding="utf-8"))
        implemented, planned = count_methods(catalog)
    except (OSError, json.JSONDecodeError, ValueError) as exc:
        print(f"method catalog unavailable: {exc}", file=sys.stderr)
        return 2
    print(f"Metode: {implemented} implemented; {planned} planned (catalog: {path.name}).")
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
