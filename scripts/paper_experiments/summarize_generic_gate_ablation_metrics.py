#!/usr/bin/env python3
"""论文实验：汇总 generic7 gate 消融的测试通过率、编译状态和 unsafe 比例。"""

from __future__ import annotations

import argparse
import csv
import importlib.util
import json
import re
import sys
from dataclasses import dataclass
from datetime import datetime
from pathlib import Path
from typing import Any


REPO_ROOT = Path(__file__).resolve().parents[2]
SCRIPT_DIR = Path(__file__).resolve().parent
SELECTED_SCRIPT = SCRIPT_DIR / "run_rq1_generic_evaluation.py"
QUALITY_SCRIPT = SCRIPT_DIR / "compute_rust_project_quality_metrics.py"
BUNDLED_PROJECT_METRICS = REPO_ROOT / "results/rq3_ablation/ablation_project_metrics.csv"

DEFAULT_OUTPUT_DIR = (
    REPO_ROOT
    / "output/paper_experiments/ablation"
    / f"generic7_ablation_metrics_{datetime.now().strftime('%Y%m%d_%H%M%S')}"
)
DEFAULT_FULL_TEST_SUMMARY = (
    REPO_ROOT
    / "output/paper_experiments/rq1_generic_evaluation/"
    "rq1_full_ours/summary.json"
)
DEFAULT_NO_SEMANTIC_SUMMARY = (
    REPO_ROOT
    / "output/paper_experiments/ablation/generic7_no_semantic_gate_20260628_022056/summary.json"
)
DEFAULT_NO_UNSAFE_SUMMARY = (
    REPO_ROOT
    / "output/paper_experiments/ablation/"
    "generic7_no_unsafe_from_full_run_20260628_fixed2/summary.json"
)
DEFAULT_INITIAL_SUMMARY = (
    REPO_ROOT / "output/paper_experiments/ablation/generic7_prepare_20260628_015642/summary.json"
)


@dataclass(frozen=True)
class ConditionSpec:
    """描述一种待统计的实验条件。"""

    condition: str
    source_kind: str
    source_summary: Path
    crate_roots: dict[str, Path]


def load_script_module(name: str, path: Path) -> Any:
    """按路径加载论文实验脚本模块。"""
    spec = importlib.util.spec_from_file_location(name, path)
    if not spec or not spec.loader:
        raise RuntimeError(f"cannot load script module: {path}")
    module = importlib.util.module_from_spec(spec)
    sys.modules[spec.name] = module
    spec.loader.exec_module(module)
    return module


SELECTED = load_script_module("rq1_generic_evaluation", SELECTED_SCRIPT)
QUALITY = load_script_module("rust_project_quality_metrics", QUALITY_SCRIPT)
PROJECTS: tuple[str, ...] = tuple(SELECTED.PROJECTS)


def read_json(path: Path) -> Any:
    """读取 JSON 文件。"""
    return json.loads(path.read_text(encoding="utf-8"))


def write_json(path: Path, payload: Any) -> None:
    """写入稳定 JSON 文件。"""
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(payload, ensure_ascii=False, indent=2, sort_keys=True) + "\n", encoding="utf-8")


def safe_name(value: str) -> str:
    """转换为路径安全名称。"""
    safe = re.sub(r"[^A-Za-z0-9_.-]+", "_", value).strip("._")
    return safe or "item"


def project_modules(summary_path: Path) -> list[dict[str, Any]]:
    """读取顶层 summary 中的 modules 列表。"""
    payload = read_json(summary_path)
    modules = payload.get("modules") if isinstance(payload, dict) else None
    if not isinstance(modules, list):
        raise ValueError(f"summary modules is not a list: {summary_path}")
    return modules


def roots_from_initial_reuse_summary(summary_path: Path) -> dict[str, Path]:
    """从 prepare summary 的 reused initial summary 定位 rendered_artifacts。"""
    roots: dict[str, Path] = {}
    for item in project_modules(summary_path):
        module_id = str(item.get("module_id", "")).strip()
        reused_summary = Path(str(item.get("reused_initial_summary", ""))).expanduser()
        if not module_id or not reused_summary:
            raise ValueError(f"invalid reused_initial_summary item in {summary_path}: {item}")
        payload = read_json(reused_summary)
        rendered_root = (
            payload.get("dld", {})
            .get("artifacts", {})
            .get("rendered_root", "")
            if isinstance(payload, dict)
            else ""
        )
        if not rendered_root:
            raise ValueError(f"reused initial summary missing dld.artifacts.rendered_root: {reused_summary}")
        roots[module_id] = Path(str(rendered_root)).expanduser().resolve()
    return roots


