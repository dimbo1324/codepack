"""Run the real-window end-to-end suite against a release build of the desktop app.

The suite drives the actual window through ``tauri-driver``, so it needs what a normal
check does not: a release binary with the frontend embedded, the driver, and the platform
WebDriver (``msedgedriver`` on Windows, ``WebKitWebDriver`` on Linux). It is deliberately
not part of the quality gate. macOS has no WebDriver for its web view, so it refuses there.
"""

from __future__ import annotations

import argparse
import sys
from pathlib import Path

from scripts._toolkit.config import load_config, repo_root
from scripts._toolkit.console import fail, heading, step
from scripts._toolkit.processes import find_tool, run

SCRIPT_DIR = Path(__file__).resolve().parent


def main(argv: list[str]) -> int:
    config = load_config(SCRIPT_DIR, "e2e.json")

    parser = argparse.ArgumentParser(
        prog="e2e-real-window",
        description="Build the release app and run the real-window end-to-end suite.",
    )
    parser.add_argument(
        "--skip-build",
        action="store_true",
        help="reuse the existing release binary and frontend bundle",
    )
    args = parser.parse_args(argv)

    heading("e2e-real-window")

    if sys.platform == "darwin":
        fail(config["refusals"]["darwin"])
        return 1
    missing = [tool for tool in config["required_tools"] if find_tool(tool) is None]
    if missing:
        fail(f"missing on PATH: {', '.join(missing)}")
        for tool in missing:
            hint = config["install_hints"].get(tool)
            if hint:
                fail(f"  {tool}: {hint}")
        return 1

    root = repo_root()
    if not args.skip_build:
        for entry in config["build_steps"]:
            step(entry["label"])
            result = run(list(entry["argv"]), root)
            if not result.ok:
                fail(f"{entry['label']} failed with exit {result.returncode}")
                return result.returncode

    step("end-to-end suite")
    return run(list(config["test_argv"]), root).returncode


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
