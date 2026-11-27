#!/usr/bin/env python3
"""论文实验：统计 Rust 翻译项目的整项目编译、warning 和 unsafe 比例。"""

from __future__ import annotations

import argparse
import bisect
import csv
import json
import os
import re
import subprocess
from datetime import datetime
from pathlib import Path
from typing import Any


REPO_ROOT = Path(__file__).resolve().parents[2]
DEFAULT_OUTPUT_DIR = (
    REPO_ROOT
    / "output/paper_experiments/rust_project_quality_metrics"
    / f"quality_metrics_{datetime.now().strftime('%Y%m%d_%H%M%S')}"
)
IGNORED_DIRS = {".git", ".cargo-home", "__pycache__", "target", "cargo_targets"}
IGNORED_GENERATED_DIRS = {".c2r_bindgen_extern", ".c2r_bindgen_fns", "__c2r_generated"}
STRUCTURAL_UNSAFE_LINE_RE = re.compile(r"^(?:unsafe\s*)?[{}\[\](),;]+$")
def write_json(path: Path, payload: Any) -> None:
    """写入稳定 JSON 文件。"""
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(payload, ensure_ascii=False, indent=2, sort_keys=True) + "\n", encoding="utf-8")


def _mask_span(chars: list[str], start: int, end: int) -> None:
    """屏蔽源码片段但保留换行和字符偏移。"""
    for index in range(start, min(end, len(chars))):
        if chars[index] != "\n":
            chars[index] = " "


def _raw_string_end(text: str, start: int) -> int | None:
    """识别 Rust raw string 的结束位置。"""
    index = start
    if text.startswith("br", start):
        index += 2
    elif text.startswith("r", start):
        index += 1
    else:
        return None
    hashes = 0
    while index < len(text) and text[index] == "#":
        hashes += 1
        index += 1
    if index >= len(text) or text[index] != '"':
        return None
    terminator = '"' + ("#" * hashes)
    end = text.find(terminator, index + 1)
    if end < 0:
        return len(text)
    return end + len(terminator)


def _quoted_string_end(text: str, start: int) -> int:
    """识别普通 Rust 字符串的结束位置。"""
    index = start + 1
    while index < len(text):
        if text[index] == "\\":
            index += 2
            continue
        if text[index] == '"':
            return index + 1
        index += 1
    return len(text)


def _mask_comments_and_strings(text: str) -> str:
    """去除注释和字符串对 unsafe/brace 识别的干扰。"""
    chars = list(text)
    index = 0
    while index < len(text):
        raw_end = _raw_string_end(text, index)
        if raw_end is not None:
            _mask_span(chars, index, raw_end)
            index = raw_end
            continue
        if text.startswith('b"', index):
            end = _quoted_string_end(text, index + 1)
            _mask_span(chars, index, end)
            index = end
            continue
        if text[index] == '"':
            end = _quoted_string_end(text, index)
            _mask_span(chars, index, end)
            index = end
            continue
        if text.startswith("//", index):
            end = text.find("\n", index)
            end = len(text) if end < 0 else end
            _mask_span(chars, index, end)
            index = end
            continue
        if text.startswith("/*", index):
            depth = 1
            cursor = index + 2
            while cursor < len(text) and depth:
                if text.startswith("/*", cursor):
                    depth += 1
                    cursor += 2
                elif text.startswith("*/", cursor):
                    depth -= 1
                    cursor += 2
                else:
                    cursor += 1
            _mask_span(chars, index, cursor)
            index = cursor
            continue
        index += 1
    return "".join(chars)


def _line_starts(text: str) -> list[int]:
    """生成行首偏移表。"""
    starts = [0]
    for match in re.finditer("\n", text):
        starts.append(match.end())
    return starts


def _line_no(starts: list[int], offset: int) -> int:
    """把字符偏移转换成 1-based 行号。"""
    return bisect.bisect_right(starts, offset)


def _find_matching_brace(masked: str, open_brace: int) -> int:
    """查找匹配右花括号。"""
    depth = 0
    for index in range(open_brace, len(masked)):
        char = masked[index]
        if char == "{":
            depth += 1
        elif char == "}":
            depth -= 1
            if depth == 0:
                return index
    return open_brace