def roots_from_agentic_summary(summary_path: Path) -> dict[str, Path]:
    """从已完成 run 的 rust_agentic summary 定位 artifacts.rendered_root。"""
    roots: dict[str, Path] = {}
    for item in project_modules(summary_path):
        module_id = str(item.get("module_id", "")).strip()
        module_summary_path = Path(str(item.get("summary_path", ""))).expanduser()
        if not module_id or not module_summary_path:
            raise ValueError(f"invalid summary_path item in {summary_path}: {item}")
        payload = read_json(module_summary_path)
        modules = payload.get("modules") if isinstance(payload, dict) else None
        module_payload = modules.get(module_id) if isinstance(modules, dict) else None
        if not isinstance(module_payload, dict) and isinstance(modules, dict) and len(modules) == 1:
            module_payload = next(iter(modules.values()))
        rendered_root = (
            module_payload.get("artifacts", {}).get("rendered_root", "")
            if isinstance(module_payload, dict)
            else ""
        )
        if not rendered_root:
            raise ValueError(f"rust_agentic summary missing artifacts.rendered_root: {module_summary_path}")
        roots[module_id] = Path(str(rendered_root)).expanduser().resolve()
    return roots


def roots_from_restored_summary(summary_path: Path) -> dict[str, Path]:
    """从 no-unsafe restore summary 定位 restored_root。"""
    roots: dict[str, Path] = {}
    for item in project_modules(summary_path):
        module_id = str(item.get("module_id", "")).strip()
        restored_root = Path(str(item.get("restored_root", ""))).expanduser()
        if not module_id or not restored_root:
            raise ValueError(f"invalid restored_root item in {summary_path}: {item}")
        roots[module_id] = restored_root.resolve()
    return roots


def full_roots_from_rq1_runner() -> dict[str, Path]:
    """复用 RQ1 RQ1 benchmark runner 的 full 方法 crate 映射。"""
    roots = getattr(SELECTED.STRICT, "OUR_CRATES")
    return {project: Path(roots[project]).expanduser().resolve() for project in PROJECTS}


def validate_crate_roots(condition: str, crate_roots: dict[str, Path]) -> None:
    """确认每个项目都有 Cargo.toml。"""
    missing_projects = [project for project in PROJECTS if project not in crate_roots]
    if missing_projects:
        raise FileNotFoundError(f"{condition} missing projects: {missing_projects}")
    missing_cargo = [str(crate_roots[project]) for project in PROJECTS if not (crate_roots[project] / "Cargo.toml").is_file()]
    if missing_cargo:
        raise FileNotFoundError(f"{condition} Cargo.toml not found: {missing_cargo}")


def collect_compile_unsafe_metrics(
    condition: str,
    crate_roots: dict[str, Path],
    output_dir: Path,
    timeout: int,
) -> list[dict[str, Any]]:
    """对一个条件的七个 crate 统计 cargo check 和 unsafe 比例。"""
    rows: list[dict[str, Any]] = []
    for project in PROJECTS:
        crate_dir = crate_roots[project]
        target_dir = output_dir / "cargo_targets" / safe_name(f"{condition}_{project}") / "check"
        cargo_check = QUALITY.run_cargo_check(crate_dir, target_dir, timeout)
        unsafe_analysis = QUALITY.analyze_unsafe_scopes(crate_dir)
        unsafe_summary = unsafe_analysis["summary"]
        rows.append(
            {
                "condition": condition,
                "project": project,
                "crate_dir": str(crate_dir),
                "compiled": bool(cargo_check["compiled"]),
                "cargo_check_returncode": cargo_check["returncode"],
                "cargo_check_error": cargo_check["error"],
                "unsafe_total_lines": int(unsafe_summary["unsafe_total_lines"]),
                "total_lines": int(unsafe_summary["total_lines"]),
                "code_lines": int(unsafe_summary["code_lines"]),
                "unsafe_total_ratio": float(unsafe_summary["unsafe_total_ratio"]),
                "cargo_check": cargo_check,
                "unsafe_analysis": unsafe_analysis,
            }
        )
        print(
            f"[metrics][{condition}][{project}] "
            f"compiled={rows[-1]['compiled']} unsafe={rows[-1]['unsafe_total_ratio']:.6f}"
        )
    return rows


