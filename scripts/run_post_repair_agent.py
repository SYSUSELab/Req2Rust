#!/usr/bin/env python3
"""对已有 Rust crate 运行 Req2Rust 后修复 agent。"""

from __future__ import annotations

import argparse
import json
import subprocess
import sys
from pathlib import Path
from typing import Any


REPO_ROOT = Path(__file__).resolve().parents[1]
if str(REPO_ROOT) not in sys.path:
    sys.path.insert(0, str(REPO_ROOT))

from framework.agentic_codegen import OpenAIRepairRunner  # noqa: E402
from framework.agentic_codegen import build_generic_module_repair_prompt  # noqa: E402
from framework.agentic_codegen import build_module_repair_prompt  # noqa: E402
from framework.io import OpenAICompatibleJsonClient  # noqa: E402


DONE_TOKEN = "COMPLETE_TASK_AND_SUBMIT_FINAL_OUTPUT"


def write_json(path: Path, payload: Any) -> None:
    """稳定写入 JSON 文件。"""
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(payload, ensure_ascii=False, indent=2, sort_keys=True) + "\n", encoding="utf-8")


def run_cargo_check(crate_dir: Path, output_dir: Path) -> dict[str, Any]:
    """运行真实 cargo check，并返回可写入 agent context 的诊断。"""
    output_dir.mkdir(parents=True, exist_ok=True)
    manifest = crate_dir / "Cargo.toml"
    command = ["cargo", "check", "--manifest-path", str(manifest), "--quiet"]
    try:
        completed = subprocess.run(command, cwd=crate_dir, capture_output=True, text=True, check=False, timeout=900)
    except Exception as exc:  # noqa: BLE001
        return {
            "command": command,
            "compiled": False,
            "error": str(exc),
            "returncode": 124,
            "stderr_path": "",
            "stdout_path": "",
        }
    stdout_path = output_dir / "cargo_check.stdout.log"
    stderr_path = output_dir / "cargo_check.stderr.log"
    stdout_path.write_text(completed.stdout, encoding="utf-8")
    stderr_path.write_text(completed.stderr, encoding="utf-8")
    return {
        "command": command,
        "compiled": completed.returncode == 0,
        "error": "" if completed.returncode == 0 else "cargo check failed",
        "returncode": completed.returncode,
        "stderr_path": str(stderr_path),
        "stdout_path": str(stdout_path),
    }


def build_agent_context(args: argparse.Namespace, cargo_result: dict[str, Any], context_path: Path) -> dict[str, Any]:
    """构造后修复 agent context。"""
    crate_dir = args.crate_dir.resolve()
    output_dir = args.output_dir.resolve()
    verify_command = ["cargo", "check", "--manifest-path", str(crate_dir / "Cargo.toml"), "--quiet"]
    blocking_summary: list[dict[str, Any]] = []
    if not cargo_result["compiled"]:
        blocking_summary.append(
            {
                "gate": "cargo_check",
                "status": "failed",
                "log": cargo_result["stderr_path"],
                "returncode": cargo_result["returncode"],
            }
        )
    if args.semantic_report:
        blocking_summary.append({"gate": "semantic_audit", "status": "needs_repair", "report": str(args.semantic_report)})
    if args.unsafe_report:
        blocking_summary.append({"gate": "unsafe_refactor_audit", "status": "needs_repair", "report": str(args.unsafe_report)})
    return {
        "schema_version": "req2rust_open_post_repair_context_v1",
        "agent_context_path": str(context_path),
        "profile": args.profile,
        "rust_project_root": str(crate_dir),
        "cargo_manifest": str(crate_dir / "Cargo.toml"),
        "current_gates": {
            "blocking_summary": blocking_summary,
            "cargo_check": cargo_result,
            "semantic_audit_report_path": str(args.semantic_report) if args.semantic_report else "",
            "unsafe_refactor_report_path": str(args.unsafe_report) if args.unsafe_report else "",
        },
        "repair_completion_checklist": {"path": str(output_dir / "repair_completion_checklist.md")},
        "verify_commands": {"fast": verify_command},
        "write_policy": {
            "allowed": [str(crate_dir), str(output_dir)],
            "agent_check_output_root": str(output_dir / "agent_checks"),
        },
        "operator_note": args.note,
    }


def build_task(args: argparse.Namespace, context_path: Path) -> str:
    """按 profile 构造后修复任务提示词。"""
    builder = build_generic_module_repair_prompt if args.profile == "generic" else build_module_repair_prompt
    return builder(
        rust_project_root=args.crate_dir,
        cargo_manifest=args.crate_dir / "Cargo.toml",
        cargo_log=args.output_dir / "cargo_check.stderr.log",
        requirements_path="not-shipped",
        dld_path="not-shipped",
        cpp_module_root=None,
        agent_context_path=context_path,
        agent_done_token=DONE_TOKEN,
    )


def run(args: argparse.Namespace) -> int:
    """执行后修复 agent。"""
    args.crate_dir = args.crate_dir.expanduser().resolve()
    args.output_dir = args.output_dir.expanduser().resolve()
    if not (args.crate_dir / "Cargo.toml").is_file():
        raise FileNotFoundError(f"Cargo.toml not found under {args.crate_dir}")
    args.output_dir.mkdir(parents=True, exist_ok=True)
    cargo_result = run_cargo_check(args.crate_dir, args.output_dir)
    context_path = args.output_dir / "agent_context.json"
    context = build_agent_context(args, cargo_result, context_path)
    write_json(context_path, context)
    if cargo_result["compiled"] and not args.semantic_report and not args.unsafe_report and not args.force:
        write_json(args.output_dir / "summary.json", {"status": "already_clean", "cargo_check": cargo_result})
        return 0
    task = build_task(args, context_path)
    client = OpenAICompatibleJsonClient.from_env(log_path=args.output_dir / "llm_calls.jsonl")
    runner = OpenAIRepairRunner(client=client, step_limit=args.step_limit, timeout_sec=args.timeout_sec)
    result = runner.run(
        task=task,
        cwd=args.crate_dir,
        output_dir=args.output_dir,
        name="post_repair_agent",
        allowed_write_paths=(args.output_dir,),
    )
    final_cargo = run_cargo_check(args.crate_dir, args.output_dir / "final")
    write_json(
        args.output_dir / "summary.json",
        {
            "status": "completed" if result.returncode == 0 and final_cargo["compiled"] else "needs_review",
            "initial_cargo_check": cargo_result,
            "final_cargo_check": final_cargo,
            "agent_run": result.to_dict(),
        },
    )
    return 0 if final_cargo["compiled"] else 1


def parse_args() -> argparse.Namespace:
    """解析命令行参数。"""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--crate-dir", type=Path, required=True, help="Existing Rust crate to repair.")
    parser.add_argument("--output-dir", type=Path, required=True, help="Directory for logs and agent context.")
    parser.add_argument("--profile", choices=("generic", "ohos"), default="generic")
    parser.add_argument("--semantic-report", type=Path, default=None, help="Optional semantic audit report to repair.")
    parser.add_argument("--unsafe-report", type=Path, default=None, help="Optional unsafe-refactor audit report to repair.")
    parser.add_argument("--note", default="", help="Extra operator note included in agent_context.json.")
    parser.add_argument("--force", action="store_true", help="Run the repair agent even when cargo check passes.")
    parser.add_argument("--step-limit", type=int, default=80)
    parser.add_argument("--timeout-sec", type=float, default=3600.0)
    return parser.parse_args()


if __name__ == "__main__":
    raise SystemExit(run(parse_args()))
