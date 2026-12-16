import importlib.util
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
spec = importlib.util.spec_from_file_location("guard_ownership", ROOT / "scripts/guard_ownership.py")
guard = importlib.util.module_from_spec(spec)
spec.loader.exec_module(guard)
POLICY = guard.load_policy()


class OwnershipTests(unittest.TestCase):
    def test_agent_core_owned_and_foreign_paths(self):
        self.assertTrue(guard.allowed("agent-core/ols", "rust-core/stat-engine/src/lib.rs", POLICY))
        self.assertFalse(guard.allowed("agent-core/ols", "android-app/app/src/Main.kt", POLICY))

    def test_agent_app_cannot_touch_platform_bridge(self):
        self.assertTrue(guard.allowed("agent-app/ui", "android-app/app/build.gradle.kts", POLICY))
        self.assertFalse(guard.allowed("agent-app/ui", "android-app/engine-bridge/build.gradle.kts", POLICY))

    def test_platform_owned_paths(self):
        self.assertTrue(guard.allowed("agent-platform/ci", ".github/workflows/ci.yml", POLICY))
        self.assertTrue(guard.allowed("agent-platform/ci", "android-app/engine-bridge/src/Gateway.kt", POLICY))
        self.assertFalse(guard.allowed("agent-platform/ci", "rust-core/stat-engine/src/lib.rs", POLICY))

    def test_non_agent_branch_is_unrestricted(self):
        self.assertTrue(guard.allowed("feature/human-work", "any/path", POLICY))


if __name__ == "__main__":
    unittest.main()