def selected_case_results_for_uncompiled(case: Any) -> dict[str, Any]:
    """为不可编译 crate 生成不可运行 case 记录。"""
    probe = SELECTED.selected_probe_for(case)
    base = {
        **case.__dict__,
        "source_root": str(SELECTED.SOURCE_ROOTS[case.project]),
        "source_excerpt": SELECTED.source_excerpt(case.project, case.source_file, case.line),
    }
    return {
        **base,
        "adapted": probe is not None,
        "status": "crate_not_compilable",
        "semantic_assertions": list(probe.semantic_assertions) if probe is not None else [],
        "our_method": {
            "method": "our_method",
            "project": case.project,
            "case_id": case.case_id,
            "status": "crate_not_compilable",
            "passed": False,
            "infrastructure_error": False,
            "probe_crate": "",
            "returncode": None,
            "stdout_tail": "",
            "stderr_tail": "",
        },
    }


def run_selected_tests_for_condition(
    condition: str,
    crate_roots: dict[str, Path],
    compiled_by_project: dict[str, bool],
    output_dir: Path,
    timeout: int,
    strict_summary: Path,
) -> dict[str, Any]:
    """用 RQ1 benchmark 30 case 统计一种条件的测试通过率。"""
    tests_dir = output_dir / "rq1_benchmark_tests" / condition
    tests_dir.mkdir(parents=True, exist_ok=True)
    old_roots = dict(SELECTED.STRICT.OUR_CRATES)
    SELECTED.STRICT.OUR_CRATES.update(crate_roots)
    try:
        cases = SELECTED.selected_cases(list(PROJECTS), strict_summary)
        manifest = {
            "suite": "rq1_generic_evaluation",
            "condition": condition,
            "projects": list(PROJECTS),
            "crate_roots": {project: str(crate_roots[project]) for project in PROJECTS},
            "samples": {
                project: [case.__dict__ for case in cases if case.project == project]
                for project in PROJECTS
            },
        }
        write_json(tests_dir / "rq1_benchmark_manifest.json", manifest)
        results: list[dict[str, Any]] = []
        for project in PROJECTS:
            project_cases = [case for case in cases if case.project == project]
            if not compiled_by_project.get(project, False):
                project_results = [selected_case_results_for_uncompiled(case) for case in project_cases]
                for result in project_results:
                    case_path = tests_dir / "cases" / project / f"{SELECTED.STRICT.sanitize(result['case_id'])}.json"
                    write_json(case_path, result)
            else:
                project_results = [
                    SELECTED.run_case(case, ["our_method"], tests_dir, timeout)
                    for case in project_cases
                ]
            results.extend(project_results)
            passed = sum(1 for item in project_results if item["our_method"].get("passed"))
            print(f"[tests][{condition}][{project}] our_method={passed}/{len(project_results)}")
        summary = SELECTED.summarize(results, ["our_method"], tests_dir)
        summary["condition"] = condition
        summary["crate_roots"] = {project: str(crate_roots[project]) for project in PROJECTS}
        write_json(tests_dir / "summary.json", summary)
        return summary
    finally:
        SELECTED.STRICT.OUR_CRATES.clear()
        SELECTED.STRICT.OUR_CRATES.update(old_roots)


def load_full_test_summary(condition: str, full_summary_path: Path, output_dir: Path) -> dict[str, Any]:
    """读取 RQ1 RQ1 benchmark full 测试结果并复制到本次输出。"""
    summary = read_json(full_summary_path)
    copied = {**summary, "condition": condition, "source_summary": str(full_summary_path.resolve())}
    target = output_dir / "rq1_benchmark_tests" / condition / "summary.json"
    write_json(target, copied)
    return copied