def _next_body_brace(masked: str, start: int) -> int | None:
    """查找 unsafe item 的函数体或块体左花括号。"""
    brace = masked.find("{", start)
    semi = masked.find(";", start)
    if brace < 0:
        return None
    if semi >= 0 and semi < brace:
        return None
    return brace


def _scope_candidates(masked: str) -> list[tuple[int, str, int]]:
    """提取 unsafe 关键字和对应块体左花括号。"""
    candidates: list[tuple[int, str, int]] = []
    item_patterns = [
        (
            "unsafe_fn",
            re.compile(
                r"(?:^|(?<=[\n;{}]))\s*"
                r"(?:pub(?:\s*\([^)]*\))?\s+)?(?:const\s+)?(?:async\s+)?"
                r"unsafe\s+(?:extern\s+\"[^\"]*\"\s+)?fn\s+[A-Za-z_][A-Za-z0-9_]*\b"
            ),
        ),
        ("unsafe_extern", re.compile(r"\bunsafe\s+extern\s*(?:\"[^\"]*\"\s*)?\{")),
        ("unsafe_impl", re.compile(r"\bunsafe\s+impl\b")),
        ("unsafe_trait", re.compile(r"\bunsafe\s+trait\b")),
    ]
    for kind, pattern in item_patterns:
        for match in pattern.finditer(masked):
            if kind == "unsafe_extern":
                brace = match.end() - 1
            else:
                brace = _next_body_brace(masked, match.end())
            if brace is not None:
                candidates.append((match.start(), kind, brace))
    for match in re.finditer(r"\bunsafe\s*\{", masked):
        candidates.append((match.start(), "unsafe_block", match.end() - 1))
    candidates.sort(key=lambda item: (item[0], item[2], item[1]))
    return candidates


def _iter_rust_files(crate_dir: Path) -> list[Path]:
    """列出需要扫描的 Rust 源文件。"""
    files: list[Path] = []
    for path in sorted(crate_dir.rglob("*.rs")):
        rel = path.relative_to(crate_dir)
        if any(part in IGNORED_DIRS or part in IGNORED_GENERATED_DIRS for part in rel.parts):
            continue
        files.append(path)
    return files


def _count_total_lines(source: str) -> int:
    """统计 Rust 文件物理总行数。"""
    return len(source.splitlines())


def _count_code_lines(masked: str) -> int:
    """统计去注释/字符串后的非空 Rust 代码行。"""
    return sum(1 for line in masked.splitlines() if line.strip())


def _is_metric_code_line(masked_line: str) -> bool:
    """判断一行是否计入 unsafe 率分子。"""
    stripped = masked_line.strip()
    if not stripped:
        return False
    if STRUCTURAL_UNSAFE_LINE_RE.fullmatch(stripped):
        return False
    return True


