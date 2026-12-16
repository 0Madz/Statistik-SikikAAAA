"""Regression tests for the 16 KiB ELF/APK verifier using tiny native fixtures."""
import os
import shutil
import subprocess
import tempfile
import unittest
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
VERIFY = ROOT / "scripts/verify_elf_alignment.sh"
CC = os.environ.get("CC", "cc")


class ElfAlignmentTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        for executable in (CC, "readelf", "unzip"):
            if not shutil.which(executable):
                raise RuntimeError(f"required test tool is missing: {executable}")
        cls.temp = tempfile.TemporaryDirectory(prefix="statforge-elf-test-")
        cls.root = Path(cls.temp.name)
        source = cls.root / "fixture.c"
        source.write_text("int statforge_fixture(void) { return 1; }\n", encoding="utf-8")
        cls.aligned = cls.root / "aligned.so"
        cls.unaligned = cls.root / "unaligned.so"
        for output, page_size in ((cls.aligned, 16384), (cls.unaligned, 4096)):
            subprocess.run([CC, "-shared", "-fPIC", f"-Wl,-z,max-page-size={page_size}",
                            str(source), "-o", str(output)], check=True, capture_output=True, text=True)

    @classmethod
    def tearDownClass(cls):
        cls.temp.cleanup()

    def run_verifier(self, path):
        return subprocess.run([str(VERIFY), str(path)], capture_output=True, text=True)

    def test_accepts_16k_shared_object(self):
        result = self.run_verifier(self.aligned)
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn("16 KiB aligned", result.stdout)

    def test_rejects_4k_shared_object(self):
        result = self.run_verifier(self.unaligned)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("< 0x4000", result.stdout)

    def test_checks_shared_object_inside_apk(self):
        apk = self.root / "fixture.apk"
        with zipfile.ZipFile(apk, "w") as archive:
            archive.write(self.aligned, "lib/arm64-v8a/libfixture.so")
        result = self.run_verifier(apk)
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn("16 KiB aligned", result.stdout)


if __name__ == "__main__":
    unittest.main()