def project_test_rows(condition: str, test_summary: dict[str, Any]) -> list[dict[str, Any]]:
    """从 RQ1 benchmark summary 生成项目级测试行。"""
    rows: list[dict[str, Any]] = []
    project_summaries = test_summary.get("project_summaries", {})
    for project in PROJECTS:
        item = project_summaries.get(project, {})
        cases = int(item.get("cases", 0) or 0)
        passed = int(item.get("our_method_passed", 0) or 0)
        rows.append(
            {
                "condition": condition,
                "project": project,
                "tests_total": cases,
                "tests_passed": passed,
                "test_pass_rate": passed / cases if cases else 0.0,
                "adapted_cases": int(item.get("adapted", 0) or 0),
                "missing_probe": int(item.get("missing_probe", 0) or 0),
            }
        )
    return rows


def merge_project_rows(
    quality_rows: list[dict[str, Any]],
    test_rows: list[dict[str, Any]],
    source_kind: str,
    source_summary: Path,
) -> list[dict[str, Any]]:
    """合并项目级质量指标和测试指标。"""
    tests_by_project = {row["project"]: row for row in test_rows}
    merged: list[dict[str, Any]] = []
    for row in quality_rows:
        tests = tests_by_project[row["project"]]
        merged.append(
            {
                "condition": row["condition"],
                "source_kind": source_kind,
                "project": row["project"],
                "crate_dir": row["crate_dir"],
                "compiled": row["compiled"],
                "cargo_check_returncode": row["cargo_check_returncode"],
                "cargo_check_error": row["cargo_check_error"],
                "tests_total": tests["tests_total"],
                "tests_passed": tests["tests_passed"],
                "test_pass_rate": tests["test_pass_rate"],
                "adapted_cases": tests["adapted_cases"],
                "missing_probe": tests["missing_probe"],
                "unsafe_total_lines": row["unsafe_total_lines"],
                "total_lines": row["total_lines"],
                "code_lines": row["code_lines"],
                "unsafe_total_ratio": row["unsafe_total_ratio"],
                "source_summary": str(source_summary.resolve()),
            }
        )
    return merged


def aggregate_condition_rows(condition: str, rows: list[dict[str, Any]]) -> dict[str, Any]:
    """汇总一种条件的项目级指标。"""
    projects_total = len(rows)
    compiled_projects = sum(1 for row in rows if row["compiled"])
    tests_total = sum(int(row["tests_total"]) for row in rows)
    tests_passed = sum(int(row["tests_passed"]) for row in rows)
    total_lines = sum(int(row["total_lines"]) for row in rows)
    unsafe_lines = sum(int(row["unsafe_total_lines"]) for row in rows)
    return {
        "condition": condition,
        "projects_total": projects_total,
        "compiled_projects": compiled_projects,
        "compile_rate": compiled_projects / projects_total if projects_total else 0.0,
        "tests_total": tests_total,
        "tests_passed": tests_passed,
        "test_pass_rate": tests_passed / tests_total if tests_total else 0.0,
        "unsafe_total_lines": unsafe_lines,
        "total_lines": total_lines,
        "unsafe_total_ratio": round(unsafe_lines / total_lines, 6) if total_lines else 0.0,
    }


def write_project_csv(path: Path, rows: list[dict[str, Any]]) -> None:
    """写出项目级 CSV。"""
    path.parent.mkdir(parents=True, exist_ok=True)
    fieldnames = [
        "condition",
        "source_kind",
        "project",
        "crate_dir",
        "compiled",
        "cargo_check_returncode",
        "cargo_check_error",
        "tests_total",
        "tests_passed",
        "test_pass_rate",
        "adapted_cases",
        "missing_probe",
        "unsafe_total_lines",
        "total_lines",
        "code_lines",
        "unsafe_total_ratio",
        "source_summary",
    ]
    with path.open("w", encoding="utf-8", newline="") as handle:
        writer = csv.DictWriter(handle, fieldnames=fieldnames)
        writer.writeheader()
        writer.writerows(rows)