def analyze_unsafe_scopes(crate_dir: Path) -> dict[str, Any]:
    """按论文 unsafe-scope gate 口径统计 unsafe 比例。"""
    crate_dir = crate_dir.expanduser().resolve()
    if not crate_dir.is_dir():
        raise FileNotFoundError(f"crate directory not found: {crate_dir}")

    total_lines_total = 0
    code_lines_total = 0
    scope_count = 0
    files_summary: list[dict[str, Any]] = []
    unsafe_context_lines_global: set[tuple[str, int]] = set()
    unsafe_keyword_lines_global: set[tuple[str, int]] = set()

    for rust_file in _iter_rust_files(crate_dir):
        rel = rust_file.relative_to(crate_dir).as_posix()
        source = rust_file.read_text(encoding="utf-8", errors="replace")
        masked = _mask_comments_and_strings(source)
        masked_lines = masked.splitlines()
        starts = _line_starts(masked)
        file_total_lines = _count_total_lines(source)
        code_lines = _count_code_lines(masked)
        total_lines_total += file_total_lines
        code_lines_total += code_lines

        file_context_lines: set[int] = set()
        file_keyword_lines = {
            _line_no(starts, match.start())
            for match in re.finditer(r"\bunsafe\b", masked)
            if _is_metric_code_line(masked_lines[_line_no(starts, match.start()) - 1])
        }
        for line in file_keyword_lines:
            unsafe_keyword_lines_global.add((rel, line))

        file_scope_count = 0
        for start, _kind, open_brace in _scope_candidates(masked):
            end = _find_matching_brace(masked, open_brace)
            start_line = _line_no(starts, start)
            end_line = _line_no(starts, end)
            if end_line < start_line:
                end_line = start_line
            metric_scope_lines = {
                line
                for line in range(start_line, end_line + 1)
                if 1 <= line <= len(masked_lines) and _is_metric_code_line(masked_lines[line - 1])
            }
            file_context_lines.update(metric_scope_lines)
            for line in metric_scope_lines:
                unsafe_context_lines_global.add((rel, line))
            scope_count += 1
            file_scope_count += 1

        if file_context_lines or file_keyword_lines:
            file_unsafe_total_lines = file_context_lines | file_keyword_lines
            files_summary.append(
                {
                    "file": rel,
                    "abs_file": str(rust_file.resolve()),
                    "scope_count": file_scope_count,
                    "total_lines": file_total_lines,
                    "code_lines": code_lines,
                    "unsafe_context_lines": len(file_context_lines),
                    "unsafe_keyword_lines": len(file_keyword_lines),
                    "unsafe_total_lines": len(file_unsafe_total_lines),
                    "unsafe_total_ratio": round(len(file_unsafe_total_lines) / file_total_lines, 6)
                    if file_total_lines
                    else 0.0,
                }
            )

    unsafe_total_lines = unsafe_context_lines_global | unsafe_keyword_lines_global
    return {
        "schema_version": "c2r_unsafe_scope_gate_v2_compatible",
        "excluded_generated_dirs": sorted(IGNORED_GENERATED_DIRS),
        "summary": {
            "scope_count": scope_count,
            "file_count": len(_iter_rust_files(crate_dir)),
            "files_with_unsafe_count": len(files_summary),
            "total_lines": total_lines_total,
            "code_lines": code_lines_total,
            "unsafe_context_lines": len(unsafe_context_lines_global),
            "unsafe_keyword_lines": len(unsafe_keyword_lines_global),
            "unsafe_total_lines": len(unsafe_total_lines),
            "unsafe_total_ratio": round(len(unsafe_total_lines) / total_lines_total, 6) if total_lines_total else 0.0,
        },
        "by_file": files_summary,
    }


def parse_warning_diagnostics(stdout: str) -> dict[str, int]:
    """解析 cargo JSON diagnostics 中的 warning/error 数量。"""
    warnings = 0
    clippy_warnings = 0
    rustc_warnings = 0
    errors = 0
    for line in stdout.splitlines():
        line = line.strip()
        if not line:
            continue
        try:
            item = json.loads(line)
        except json.JSONDecodeError:
            continue
        if item.get("reason") != "compiler-message":
            continue
        message = item.get("message") if isinstance(item.get("message"), dict) else {}
        level = message.get("level")
        code_obj = message.get("code") if isinstance(message.get("code"), dict) else {}
        code = str(code_obj.get("code") or "")
        if level == "warning":
            warnings += 1
            if code.startswith("clippy::"):
                clippy_warnings += 1
            else:
                rustc_warnings += 1
        elif level == "error":
            errors += 1
    return {"warnings": warnings, "clippy_warnings": clippy_warnings, "rustc_warnings": rustc_warnings, "errors": errors}


def run_cargo_check(crate_dir: Path, target_dir: Path, timeout: int) -> dict[str, Any]:
    """运行整项目 cargo check 并解析 warning 数量。"""
    if not (crate_dir / "Cargo.toml").is_file():
        return {
            "executed": False,
            "compiled": False,
            "warnings": 0,
            "errors": 0,
            "returncode": None,
            "error": "Cargo.toml not found",
            "stdout_tail": "",
            "stderr_tail": "",
        }
    env = {**os.environ, "CARGO_TARGET_DIR": str(target_dir), "RUST_BACKTRACE": "0"}
    try:
        completed = subprocess.run(
            ["cargo", "check", "--message-format=json"],
            cwd=crate_dir,
            env=env,
            text=True,
            capture_output=True,
            timeout=timeout,
            check=False,
        )
    except subprocess.TimeoutExpired as exc:
        stdout = exc.stdout if isinstance(exc.stdout, str) else ""
        stderr = exc.stderr if isinstance(exc.stderr, str) else ""
        counts = parse_warning_diagnostics(stdout)
        return {
            "executed": True,
            "compiled": False,
            "warnings": counts["warnings"],
            "errors": counts["errors"],
            "returncode": 124,
            "error": f"cargo check timeout after {timeout}s",
            "stdout_tail": stdout[-12000:],
            "stderr_tail": stderr[-12000:],
        }
    counts = parse_warning_diagnostics(completed.stdout)
    return {
        "executed": True,
        "compiled": completed.returncode == 0,
        "warnings": counts["warnings"],
        "errors": counts["errors"],
        "returncode": completed.returncode,
        "error": "" if completed.returncode == 0 else "cargo check failed",
        "stdout_tail": completed.stdout[-12000:],
        "stderr_tail": completed.stderr[-12000:],
    }


