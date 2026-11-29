"""The platform table, the catalog and the bundler config have to agree.

Three files name the platforms homedeck bundles for, and nothing else compares them: a
format added to one alone shows up only after a release build.

Run with:  python -m unittest discover -s scripts -t .
"""

from __future__ import annotations

import json
import unittest
from pathlib import Path

from scripts.build_installer.__main__ import SCRIPT_DIR, platform_entry

ROOT = SCRIPT_DIR.parents[1]


def _read_json(path: Path):
    return json.loads(path.read_text(encoding="utf-8"))


class PlatformTableTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls) -> None:
        cls.config = _read_json(SCRIPT_DIR / "config" / "build.json")
        catalog = _read_json(ROOT / "scripts" / "runner" / "config" / "scripts.json")
        cls.advertised = next(
            entry["platforms"] for entry in catalog if entry["title"] == "build-installer"
        )
        tauri = _read_json(ROOT / "apps" / "desktop" / "src-tauri" / "tauri.conf.json")
        cls.targets = set(tauri["bundle"]["targets"])

    def test_the_catalog_advertises_exactly_the_platforms_with_artifacts(self) -> None:
        self.assertEqual(sorted(self.advertised), sorted(self.config["platforms"]))

    def test_every_expected_artifact_comes_from_a_declared_bundle_target(self) -> None:
        for platform, entry in self.config["platforms"].items():
            for artifact in entry["artifacts"]:
                directory = Path(artifact["dir"]).name
                with self.subTest(platform=platform, format=directory):
                    self.assertIn(directory, self.targets)

    def test_macos_expects_a_disk_image(self) -> None:
        entry = platform_entry(self.config, "darwin")
        self.assertIsNotNone(entry)
        self.assertEqual([a["glob"] for a in entry["artifacts"]], ["*.dmg"])
        # The disk image is made from the application bundle.
        self.assertIn("app", self.targets)


if __name__ == "__main__":
    unittest.main()