def write_summary_csv(path: Path, rows: list[dict[str, Any]]) -> None:
    """写出条件级 CSV。"""
    path.parent.mkdir(parents=True, exist_ok=True)
    fieldnames = [
        "condition",
        "projects_total",
        "compiled_projects",
        "compile_rate",
        "tests_total",
        "tests_passed",
        "test_pass_rate",
        "unsafe_total_lines",
        "total_lines",
        "unsafe_total_ratio",
    ]
    with path.open("w", encoding="utf-8", newline="") as handle:
        writer = csv.DictWriter(handle, fieldnames=fieldnames)
        writer.writeheader()
        writer.writerows(rows)


def build_condition_specs(args: argparse.Namespace) -> list[ConditionSpec]:
    """构造四种实验条件。"""
    full_summary = args.full_test_summary or DEFAULT_FULL_TEST_SUMMARY
    no_semantic_summary = args.no_semantic_summary or DEFAULT_NO_SEMANTIC_SUMMARY
    no_unsafe_summary = args.no_unsafe_summary or DEFAULT_NO_UNSAFE_SUMMARY
    initial_summary = args.initial_summary or DEFAULT_INITIAL_SUMMARY
    specs = [
        ConditionSpec("full", "rq1_full", full_summary, full_roots_from_rq1_runner()),
        ConditionSpec(
            "no_semantic_gate",
            "postrepair_ablation_no_semantic_gate",
            no_semantic_summary,
            roots_from_agentic_summary(no_semantic_summary),
        ),
        ConditionSpec(
            "no_unsafe_gate",
            "restored_before_unsafe_gate",
            no_unsafe_summary,
            roots_from_restored_summary(no_unsafe_summary),
        ),
        ConditionSpec(
            "initial_rust",
            "reconstructed_initial_rust",
            initial_summary,
            roots_from_initial_reuse_summary(initial_summary),
        ),
    ]
    for spec in specs:
        validate_crate_roots(spec.condition, spec.crate_roots)
    if not args.rerun_full_tests and not full_summary.is_file():
        raise FileNotFoundError(f"full test summary not found: {full_summary}")
    return specs


def load_bundled_project_rows() -> dict[str, list[dict[str, Any]]]:
    """读取公开归档的项目级指标，不访问其中记录的历史路径。"""
    rows_by_condition: dict[str, list[dict[str, Any]]] = {
        condition: [] for condition in ("full", "no_semantic_gate", "no_unsafe_gate", "initial_rust")
    }
    with BUNDLED_PROJECT_METRICS.open(encoding="utf-8", newline="") as handle:
        for raw_row in csv.DictReader(handle):
            row: dict[str, Any] = dict(raw_row)
            row["compiled"] = {"True": True, "False": False}[row["compiled"]]
            for column in (
                "cargo_check_returncode", "tests_total", "tests_passed", "adapted_cases",
                "missing_probe", "unsafe_total_lines", "total_lines", "code_lines",
            ):
                row[column] = int(row[column])
            for column in ("test_pass_rate", "unsafe_total_ratio"):
                row[column] = float(row[column])
            rows_by_condition[row["condition"]].append(row)
    for condition, rows in rows_by_condition.items():
        if sorted(row["project"] for row in rows) != sorted(PROJECTS):
            raise ValueError(f"{BUNDLED_PROJECT_METRICS}: invalid project coverage for {condition}")
    return rows_by_condition