def run_cargo_clippy(crate_dir: Path, target_dir: Path, timeout: int) -> dict[str, Any]:
    """按参考脚本口径运行 cargo clippy 并统计 warnings。"""
    if not (crate_dir / "Cargo.toml").is_file():
        return {
            "executed": False,
            "warning_count": 0,
            "rustc_warning_count": 0,
            "warning_count_total": 0,
            "error_count": 0,
            "returncode": None,
            "error": "Cargo.toml not found",
            "stdout_tail": "",
            "stderr_tail": "",
        }
    env = {**os.environ, "CARGO_TARGET_DIR": str(target_dir), "RUST_BACKTRACE": "0"}
    try:
        completed = subprocess.run(
            ["cargo", "clippy", "--message-format=json", "--", "-W", "clippy::all"],
            cwd=crate_dir,
            env=env,
            text=True,
            capture_output=True,
            timeout=timeout,
            check=False,
        )
    except subprocess.TimeoutExpired as exc:
        stdout = exc.stdout if isinstance(exc.stdout, str) else ""
        stderr = exc.stderr if isinstance(exc.stderr, str) else ""
        counts = parse_warning_diagnostics(stdout)
        return {
            "executed": True,
            "warning_count": counts["clippy_warnings"],
            "rustc_warning_count": counts["rustc_warnings"],
            "warning_count_total": counts["warnings"],
            "error_count": counts["errors"],
            "returncode": 124,
            "error": f"cargo clippy timeout after {timeout}s",
            "stdout_tail": stdout[-12000:],
            "stderr_tail": stderr[-12000:],
        }
    counts = parse_warning_diagnostics(completed.stdout)
    return {
        "executed": True,
        "warning_count": counts["clippy_warnings"],
        "rustc_warning_count": counts["rustc_warnings"],
        "warning_count_total": counts["warnings"],
        "error_count": counts["errors"],
        "returncode": completed.returncode,
        "error": "cargo clippy failed" if completed.returncode != 0 and counts["errors"] else "",
        "stdout_tail": completed.stdout[-12000:],
        "stderr_tail": completed.stderr[-12000:],
    }


def _safe_name(value: str) -> str:
    """转换为路径安全名称。"""
    safe = re.sub(r"[^A-Za-z0-9_.-]+", "_", value).strip("._")
    return safe or "crate"


def parse_crate_arg(raw: str) -> tuple[str, Path]:
    """解析 --crate 的 NAME=PATH 或 PATH 格式。"""
    if "=" in raw:
        name, path_text = raw.split("=", 1)
        crate_path = Path(path_text).expanduser()
        return name.strip() or crate_path.name, crate_path
    crate_path = Path(raw).expanduser()
    name = crate_path.parent.name if crate_path.name == "Cargo.toml" else crate_path.name
    return name, crate_path


def normalize_crate_dir(path: Path) -> Path:
    """把 Cargo.toml 或目录统一为 crate 根目录。"""
    path = path.resolve()
    if path.is_file() and path.name == "Cargo.toml":
        return path.parent
    return path


