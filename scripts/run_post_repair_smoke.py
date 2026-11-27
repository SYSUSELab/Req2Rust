#!/usr/bin/env python3
"""Run the bundled repair-agent smoke workflow."""

from __future__ import annotations

import argparse
import shutil
import subprocess
import sys
from pathlib import Path


REPO_ROOT = Path(__file__).resolve().parents[1]
DEFAULT_SOURCE = REPO_ROOT / "examples" / "initial_crates" / "duplicate_alias_smoke"
DEFAULT_REPORT = REPO_ROOT / "examples" / "semantic_reports" / "duplicate_alias_smoke.md"


def parse_args() -> argparse.Namespace:
    """Parse command-line arguments."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output-dir", type=Path, default=REPO_ROOT / "output" / "post_repair_smoke")
    parser.add_argument("--step-limit", type=int, default=20)
    parser.add_argument("--timeout-sec", type=float, default=900.0)
    parser.add_argument("--reset", action="store_true", help="Replace the smoke work directory if it already exists.")
    return parser.parse_args()


def copy_initial_crate(source: Path, workdir: Path, *, reset: bool) -> None:
    """Copy the tracked initial crate into an ignored output work directory."""
    if workdir.exists():
        if not reset:
            raise FileExistsError(f"{workdir} already exists; pass --reset to replace it")
        shutil.rmtree(workdir)
    shutil.copytree(source, workdir, ignore=shutil.ignore_patterns("target", "Cargo.lock", ".git", "__pycache__"))


def run_duplicate_alias_validation(workdir: Path) -> int:
    """Run a minimal deterministic validation after the agent repair."""
    tests_dir = workdir / "tests"
    tests_dir.mkdir(parents=True, exist_ok=True)
    (tests_dir / "duplicate_alias.rs").write_text(
        """use smoke_probe_contract::Options;

#[test]
fn duplicate_short_alias_is_rejected() {
    let mut options = Options::new();
    assert!(options.add('v').is_ok());
    assert!(options.add('v').is_err());
}
""",
        encoding="utf-8",
    )
    command = ["cargo", "test", "--manifest-path", str(workdir / "Cargo.toml"), "--quiet"]
    return subprocess.run(command, cwd=REPO_ROOT, check=False).returncode


def main() -> int:
    """Run the smoke repair command."""
    args = parse_args()
    workdir = args.output_dir / "workdir" / "duplicate_alias_smoke"
    repair_output = args.output_dir / "repair"
    copy_initial_crate(DEFAULT_SOURCE, workdir, reset=args.reset)
    command = [
        sys.executable,
        str(REPO_ROOT / "scripts" / "run_post_repair_agent.py"),
        "--crate-dir",
        str(workdir),
        "--output-dir",
        str(repair_output),
        "--semantic-report",
        str(DEFAULT_REPORT),
        "--profile",
        "generic",
        "--step-limit",
        str(args.step_limit),
        "--timeout-sec",
        str(args.timeout_sec),
    ]
    repair_returncode = subprocess.run(command, cwd=REPO_ROOT, check=False).returncode
    if repair_returncode != 0:
        return repair_returncode
    return run_duplicate_alias_validation(workdir)


if __name__ == "__main__":
    raise SystemExit(main())
