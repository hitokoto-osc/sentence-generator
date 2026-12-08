import importlib.util
import tempfile
import unittest
from pathlib import Path


spec = importlib.util.spec_from_file_location(
    "record_changelog", Path(__file__).with_name("record-changelog.py")
)
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)


class RecordChangelog(unittest.TestCase):
    def test_prepend_and_retry(self):
        with tempfile.TemporaryDirectory() as directory:
            changelog = Path(directory, "CHANGELOG.md")
            section = Path(directory, "section.md")
            old = "# Changelog\n\n## [0.1.0] - 2026-12-08\n\n- First.\n"
            new = "## [0.2.0] - 2026-12-09\n\n- Second.\n"
            changelog.write_text(old, encoding="utf-8")
            section.write_text(new + "\n", encoding="utf-8")
            for _ in range(2):
                module.record(changelog, section, "bundle-parser-js-v0.2.0")
                self.assertEqual(
                    changelog.read_text(encoding="utf-8"),
                    "# Changelog\n\n" + new + "\n" + old.removeprefix("# Changelog\n\n"),
                )
                self.assertEqual(section.read_text(encoding="utf-8"), new)

    def test_reject_conflict_and_wrong_version(self):
        with tempfile.TemporaryDirectory() as directory:
            changelog = Path(directory, "CHANGELOG.md")
            section = Path(directory, "section.md")
            old = "# Changelog\n\n## [2.0.0] - 2026-12-07\n\n- First.\n"
            changelog.write_text(old, encoding="utf-8")
            section.write_text("## [2.0.0] - 2026-12-07\n\n- Different.\n", encoding="utf-8")
            for tag in ("v2.0.0", "v2.1.0"):
                with self.assertRaises(ValueError):
                    module.record(changelog, section, tag)
                self.assertEqual(changelog.read_text(encoding="utf-8"), old)


if __name__ == "__main__":
    unittest.main()