def collect_project_metrics(name: str, crate_dir: Path, output_dir: Path, timeout: int) -> dict[str, Any]:
    """收集单个 Rust project 的质量指标。"""
    crate_dir = normalize_crate_dir(crate_dir)
    output_dir = output_dir.resolve()
    target_dir = output_dir / "cargo_targets" / _safe_name(name)
    cargo_check = run_cargo_check(crate_dir, target_dir / "check", timeout)
    cargo_clippy = run_cargo_clippy(crate_dir, target_dir / "clippy", timeout)
    unsafe_analysis = analyze_unsafe_scopes(crate_dir) if crate_dir.is_dir() else {
        "schema_version": "c2r_unsafe_scope_gate_v2_compatible",
        "summary": {
            "scope_count": 0,
            "file_count": 0,
            "files_with_unsafe_count": 0,
            "total_lines": 0,
            "code_lines": 0,
            "unsafe_context_lines": 0,
            "unsafe_keyword_lines": 0,
            "unsafe_total_lines": 0,
            "unsafe_total_ratio": 0.0,
        },
        "by_file": [],
    }
    unsafe_summary = unsafe_analysis["summary"]
    return {
        "name": name,
        "crate_dir": str(crate_dir),
        "compiled": bool(cargo_check["compiled"]),
        "warnings": int(cargo_clippy["warning_count_total"]),
        "cargo_check": cargo_check,
        "cargo_clippy": cargo_clippy,
        "unsafe_total_lines": int(unsafe_summary["unsafe_total_lines"]),
        "unsafe_total_ratio": float(unsafe_summary["unsafe_total_ratio"]),
        "unsafe_analysis": unsafe_analysis,
    }


def aggregate_metrics(projects: list[dict[str, Any]]) -> dict[str, Any]:
    """汇总多个项目的指标。"""
    total = len(projects)
    compiled = sum(1 for item in projects if item.get("compiled"))
    warning_total = sum(int(item.get("warnings") or 0) for item in projects)
    total_lines = sum(int(item.get("unsafe_analysis", {}).get("summary", {}).get("total_lines") or 0) for item in projects)
    unsafe_lines = sum(int(item.get("unsafe_total_lines") or 0) for item in projects)
    return {
        "projects_total": total,
        "compiled_projects": compiled,
        "compile_rate": compiled / total if total else 0.0,
        "warnings_total": warning_total,
        "unsafe_total_lines": unsafe_lines,
        "total_lines": total_lines,
        "unsafe_total_ratio": round(unsafe_lines / total_lines, 6) if total_lines else 0.0,
    }


def write_csv(path: Path, projects: list[dict[str, Any]]) -> None:
    """写出项目级 CSV 指标。"""
    path.parent.mkdir(parents=True, exist_ok=True)
    fieldnames = [
        "name",
        "crate_dir",
        "compiled",
        "warnings",
        "unsafe_total_lines",
        "total_lines",
        "unsafe_total_ratio",
    ]
    with path.open("w", encoding="utf-8", newline="") as handle:
        writer = csv.DictWriter(handle, fieldnames=fieldnames)
        writer.writeheader()
        for item in projects:
            unsafe_summary = item.get("unsafe_analysis", {}).get("summary", {})
            writer.writerow(
                {
                    "name": item.get("name", ""),
                    "crate_dir": item.get("crate_dir", ""),
                    "compiled": item.get("compiled", False),
                    "warnings": item.get("warnings", 0),
                    "unsafe_total_lines": item.get("unsafe_total_lines", 0),
                    "total_lines": unsafe_summary.get("total_lines", 0),
                    "unsafe_total_ratio": item.get("unsafe_total_ratio", 0.0),
                }
            )


def collect_metrics(crate_args: list[str], output_dir: Path, timeout: int) -> dict[str, Any]:
    """收集并写出所有项目指标。"""
    output_dir = output_dir.resolve()
    output_dir.mkdir(parents=True, exist_ok=True)
    projects = [
        collect_project_metrics(name, crate_dir, output_dir, timeout)
        for name, crate_dir in (parse_crate_arg(raw) for raw in crate_args)
    ]
    payload = {
        "generated_at": datetime.now().isoformat(timespec="seconds"),
        "projects": projects,
        "aggregate": aggregate_metrics(projects),
    }
    write_json(output_dir / "summary.json", payload)
    write_csv(output_dir / "summary.csv", projects)
    return payload


def main() -> int:
    """命令行入口。"""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--crate", action="append", required=True, help="Rust crate path, or NAME=PATH")
    parser.add_argument("--out", type=Path, default=DEFAULT_OUTPUT_DIR, help="Output directory")
    parser.add_argument("--timeout", type=int, default=600, help="cargo check timeout in seconds")
    args = parser.parse_args()
    payload = collect_metrics(args.crate, args.out, args.timeout)
    print(json.dumps({"output_dir": str(args.out), "aggregate": payload["aggregate"]}, ensure_ascii=False, indent=2))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
