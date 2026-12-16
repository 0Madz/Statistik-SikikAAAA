import importlib.util
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
spec = importlib.util.spec_from_file_location("guard_content", ROOT / "scripts/guard_content.py")
guard = importlib.util.module_from_spec(spec)
spec.loader.exec_module(guard)


class ContentGuardTests(unittest.TestCase):
    def test_detects_private_key_without_exposing_contents(self):
        marker = b"-----BEGIN " + b"RSA " + b"PRIVATE KEY-----"
        self.assertEqual(guard.scan_bytes(marker), ["private-key PEM"])

    def test_detects_github_and_aws_token_shapes(self):
        self.assertEqual(guard.scan_bytes(b"ghp_" + b"A" * 36), ["GitHub token"])
        self.assertEqual(guard.scan_bytes(b"AKIA" + b"A" * 16), ["AWS access key"])

    def test_normal_text_is_not_flagged(self):
        self.assertEqual(guard.scan_bytes(b"This is documentation, not a credential."), [])


if __name__ == "__main__":
    unittest.main()
