"""Static regression checks for the repository's least-privilege license policy."""
import tomllib
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


class DependencyPolicyTests(unittest.TestCase):
    def test_deny_config_is_valid_toml_and_matches_charter_allowlist(self):
        config = tomllib.loads((ROOT / "deny.toml").read_text(encoding="utf-8"))
        self.assertEqual(set(config["licenses"]["allow"]), {
            "MIT", "Apache-2.0", "BSD-2-Clause", "BSD-3-Clause", "MPL-2.0",
            "BSL-1.0", "Zlib", "ISC", "Unicode-3.0",
        })
        self.assertTrue(config["licenses"]["include-dev"])
        self.assertTrue(config["licenses"]["include-build"])
        self.assertTrue(config["graph"]["all-features"])

    def test_copyleft_and_unapproved_sources_are_not_allowlisted(self):
        config = tomllib.loads((ROOT / "deny.toml").read_text(encoding="utf-8"))
        allowed = set(config["licenses"]["allow"])
        for forbidden in ("GPL-3.0-only", "AGPL-3.0-only", "LGPL-3.0-only"):
            self.assertNotIn(forbidden, allowed)
        self.assertEqual(config["sources"]["unknown-registry"], "deny")
        self.assertEqual(config["sources"]["unknown-git"], "deny")
        self.assertEqual(config["sources"]["allow-git"], [])


if __name__ == "__main__":
    unittest.main()
