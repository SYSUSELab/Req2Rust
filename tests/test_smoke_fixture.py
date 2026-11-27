from __future__ import annotations

import subprocess
import shutil
from pathlib import Path

from scripts.run_post_repair_agent import run_cargo_check


REPO_ROOT = Path(__file__).resolve().parents[1]


def _copy_smoke_crate(tmp_path: Path) -> Path:
    crate_dir = REPO_ROOT / "examples" / "initial_crates" / "duplicate_alias_smoke"
    workdir = tmp_path / "duplicate_alias_smoke"
    shutil.copytree(crate_dir, workdir, ignore=shutil.ignore_patterns("target", "Cargo.lock"))
    return workdir


def test_duplicate_alias_smoke_fixture_cargo_check(tmp_path: Path) -> None:
    crate_dir = REPO_ROOT / "examples" / "initial_crates" / "duplicate_alias_smoke"
    report_path = REPO_ROOT / "examples" / "semantic_reports" / "duplicate_alias_smoke.md"
    assert (crate_dir / "Cargo.toml").is_file()
    assert (crate_dir / "src" / "lib.rs").is_file()
    assert "duplicate" in report_path.read_text(encoding="utf-8")
    workdir = _copy_smoke_crate(tmp_path)
    completed = subprocess.run(
        ["cargo", "check", "--manifest-path", str(workdir / "Cargo.toml"), "--quiet"],
        cwd=REPO_ROOT,
        check=False,
        capture_output=True,
        text=True,
        timeout=120,
    )
    assert completed.returncode == 0, completed.stderr


def test_run_cargo_check_creates_nested_output_dir(tmp_path: Path) -> None:
    crate_dir = _copy_smoke_crate(tmp_path)
    output_dir = tmp_path / "nested" / "final"
    result = run_cargo_check(crate_dir, output_dir)
    assert result["compiled"] is True
    assert (output_dir / "cargo_check.stdout.log").is_file()
    assert (output_dir / "cargo_check.stderr.log").is_file()
