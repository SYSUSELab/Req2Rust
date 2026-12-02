#!/usr/bin/env python3
"""Verify that the public result tables match all reported paper numbers."""

from __future__ import annotations

import csv
import json
from pathlib import Path
from typing import Any


ROOT = Path(__file__).resolve().parents[1]
RESULTS = ROOT / "results/paper_results.json"


def load_json(path: Path) -> Any:
    return json.loads(path.read_text(encoding="utf-8"))


def load_csv(path: Path) -> list[dict[str, str]]:
    with path.open(newline="", encoding="utf-8") as handle:
        return list(csv.DictReader(handle))


def pct(value: float) -> float:
    return round(value * 100.0, 1)


def close(actual: float, expected: float, *, tolerance: float = 0.05) -> None:
    if abs(actual - expected) > tolerance:
        raise AssertionError(f"expected {expected}, got {actual}")


def check_unsafe_metrics(row: dict[str, str], label: str) -> tuple[int, int, float]:
    """核对逐行计数及 CSV 保留六位小数的 unsafe 比例。"""
    unsafe_lines = int(row["unsafe_total_lines"])
    total_lines = int(row["total_lines"])
    ratio = float(row["unsafe_total_ratio"])
    assert 0 <= unsafe_lines <= total_lines and total_lines > 0, f"{label}: invalid unsafe line counts"
    expected = round(unsafe_lines / total_lines, 6)
    assert ratio == expected, f"{label}: unsafe_total_ratio {ratio} != {expected}"
    return unsafe_lines, total_lines, ratio


def check_rq1(data: dict[str, Any]) -> None:
    rows = data["rq1"]["projects"]
    ours_passed = sum(int(row["ours_tests_passed"]) for row in rows)
    cc_passed = sum(int(row["claudecode_tests_passed"]) for row in rows)
    total = sum(int(row["tests_total"]) for row in rows)
    close(pct(ours_passed / total), 91.9)
    close(pct(cc_passed / total), 69.5)
    assert all(row["ours_compilable"] and row["claudecode_compilable"] for row in rows)

    subj_rows = {r["project"]: r for r in load_csv(ROOT / "results/rq1/rq1_subject_metrics.csv")}
    for row in rows:
        sr = subj_rows[row["project"]]
        assert int(sr["files"]) == row["files"]
        assert int(sr["code_lines"]) == row["code_lines"]

    quality_rows = load_csv(ROOT / "results/rq1/rq1_quality_metrics.csv")
    quality_by_subject = {(row["project"], row["method"]): row for row in quality_rows}
    assert len(quality_rows) == len(quality_by_subject) == 2 * len(rows)
    assert all(row["compiled"] == "True" for row in quality_rows)
    ablation_full = {
        row["project"]: row
        for row in load_csv(ROOT / "results/rq3_ablation/ablation_project_metrics.csv")
        if row["condition"] == "full"
    }
    for row in rows:
        project = row["project"]
        ours = check_unsafe_metrics(quality_by_subject[project, "our_method"], f"RQ1 {project} Req2Rust")
        baseline = check_unsafe_metrics(quality_by_subject[project, "claude_code"], f"RQ1 {project} Claude Code")
        assert ours == check_unsafe_metrics(ablation_full[project], f"RQ3 {project} full"), project
        close(ours[2] * 100, row["ours_unsafe_rate_percent"], tolerance=0.005)
        close(baseline[2] * 100, row["claudecode_unsafe_rate_percent"], tolerance=0.005)


def check_rq2(data: dict[str, Any]) -> None:
    rows = data["rq2"]["modules"]
    close(pct(sum(row["ours_tests_passed"] / row["tests_total"] for row in rows) / len(rows)), 87.9)
    close(pct(sum(row["claudecode_tests_passed"] / row["tests_total"] for row in rows) / len(rows)), 45.4)
    assert all(row["ours_compilable"] and row["claudecode_compilable"] for row in rows)
    summary = load_csv(ROOT / "results/rq2/ohos_summary_metrics.csv")[0]
    close(pct(float(summary["test_pass_rate_project_average"])), 87.9)
    assert summary["compiled_modules"] == "5"
    project_rows = load_csv(ROOT / "results/rq2/ohos_project_metrics.csv")
    projects = {row["module"]: row for row in project_rows}
    assert len(project_rows) == len(projects) == len(rows)
    unsafe_total = total_lines = 0
    for row in rows:
        module = row["module"]
        unsafe, total, ratio = check_unsafe_metrics(projects[module], f"RQ2 {module}")
        close(ratio * 100, row["ours_unsafe_rate_percent"], tolerance=0.005)
        unsafe_total += unsafe
        total_lines += total
    assert (unsafe_total, total_lines) == check_unsafe_metrics(summary, "RQ2 summary")[:2]


def check_rq3(data: dict[str, Any]) -> None:
    trace_rows = load_csv(ROOT / "results/rq3_ablation/mrs_rds_traceability.csv")
    totals = data["rq3"]["traceability_totals"]
    assert sum(int(r["mrs_docs"]) for r in trace_rows) == totals["mrs_docs"]
    assert sum(int(r["mrs_obligations"]) for r in trace_rows) == totals["mrs_obligations"]
    assert sum(int(r["semantic_points"]) for r in trace_rows) == totals["semantic_points"]
    assert sum(int(r["rds_units"]) for r in trace_rows) == totals["rds_units"]
    alloc = sum(int(r["allocated_obligations"]) for r in trace_rows)
    traced = sum(int(r["traceable_units"]) for r in trace_rows)
    close(pct(alloc / totals["mrs_obligations"]), totals["obligation_allocation_percent"])
    close(pct(traced / totals["rds_units"]), totals["unit_traceability_percent"])

    expected = {row["variant"]: row for row in data["rq3"]["variants"]}
    csv_rows = {row["condition"]: row for row in load_csv(ROOT / "results/rq3_ablation/ablation_summary_metrics.csv")}
    mapping = {
        "Full Req2Rust": "full",
        "No semantic validator": "no_semantic_gate",
        "Before unsafe reduction": "no_unsafe_gate",
        "Initial Rust only": "initial_rust",
    }
    for variant, condition in mapping.items():
        expected_row = expected[variant]
        actual = csv_rows[condition]
        assert int(actual["compiled_projects"]) == expected_row["compiled_projects"]
        assert int(actual["projects_total"]) == expected_row["projects_total"]
        close(pct(float(actual["test_pass_rate"])), expected_row["test_pass_rate_percent"])
        close(float(actual["unsafe_total_ratio"]) * 100.0, expected_row["unsafe_rate_percent"], tolerance=0.0001)


def main() -> int:
    data = load_json(RESULTS)
    check_rq1(data)
    check_rq2(data)
    check_rq3(data)
    print("paper numbers match")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