def run_summary(args: argparse.Namespace) -> dict[str, Any]:
    """执行完整汇总流程。"""
    output_dir = args.output_dir.resolve()
    try:
        specs = build_condition_specs(args)
    except FileNotFoundError as exc:
        if args.rerun_full_tests or any((
            args.full_test_summary, args.no_semantic_summary, args.no_unsafe_summary, args.initial_summary,
        )):
            raise
        print(f"[ablation-metrics] archive unavailable ({exc}); using {BUNDLED_PROJECT_METRICS}")
        bundled_rows = load_bundled_project_rows()
        write_json(output_dir / "input_manifest.json", {"bundled_project_metrics_csv": str(BUNDLED_PROJECT_METRICS)})
        return write_summary_outputs(
            output_dir,
            [row for rows in bundled_rows.values() for row in rows],
            [aggregate_condition_rows(condition, rows) for condition, rows in bundled_rows.items()],
            {},
        )
    write_json(
        output_dir / "input_manifest.json",
        {
            "projects": list(PROJECTS),
            "conditions": [
                {
                    "condition": spec.condition,
                    "source_kind": spec.source_kind,
                    "source_summary": str(spec.source_summary.resolve()),
                    "crate_roots": {project: str(spec.crate_roots[project]) for project in PROJECTS},
                }
                for spec in specs
            ],
            "full_test_summary": str(specs[0].source_summary.resolve()),
            "strict_summary": str(args.strict_summary.resolve()),
        },
    )

    all_project_rows: list[dict[str, Any]] = []
    summary_rows: list[dict[str, Any]] = []
    details: dict[str, Any] = {}
    for spec in specs:
        quality_rows = collect_compile_unsafe_metrics(
            spec.condition,
            spec.crate_roots,
            output_dir / "quality_metrics",
            args.cargo_timeout,
        )
        compiled_by_project = {row["project"]: bool(row["compiled"]) for row in quality_rows}
        if spec.condition == "full" and not args.rerun_full_tests:
            test_summary = load_full_test_summary(spec.condition, spec.source_summary, output_dir)
        else:
            test_summary = run_selected_tests_for_condition(
                spec.condition,
                spec.crate_roots,
                compiled_by_project,
                output_dir,
                args.probe_timeout,
                args.strict_summary,
            )
        merged_rows = merge_project_rows(
            quality_rows,
            project_test_rows(spec.condition, test_summary),
            spec.source_kind,
            spec.source_summary,
        )
        all_project_rows.extend(merged_rows)
        summary_rows.append(aggregate_condition_rows(spec.condition, merged_rows))
        details[spec.condition] = {
            "quality_rows": quality_rows,
            "test_summary": test_summary,
            "summary": summary_rows[-1],
        }
    return write_summary_outputs(output_dir, all_project_rows, summary_rows, details)


def write_summary_outputs(
    output_dir: Path,
    all_project_rows: list[dict[str, Any]],
    summary_rows: list[dict[str, Any]],
    details: dict[str, Any],
) -> dict[str, Any]:
    """统一写出重跑或公开归档的汇总结果。"""
    for row in summary_rows:
        print(
            f"[summary][{row['condition']}] tests={row['tests_passed']}/{row['tests_total']} "
            f"compiled={row['compiled_projects']}/{row['projects_total']} unsafe={row['unsafe_total_ratio']:.6f}"
        )
    write_project_csv(output_dir / "ablation_project_metrics.csv", all_project_rows)
    write_summary_csv(output_dir / "ablation_summary_metrics.csv", summary_rows)
    payload = {
        "suite": "generic7_gate_ablation_metrics",
        "output_dir": str(output_dir),
        "projects": list(PROJECTS),
        "project_metrics_csv": str(output_dir / "ablation_project_metrics.csv"),
        "summary_metrics_csv": str(output_dir / "ablation_summary_metrics.csv"),
        "summary_rows": summary_rows,
        "project_rows": all_project_rows,
        "details": details,
    }
    write_json(output_dir / "summary.json", payload)
    return payload


def parse_args() -> argparse.Namespace:
    """解析命令行参数。"""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output-dir", type=Path, default=DEFAULT_OUTPUT_DIR)
    parser.add_argument("--full-test-summary", type=Path)
    parser.add_argument("--no-semantic-summary", type=Path)
    parser.add_argument("--no-unsafe-summary", type=Path)
    parser.add_argument("--initial-summary", type=Path)
    parser.add_argument("--strict-summary", type=Path, default=SELECTED.STRICT_FINAL_SUMMARY)
    parser.add_argument("--cargo-timeout", type=int, default=180)
    parser.add_argument("--probe-timeout", type=int, default=120)
    parser.add_argument("--rerun-full-tests", action="store_true")
    return parser.parse_args()


def main() -> int:
    """入口。"""
    payload = run_summary(parse_args())
    print(f"[ablation-metrics] summary={payload['output_dir']}/summary.json")
    print(f"[ablation-metrics] project_csv={payload['project_metrics_csv']}")
    print(f"[ablation-metrics] summary_csv={payload['summary_metrics_csv']}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
