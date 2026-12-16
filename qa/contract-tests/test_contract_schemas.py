"""Schema-level contract checks; these do not claim to exercise an engine implementation."""
import json
import unittest
from pathlib import Path

from jsonschema import Draft202012Validator
from referencing import Registry, Resource

ROOT = Path(__file__).resolve().parents[2]
SCHEMA_DIR = ROOT / "contracts/v1"
SCHEMAS = {p.name: json.loads(p.read_text(encoding="utf-8")) for p in SCHEMA_DIR.glob("*.schema.json")}
REGISTRY = Registry().with_resources((schema["$id"], Resource.from_contents(schema)) for schema in SCHEMAS.values())


class ContractSchemaTests(unittest.TestCase):
    def validate(self, name, instance):
        Draft202012Validator(SCHEMAS[name], registry=REGISTRY).validate(instance)

    def test_all_schemas_are_valid_draft_2020_12(self):
        self.assertEqual(len(SCHEMAS), 12)
        for schema in SCHEMAS.values():
            Draft202012Validator.check_schema(schema)

    def test_dataset_and_rows_windows(self):
        self.validate("dataset-info.schema.json", {
            "dataset_id": "d1", "name": "sample", "n_rows": 2, "n_cols": 1,
            "revision": 0, "can_undo": False, "can_redo": False,
            "filter_active": False, "weight_col": None, "split_cols": [],
            "columns": [{"index": 0, "name": "x", "dtype": "f64", "measure": "scale",
                         "value_labels": {}, "user_missing": [], "n_missing": 0}],
        })
        self.validate("rows-window.schema.json", {
            "dataset_id": "d1", "revision": 0, "offset": 0, "row_count": 2,
            "columns": [{"index": 0, "name": "x", "values": [1.0, None], "user_missing_flags": [False, False]}],
        })

    def test_request_and_sem_model(self):
        self.validate("request.schema.json", {
            "contract": "1.0", "method_id": "sem.pls.pls_sem", "dataset_id": "d1",
            "profile": "smartpls", "roles": {}, "options": {}, "seed": 1,
            "model": {
                "constructs": [{"id": "C1", "name": "Konstruk", "mode": "reflective",
                                "indicators": ["x1", "x2"],
                                "higher_order": {"lower": [], "approach": "two_stage"}}],
                "paths": [{"from": "C1", "to": "C1"}], "moderations": [],
                "layout": {"C1": {"x": 10, "y": 20}},
            },
        })

    def test_catalog_result_blocks_and_job_poll_references(self):
        self.validate("catalog.schema.json", {
            "contract": "1.0", "methods": [{"id": "general.reg.ols", "tier": "general",
                "family": "reg", "title_id": "Regresi", "title_en": "Regression",
                "description_id": "desc", "description_en": "desc", "status": "implemented",
                "profiles_supported": ["neutral"], "slots": [], "options": [], "references": [],
                "supports_canvas": False}],
        })
        result = {
            "contract": "1.0", "method_id": "general.reg.ols", "profile": "neutral", "seed": 5,
            "engine_version": "schema-test", "options_effective": {}, "warnings": [], "references": [],
            "blocks": [
                {"type": "table", "id": "coef", "title": "Koefisien", "columns": [
                    {"key": "b", "label": "B", "align": "right", "format": "num", "decimals": 3}],
                    "rows": [[0.8]], "notes": []},
                {"type": "chart", "id": "resid", "chart_kind": "qq", "title": "QQ",
                    "x_axis": {"label": "Teoretis"}, "y_axis": {"label": "Residual"},
                    "series": [{"name": "Residual", "kind": "points", "x": [1, 2], "y": [-1.0, 1.0]}],
                    "annotations": []},
                {"type": "text", "id": "note", "markdown": "Catatan."},
                {"type": "model_result", "id": "sem", "node_stats": {"C1": {"r2": 0.5}},
                    "edge_stats": {"C1->C2": {"beta": 0.3}}, "flags": {}},
            ],
        }
        self.validate("result.schema.json", result)
        self.validate("job-poll.schema.json", {"state": "succeeded", "progress": 100,
            "stage": "complete", "result": result})

    def test_history_profile_and_revision_conflict_examples(self):
        fixtures = json.loads((SCHEMA_DIR / "examples/dataset-history-and-profiles.json").read_text(encoding="utf-8"))
        self.assertEqual(len(fixtures["dataset_history"]), 3)
        self.assertEqual(len(fixtures["column_profiles"]), 6)
        for example in fixtures["dataset_history"]:
            with self.subTest(history=example["name"]):
                self.validate("dataset-history-result.schema.json", example["response"])
        for example in fixtures["column_profiles"]:
            with self.subTest(profile=example["name"]):
                self.validate("dataset-column-profile.schema.json", example["response"])
        numeric = next(x["response"] for x in fixtures["column_profiles"] if x["name"] == "numeric_scale")
        categorical = next(x["response"] for x in fixtures["column_profiles"] if x["name"] == "categorical_with_labels")
        self.assertEqual(len(numeric["sparkline_bins"]), 20)
        self.assertEqual(sum(b["count"] for b in numeric["sparkline_bins"]), 4)
        self.assertEqual(sum(b["count"] for b in categorical["sparkline_bins"]), 5)
        self.assertEqual(sum(x["count"] for x in categorical["stats"]["top_categories"]) + categorical["stats"]["other_count"], 5)
        self.assertEqual(categorical["sparkline_bins"], [{"kind":"categorical", **x} for x in categorical["stats"]["top_categories"]])
        temporal = next(x["response"] for x in fixtures["column_profiles"] if x["name"] == "datetime_scale")
        self.assertEqual(temporal["stats"]["kind"], "temporal")
        self.assertEqual(len(temporal["sparkline_bins"]), 20)
        self.assertEqual(sum(b["count"] for b in temporal["sparkline_bins"]), 3)
        self.assertTrue(all(b["kind"] == "temporal" for b in temporal["sparkline_bins"]))
        self.assertTrue(temporal["stats"]["min"].endswith("Z"))
        self.assertTrue(temporal["stats"]["max"].endswith("Z"))
        constant = next(x["response"] for x in fixtures["column_profiles"] if x["name"] == "numeric_constant")
        self.assertEqual(len(constant["sparkline_bins"]), 1)
        self.assertEqual(constant["sparkline_bins"][0], {"kind":"numeric", "start":7, "end":7, "count":3})
        self.assertIsNone(constant["stats"]["sd"])
        many = next(x["response"] for x in fixtures["column_profiles"] if x["name"] == "categorical_more_than_20")
        self.assertEqual(len(many["stats"]["top_categories"]), 20)
        self.assertEqual(len(many["sparkline_bins"]), 21)
        self.assertEqual(many["sparkline_bins"][-1], {"kind":"other", "count":1})
        self.assertEqual(sum(b["count"] for b in many["sparkline_bins"]), 41)
        self.assertEqual(sum(c["count"] for c in many["stats"]["top_categories"]) + many["stats"]["other_count"], 41)
        empty = next(x["response"] for x in fixtures["column_profiles"] if x["name"] == "categorical_all_missing")
        self.assertIsNone(empty["stats"]["mode"])
        self.assertEqual(empty["stats"]["top_categories"], [])
        self.assertEqual(empty["sparkline_bins"], [])
        self.validate("error.schema.json", fixtures["revision_conflict_error"])

    def test_history_revision_and_dataset_snapshot_invariants(self):
        fixtures = json.loads((SCHEMA_DIR / "examples/dataset-history-and-profiles.json").read_text(encoding="utf-8"))
        self.assertEqual({x["response"]["operation"] for x in fixtures["dataset_history"]}, {"undo", "redo"})
        for example in fixtures["dataset_history"]:
            response = example["response"]
            with self.subTest(history=example["name"]):
                self.assertEqual(response["revision_after"], response["revision_before"] + int(response["changed"]))
                self.assertEqual(response["dataset_info"]["revision"], response["revision_after"])

    def test_profile_kind_is_consistent_with_dtype_and_measure(self):
        base = {"dataset_id":"d1", "revision":0, "column_index":0, "name":"x",
                "missing_count":0, "n_unique":0, "sparkline_bins":[]}
        valid = [
            dict(base, dtype="f64", measure="scale", stats={"kind":"numeric", "min":None, "max":None, "mean":None, "sd":None, "median":None, "q1":None, "q3":None}),
            dict(base, dtype="i64", measure="ordinal", stats={"kind":"categorical", "mode":None, "top_categories":[], "other_count":0}),
            dict(base, dtype="date", measure="scale", stats={"kind":"temporal", "min":None, "max":None}),
            dict(base, dtype="datetime", measure="nominal", stats={"kind":"categorical", "mode":None, "top_categories":[], "other_count":0}),
        ]
        for profile in valid:
            with self.subTest(dtype=profile["dtype"], measure=profile["measure"]):
                self.validate("dataset-column-profile.schema.json", profile)
        invalid = [
            dict(valid[0], stats={"kind":"categorical", "mode":None, "top_categories":[], "other_count":0}),
            dict(valid[1], stats={"kind":"numeric", "min":None, "max":None, "mean":None, "sd":None, "median":None, "q1":None, "q3":None}),
            dict(valid[2], stats={"kind":"numeric", "min":None, "max":None, "mean":None, "sd":None, "median":None, "q1":None, "q3":None}),
            dict(valid[0], sparkline_bins=[{"kind":"categorical", "value":"a", "label":None, "count":1}]),
        ]
        validator = Draft202012Validator(SCHEMAS["dataset-column-profile.schema.json"], registry=REGISTRY)
        for profile in invalid:
            with self.subTest(invalid_dtype=profile["dtype"], invalid_measure=profile["measure"]):
                self.assertTrue(list(validator.iter_errors(profile)))

    def test_history_and_profile_responses_allow_future_fields(self):
        fixtures = json.loads((SCHEMA_DIR / "examples/dataset-history-and-profiles.json").read_text(encoding="utf-8"))
        history = dict(fixtures["dataset_history"][0]["response"], future_field={"v": 1})
        profile = dict(fixtures["column_profiles"][1]["response"], future_field={"v": 1})
        self.validate("dataset-history-result.schema.json", history)
        self.validate("dataset-column-profile.schema.json", profile)

    def test_error_and_request_validation_results(self):
        self.validate("error.schema.json", {"code": "E_METHOD_NOT_IMPLEMENTED", "message_id": "planned",
            "message_en": "Not implemented", "suggested_actions": [], "details": {}, "technical": ""})
        self.validate("error.schema.json", {"code": "E_REVISION_CONFLICT", "message_id": "stale",
            "message_en": "Dataset changed", "suggested_actions": [],
            "details": {"expected_revision": 3, "current_revision": 4}, "technical": ""})
        self.validate("validate-result.schema.json", {"ok": False, "issues": [{
            "severity": "error", "slot": "dependent", "column": "category", "code": "E_TYPE_MISMATCH",
            "message_id": "numeric_required", "message_en": "A numeric column is required",
            "fix": {"action_id": "make_dummies", "label_id": "dummy", "label_en": "Create dummies", "payload": {}}}]})

    def test_dataset_operation_examples_and_response(self):
        fixtures = json.loads((SCHEMA_DIR / "examples/dataset-operations.json").read_text(encoding="utf-8"))
        self.assertEqual(fixtures["contract"], "1.0")
        self.assertEqual(len(fixtures["examples"]), 13)
        for example in fixtures["examples"]:
            with self.subTest(operation=example["name"]):
                self.validate("dataset-operation.schema.json", example["request"])
        self.validate("dataset-operation-result.schema.json", {
            "contract": "1.0", "op": "set_measure", "changed": True,
            "revision_before": 3, "revision_after": 4, "affected_rows": None,
            "affected_columns": ["score"], "warnings": [],
            "dataset_info": {"dataset_id": "d1", "name": "sample", "n_rows": 1,
                "n_cols": 1, "revision": 4, "can_undo": True, "can_redo": False,
                "filter_active": False, "weight_col": None, "split_cols": [], "columns": []},
        })

    def test_invalid_operation_is_rejected(self):
        operation = {"contract":"1.0", "op":"execute_code", "expected_revision":0, "args":{}}
        validator = Draft202012Validator(SCHEMAS["dataset-operation.schema.json"], registry=REGISTRY)
        self.assertTrue(list(validator.iter_errors(operation)))

    def test_operation_schema_rejects_unsafe_or_ambiguous_arguments(self):
        validator = Draft202012Validator(SCHEMAS["dataset-operation.schema.json"], registry=REGISTRY)
        invalid = [
            {"contract":"1.0", "op":"compute", "expected_revision":0,
             "args":{"new_column":"x2", "expression":{"op":"call","function":"system","arguments":[]}}},
            {"contract":"1.0", "op":"compute", "expected_revision":0,
             "args":{"new_column":"x2", "expression":{"op":"call","function":"round","arguments":[{"op":"literal","value":1},{"op":"literal","value":2},{"op":"literal","value":3}]}}},
            {"contract":"1.0", "op":"sort", "expected_revision":0,
             "args":{"keys":[{"column":"x","direction":"asc","nulls":"last"}],"stable":False}},
        ]
        for operation in invalid:
            with self.subTest(operation=operation["op"]):
                self.assertTrue(list(validator.iter_errors(operation)))

    def test_invalid_request_is_rejected(self):
        request = {"contract": "1.0", "method_id": "general.reg.ols", "dataset_id": "d1",
                   "profile": "unsupported", "roles": {}, "options": {}, "seed": -1}
        validator = Draft202012Validator(SCHEMAS["request.schema.json"], registry=REGISTRY)
        self.assertGreaterEqual(len(list(validator.iter_errors(request))), 2)


if __name__ == "__main__":
    unittest.main()
