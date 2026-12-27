"""Black-box tests for the cross-agent skill installer."""
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
INSTALLER = ROOT / "scripts" / "install_agent_skills.py"


class InstallerTests(unittest.TestCase):
    def run_installer(self, target: Path, *extra: str) -> subprocess.CompletedProcess[str]:
        return subprocess.run(
            [sys.executable, str(INSTALLER), "--target", str(target), *extra],
            check=False,
            capture_output=True,
            text=True,
        )

    def test_dry_run_does_not_create_target(self):
        with tempfile.TemporaryDirectory() as tmp:
            target = Path(tmp) / "not-created"
            result = self.run_installer(target, "--dry-run", "--hosts", "claude")
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertFalse(target.exists())
            self.assertIn("dry_run=True", result.stdout)

    def test_install_and_reinstall_are_idempotent(self):
        with tempfile.TemporaryDirectory() as tmp:
            target = Path(tmp)
            first = self.run_installer(target, "--hosts", "claude", "codex")
            self.assertEqual(first.returncode, 0, first.stderr)
            skill = target / ".claude" / "skills" / "senior-data-ingest" / "SKILL.md"
            self.assertTrue(skill.is_file())
            content = skill.read_text(encoding="utf-8")
            second = self.run_installer(target, "--hosts", "claude")
            self.assertEqual(second.returncode, 0, second.stderr)
            self.assertEqual(skill.read_text(encoding="utf-8"), content)
            self.assertTrue((target / ".agents" / "skills" / "senior-data-ingest" / "SKILL.md").is_file())

    def test_selective_host_install(self):
        with tempfile.TemporaryDirectory() as tmp:
            target = Path(tmp)
            result = self.run_installer(target, "--hosts", "gemini")
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertTrue((target / ".gemini" / "skills" / "senior-data-verify" / "SKILL.md").is_file())
            self.assertFalse((target / ".claude").exists())


if __name__ == "__main__":
    unittest.main()
