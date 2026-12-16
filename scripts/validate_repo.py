#!/usr/bin/env python3
"""Dependency-free structural checks for the platform foundation."""
from __future__ import annotations

import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def main() -> int:
    prompt = ROOT / "docs/prompts/03-AGEN-3-PLATFORM-ci-qa-rilis.md"
    charter = ROOT / "docs/CHARTER.md"
    source = prompt.read_text(encoding="utf-8")
    expected = source[source.index("# BAGIAN A"):source.index("# BAGIAN B")].rstrip() + "\n"
    if charter.read_text(encoding="utf-8") != expected:
        print("FAIL: docs/CHARTER.md differs from Bagian A in the saved master prompt")
        return 1
    schema_files = sorted((ROOT / "contracts/v1").glob("*.schema.json"))
    if len(schema_files) != 10:
        print(f"FAIL: expected 10 contract schemas, found {len(schema_files)}")
        return 1
    parsed_schemas = {}
    for path in schema_files:
        try:
            schema = json.loads(path.read_text(encoding="utf-8"))
        except (OSError, json.JSONDecodeError) as exc:
            print(f"FAIL: {path.relative_to(ROOT)}: {exc}")
            return 1
        if schema.get("$schema") != "https://json-schema.org/draft/2020-12/schema":
            print(f"FAIL: {path.relative_to(ROOT)} has missing/wrong JSON Schema draft")
            return 1
        expected_id = f"https://statforge.id/contracts/v1/{path.name}"
        if schema.get("$id") != expected_id:
            print(f"FAIL: {path.relative_to(ROOT)} has an unexpected $id")
            return 1
        parsed_schemas[path.stem.removesuffix(".schema")] = schema
    try:
        from jsonschema import Draft202012Validator
        from referencing import Registry, Resource
    except ImportError:
        Draft202012Validator = None
        Registry = Resource = None
    jsonschema_checks = False
    if Draft202012Validator is not None:
        for name, schema in parsed_schemas.items():
            try:
                Draft202012Validator.check_schema(schema)
            except Exception as exc:
                print(f"FAIL: invalid JSON Schema {name}: {exc}")
                return 1
        registry = Registry().with_resources(
            (schema["$id"], Resource.from_contents(schema)) for schema in parsed_schemas.values()
        )
        samples = {
            "dataset-info": {"dataset_id":"d1","name":"sample","n_rows":0,"n_cols":0,"revision":0,"can_undo":False,"can_redo":False,"filter_active":False,"weight_col":None,"split_cols":[],"columns":[]},
            "rows-window": {"dataset_id":"d1","revision":0,"offset":0,"row_count":0,"columns":[]},
            "request": {"contract":"1.0","method_id":"general.ttest.one_sample","dataset_id":"d1","profile":"neutral","roles":{},"options":{},"seed":0},
            "catalog": {"contract":"1.0","methods":[{"id":"general.ttest.one_sample","tier":"general","family":"ttest","title_id":"uji","title_en":"test","description_id":"desc","description_en":"desc","status":"planned","profiles_supported":["neutral"],"slots":[],"options":[],"references":[],"supports_canvas":False}]},
            "result": {"contract":"1.0","method_id":"general.ttest.one_sample","profile":"neutral","seed":0,"engine_version":"test","options_effective":{},"warnings":[],"blocks":[],"references":[]},
            "error": {"code":"E_INTERNAL","message_id":"err","message_en":"error","suggested_actions":[],"details":{},"technical":""},
            "validate-result": {"ok":True,"issues":[]},
            "job-poll": {"state":"running","progress":0,"stage":"starting"},
            "dataset-operation": {"contract":"1.0","op":"set_measure","expected_revision":0,"args":{"column":"x","measure":"scale"}},
            "dataset-operation-result": {"contract":"1.0","op":"set_measure","changed":True,"revision_before":0,"revision_after":1,"affected_rows":None,"affected_columns":["x"],"dataset_info":{"dataset_id":"d1","name":"sample","n_rows":0,"n_cols":0,"revision":1,"can_undo":True,"can_redo":False,"filter_active":False,"weight_col":None,"split_cols":[],"columns":[]},"warnings":[]},
        }
        for name, sample in samples.items():
            Draft202012Validator(parsed_schemas[name], registry=registry).validate(sample)
        result_sample = samples["result"]
        error_sample = samples["error"]
        Draft202012Validator(parsed_schemas["job-poll"], registry=registry).validate({"state":"succeeded","progress":100,"stage":"complete","result":result_sample})
        Draft202012Validator(parsed_schemas["job-poll"], registry=registry).validate({"state":"failed","progress":50,"stage":"failed","error":error_sample})
        operation_examples = json.loads((ROOT / "contracts/v1/examples/dataset-operations.json").read_text(encoding="utf-8"))
        for example in operation_examples["examples"]:
            Draft202012Validator(parsed_schemas["dataset-operation"], registry=registry).validate(example["request"])
        jsonschema_checks = True
    try:
        ownership = json.loads((ROOT / ".github/ownership.yml").read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as exc:
        print(f"FAIL: ownership policy is not valid JSON/YAML: {exc}")
        return 1
    if set(ownership) != {"agent-core/", "agent-app/", "agent-platform/"}:
        print("FAIL: ownership policy has unexpected agent branch prefixes")
        return 1
    schema_status = "Draft 2020-12 metaschema, contract examples, and operation examples pass" if jsonschema_checks else "JSON parsed (install jsonschema for metaschema/payload checks)"
    print(f"PASS: Charter byte-equivalent; {len(schema_files)} schemas: {schema_status}; ownership policy parses.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
