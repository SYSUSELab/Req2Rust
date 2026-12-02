"""提供 Rust unsafe 重构审计 gate 的扫描、提示词和 ledger 校验。"""

from __future__ import annotations

import bisect
import hashlib
import json
import re
from pathlib import Path
from typing import Any

from framework.agentic_codegen.prompts import STRICT_TEST_ISOLATION


UNSAFE_REFACTOR_AUDIT_GATE = "unsafe_refactor_audit"
UNSAFE_SCOPE_GATE = "unsafe_scope"
ABI_REFACTOR_INVENTORY = "abi_refactor_inventory"
RUST_NATIVE_REFACTOR_TASK = "rust_native_refactor_task"
IGNORED_DIRS = {".git", ".cargo-home", "__pycache__", "target"}
IGNORED_GENERATED_DIRS = {".c2r_bindgen_extern", ".c2r_bindgen_fns", "__c2r_generated"}
UNSAFE_REFACTOR_AUDIT_CHUNK_TARGET_SCOPES = 240
UNSAFE_REFACTOR_AUDIT_CHUNK_MAX_SCOPES = 420
RUST_FN_PATTERN = re.compile(
    r"(?m)^(?P<attrs>(?:\s*#\[[^\n]*\]\s*\n)*)\s*"
    r"(?P<vis>pub(?:\([^)]*\))?\s+)?"
    r"(?P<unsafe>unsafe\s+)?"
    r"(?P<extern>extern\s+(?:\"[^\"]+\"|\s+)?\s*)?"
    r"fn\s+(?P<name>[A-Za-z_][A-Za-z0-9_]*)\s*\("
)


def _normalize_project_profile(project_profile: str | None) -> str:
    """规范化项目 profile，默认保持 OHOS 行为。"""
    return "generic" if str(project_profile or "").strip() == "generic" else "ohos"


def _rust_native_refactor_policy(project_profile: str) -> dict[str, list[str]]:
    """返回 unsafe/native 重构审计使用的 profile 策略。"""
    profile = _normalize_project_profile(project_profile)
    if profile == "generic":
        return {
            "preserve": [
                "独立 Rust 项目的可观察行为：算法结果、返回值、资源生命周期、回调和副作用",
                "带 no_mangle/export_name 的真实导出符号，以及有证据的 callback/function-pointer/resource 合约",
            ],
            "may_rewrite": [
                "仅来自翻译对象自身的普通 extern C/raw-pointer 入口形状",
                "只作为语义证据的 C++ 生产入口形状和原 C++ 函数签名",
                "private/internal 数据结构、helper、状态表示和 safe core control flow",
            ],
            "goal": [
                "语义允许时目标是 raw unsafe=0 或接近 0。",
                "优先使用 safe Rust API/safe core；只有有证据的 FFI、callback、raw pointer 或 layout 操作才保留 unsafe。",
            ],
        }
    return {
        "preserve": [
            "public ABI, exported symbols, and extern calling conventions",
            "public repr(C) type layouts observed by external callers",
            "return codes, out-params, callbacks, locks, resources, and side effects",
        ],
        "may_rewrite": [
            "private/internal data structures and helper functions",
            "private state representation and safe core control flow",
        ],
        "goal": [
            "语义允许时目标是 raw unsafe=0 或接近 0。",
            "必须保持 public ABI 时优先使用 thin ABI thunk + private safe core。",
        ],
    }


def _write_json(path: Path, payload: Any) -> None:
    """写入稳定 JSON。"""
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(payload, ensure_ascii=False, indent=2, sort_keys=True) + "\n", encoding="utf-8")


def _read_json_object(path: Path) -> dict[str, Any]:
    """读取 JSON object，失败时返回空对象。"""
    try:
        payload = json.loads(path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError):
        return {}
    return payload if isinstance(payload, dict) else {}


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
    return len(text) if end < 0 else end + len(terminator)


def _quoted_string_end(text: str, start: int) -> int:
    """识别普通字符串结束位置。"""
    index = start + 1
    while index < len(text):
        if text[index] == "\\":
            index += 2
            continue
        if text[index] == '"':
            return index + 1
        index += 1
    return len(text)


def mask_comments_and_strings(text: str) -> str:
    """去掉注释和字符串内容对 unsafe/函数扫描的干扰。"""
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
    """把字符偏移转换为 1-based 行号。"""
    return bisect.bisect_right(starts, offset)


def _iter_rust_files(crate_dir: Path) -> list[Path]:
    """列出参与 unsafe 审计的 Rust 源文件。"""
    files: list[Path] = []
    for path in sorted(crate_dir.rglob("*.rs")):
        rel = path.relative_to(crate_dir)
        if any(part in IGNORED_DIRS or part in IGNORED_GENERATED_DIRS for part in rel.parts):
            continue
        files.append(path)
    return files


def rust_source_fingerprint(crate_dir: Path) -> str:
    """生成当前 Rust 源文件整体指纹。"""
    crate_dir = crate_dir.expanduser().resolve()
    entries: list[dict[str, str]] = []
    for path in _iter_rust_files(crate_dir):
        entries.append(
            {
                "path": path.relative_to(crate_dir).as_posix(),
                "sha256": hashlib.sha256(path.read_bytes()).hexdigest(),
            }
        )
    raw = json.dumps(entries, ensure_ascii=False, sort_keys=True, separators=(",", ":")).encode("utf-8")
    return hashlib.sha256(raw).hexdigest()


def _find_matching_brace(masked: str, open_brace: int) -> int:
    """在已屏蔽源码中查找匹配右花括号。"""
    depth = 0
    for index in range(open_brace, len(masked)):
        if masked[index] == "{":
            depth += 1
        elif masked[index] == "}":
            depth -= 1
            if depth == 0:
                return index
    return open_brace


def _next_body_brace(masked: str, start: int) -> int | None:
    """查找 unsafe item 的主体左花括号。"""
    brace = masked.find("{", start)
    semi = masked.find(";", start)
    if brace < 0 or (semi >= 0 and semi < brace):
        return None
    return brace


def _scope_candidates(masked: str) -> list[tuple[int, str, int]]:
    """提取 unsafe 关键字和对应块体左花括号。"""
    candidates: list[tuple[int, str, int]] = []
    for kind, pattern in (
        ("unsafe_fn", re.compile(r"\bunsafe\s+fn\b")),
        ("unsafe_extern", re.compile(r"\bunsafe\s+extern\b")),
        ("unsafe_impl", re.compile(r"\bunsafe\s+impl\b")),
        ("unsafe_trait", re.compile(r"\bunsafe\s+trait\b")),
    ):
        for match in pattern.finditer(masked):
            brace = _next_body_brace(masked, match.end())
            if brace is not None:
                candidates.append((match.start(), kind, brace))
    for match in re.finditer(r"\bunsafe\s*\{", masked):
        candidates.append((match.start(), "unsafe_block", match.end() - 1))
    candidates.sort(key=lambda item: (item[0], item[2], item[1]))
    return candidates


def _nearest_function(masked_prefix: str) -> str:
    """查找 unsafe 作用域前最近的函数名。"""
    name = ""
    for match in re.finditer(
        r"\b(?:pub(?:\s*\([^)]*\))?\s+)?(?:const\s+)?(?:async\s+)?(?:unsafe\s+)?"
        r"(?:extern\s+(?:\"[^\"]*\"\s+)?)?fn\s+([A-Za-z_][A-Za-z0-9_]*)\b",
        masked_prefix,
    ):
        name = match.group(1)
    return name


def _count_code_lines(masked: str) -> int:
    """统计去掉注释/字符串后的非空代码行。"""
    return sum(1 for line in masked.splitlines() if line.strip())


def _evidence_counts(masked_segment: str) -> dict[str, int]:
    """生成 unsafe 范围的轻量证据计数。"""
    patterns = {
        "raw_pointer_type": r"\*\s*(?:const|mut)\b",
        "raw_pointer_deref": r"(?<![\w:])\*\s*(?:[A-Za-z_][A-Za-z0-9_]*|\()",
        "ffi_or_libc": r"\b(?:libc::|extern\b|CStr::|CString::)",
        "mutable_global": r"\bstatic\s+mut\b|addr_of_mut!",
        "layout_or_raw_slice": r"\b(?:transmute|zeroed|MaybeUninit|from_raw_parts|from_ptr|cast::<)\b",
        "callback": r"\b(?:callback|Callback|fn_ptr)\b",
    }
    return {name: len(re.findall(pattern, masked_segment)) for name, pattern in patterns.items()}


def analyze_unsafe_scopes(crate_dir: Path) -> dict[str, Any]:
    """分析 Rust crate 中所有 unsafe 作用域。"""
    crate_dir = crate_dir.expanduser().resolve()
    if not crate_dir.is_dir():
        raise FileNotFoundError(f"crate directory not found: {crate_dir}")
    scopes: list[dict[str, Any]] = []
    by_file: list[dict[str, Any]] = []
    code_lines_total = 0
    unsafe_context_lines_global: set[tuple[str, int]] = set()
    unsafe_keyword_lines_global: set[tuple[str, int]] = set()
    rust_files = _iter_rust_files(crate_dir)
    for rust_file in rust_files:
        rel = rust_file.relative_to(crate_dir).as_posix()
        source = rust_file.read_text(encoding="utf-8", errors="replace")
        masked = mask_comments_and_strings(source)
        starts = _line_starts(masked)
        code_lines = _count_code_lines(masked)
        code_lines_total += code_lines
        file_context_lines: set[int] = set()
        file_keyword_lines = {_line_no(starts, match.start()) for match in re.finditer(r"\bunsafe\b", masked)}
        for line in file_keyword_lines:
            unsafe_keyword_lines_global.add((rel, line))
        for start, kind, open_brace in _scope_candidates(masked):
            end = _find_matching_brace(masked, open_brace)
            start_line = _line_no(starts, start)
            end_line = max(start_line, _line_no(starts, end))
            scope_lines = set(range(start_line, end_line + 1))
            file_context_lines.update(scope_lines)
            for line in scope_lines:
                unsafe_context_lines_global.add((rel, line))
            segment = masked[start : end + 1]
            scopes.append(
                {
                    "id": f"U{len(scopes) + 1:04d}",
                    "kind": kind,
                    "file": rel,
                    "abs_file": str(rust_file.resolve()),
                    "function": _nearest_function(masked[:start]),
                    "start_line": start_line,
                    "end_line": end_line,
                    "scope_lines": len(scope_lines),
                    "unsafe_keyword_lines": sorted(line for line in file_keyword_lines if start_line <= line <= end_line),
                    "evidence_counts": _evidence_counts(segment),
                }
            )
        if file_context_lines or file_keyword_lines:
            total_lines = file_context_lines | file_keyword_lines
            by_file.append(
                {
                    "file": rel,
                    "abs_file": str(rust_file.resolve()),
                    "scope_count": sum(1 for scope in scopes if scope["file"] == rel),
                    "code_lines": code_lines,
                    "unsafe_context_lines": len(file_context_lines),
                    "unsafe_keyword_lines": len(file_keyword_lines),
                    "unsafe_total_lines": len(total_lines),
                    "unsafe_total_ratio": round(len(total_lines) / code_lines, 6) if code_lines else 0.0,
                }
            )
    unsafe_total_lines = unsafe_context_lines_global | unsafe_keyword_lines_global
    return {
        "schema_version": "c2r_unsafe_scope_gate_v1",
        "gate": UNSAFE_SCOPE_GATE,
        "mode": "informational",
        "status": "available",
        "passed": True,
        "crate_dir": str(crate_dir),
        "source_fingerprint_sha256": rust_source_fingerprint(crate_dir),
        "excluded_generated_dirs": sorted(IGNORED_GENERATED_DIRS),
        "summary": {
            "scope_count": len(scopes),
            "file_count": len(rust_files),
            "files_with_unsafe_count": len(by_file),
            "code_lines": code_lines_total,
            "unsafe_context_lines": len(unsafe_context_lines_global),
            "unsafe_keyword_lines": len(unsafe_keyword_lines_global),
            "unsafe_total_lines": len(unsafe_total_lines),
            "unsafe_total_ratio": round(len(unsafe_total_lines) / code_lines_total, 6) if code_lines_total else 0.0,
        },
        "by_file": by_file,
        "scopes": scopes,
    }


def _escape_md(value: Any) -> str:
    """转义 Markdown 表格字段。"""
    return str(value).replace("|", "\\|").replace("\n", " ")


def _compact_evidence(counts: Any) -> str:
    """压缩 unsafe 证据计数。"""
    if not isinstance(counts, dict):
        return "-"
    parts = [f"{key}={value}" for key, value in counts.items() if value]
    return ", ".join(parts) if parts else "-"


def render_unsafe_scope_markdown(report: dict[str, Any]) -> str:
    """渲染 unsafe scope 索引 Markdown。"""
    summary = report.get("summary") if isinstance(report.get("summary"), dict) else {}
    lines = [
        "# Unsafe Scope Gate",
        "",
        "mode: informational; repair decisions are made by unsafe_refactor_audit.",
        "",
        "## Summary",
        f"- crate_dir: {report.get('crate_dir', '')}",
        f"- source_fingerprint_sha256: {report.get('source_fingerprint_sha256', '')}",
        f"- scope_count: {summary.get('scope_count', 0)}",
        f"- unsafe_total_lines: {summary.get('unsafe_total_lines', 0)} / {summary.get('code_lines', 0)}",
        f"- unsafe_total_ratio: {summary.get('unsafe_total_ratio', 0)}",
        "",
        "## Files",
        "| file | scopes | unsafe_total_lines | code_lines | ratio | abs_file |",
        "|---|---:|---:|---:|---:|---|",
    ]
    for item in report.get("by_file", []) if isinstance(report.get("by_file"), list) else []:
        if isinstance(item, dict):
            lines.append(
                "| "
                + " | ".join(
                    [
                        _escape_md(item.get("file", "")),
                        str(item.get("scope_count", 0)),
                        str(item.get("unsafe_total_lines", 0)),
                        str(item.get("code_lines", 0)),
                        str(item.get("unsafe_total_ratio", 0)),
                        _escape_md(item.get("abs_file", "")),
                    ]
                )
                + " |"
            )
    lines.extend(["", "## Unsafe Scope Index", "| id | kind | location | function | lines | evidence |", "|---|---|---|---|---:|---|"])
    for item in report.get("scopes", []) if isinstance(report.get("scopes"), list) else []:
        if not isinstance(item, dict):
            continue
        location = f"{item.get('file', '')}:{item.get('start_line', '')}-{item.get('end_line', '')}"
        lines.append(
            "| "
            + " | ".join(
                [
                    _escape_md(item.get("id", "")),
                    _escape_md(item.get("kind", "")),
                    _escape_md(location),
                    _escape_md(item.get("function", "") or "-"),
                    str(item.get("scope_lines", 0)),
                    _escape_md(_compact_evidence(item.get("evidence_counts"))),
                ]
            )
            + " |"
        )
    lines.append("")
    return "\n".join(lines)


def run_unsafe_scope_gate(crate_dir: Path, output_json: Path, output_md: Path) -> dict[str, Any]:
    """运行 unsafe scope 信息 gate 并写盘。"""
    report = analyze_unsafe_scopes(crate_dir)
    _write_json(output_json, report)
    output_md.parent.mkdir(parents=True, exist_ok=True)
    output_md.write_text(render_unsafe_scope_markdown(report), encoding="utf-8")
    return {
        "gate": UNSAFE_SCOPE_GATE,
        "mode": "informational",
        "status": "available",
        "passed": True,
        "returncode": 0,
        "json_path": str(output_json.resolve()),
        "markdown_path": str(output_md.resolve()),
        "summary": report.get("summary", {}),
        "source_fingerprint_sha256": report.get("source_fingerprint_sha256", ""),
    }


def analyze_abi_refactor_inventory(crate_dir: Path, project_profile: str = "ohos") -> dict[str, Any]:
    """生成保守 ABI/native 重构候选清单。"""
    profile = _normalize_project_profile(project_profile)
    crate_dir = crate_dir.expanduser().resolve()
    functions: list[dict[str, Any]] = []
    placeholder_hits: list[dict[str, Any]] = []
    placeholder_re = re.compile(r"(?i)\b(unimplemented!|todo!|panic!|placeholder|stub|dummy|no-?op|assume success|not implemented)\b")
    for rust_file in _iter_rust_files(crate_dir):
        rel = rust_file.relative_to(crate_dir).as_posix()
        text = rust_file.read_text(encoding="utf-8", errors="replace")
        masked = mask_comments_and_strings(text)
        starts = _line_starts(text)
        for match in RUST_FN_PATTERN.finditer(masked):
            attrs = match.group("attrs") or ""
            original_decl = text[match.start() : min(len(text), match.end() + 80)]
            extern_c = bool(re.search(r'\bextern\s+"C"', original_decl))
            no_mangle = bool(re.search(r"no_mangle|export_name", attrs))
            is_pub = bool(match.group("vis"))
            unsafe_fn = bool(match.group("unsafe"))
            reasons: list[str] = []
            if no_mangle or (profile == "ohos" and extern_c):
                decision = "keep_c_abi"
                reasons.append("exported/extern ABI boundary" if profile == "ohos" else "exported symbol boundary")
            elif profile == "generic" and extern_c:
                decision = "rust_internal_candidate"
                reasons.append("generic profile: extern C shape is source semantics evidence, not a required translated-project ABI")
            elif unsafe_fn:
                decision = "extern_thunk_to_safe_core"
                reasons.append("unsafe fn may contain safe core extractable from ABI boundary")
            elif is_pub:
                decision = "review_required"
                reasons.append("public Rust function")
            else:
                decision = "rust_internal_candidate"
                reasons.append("private/internal candidate")
            functions.append(
                {
                    "name": match.group("name"),
                    "rust_file": rel,
                    "abs_file": str(rust_file.resolve()),
                    "rust_line": _line_no(starts, match.start()),
                    "is_pub": is_pub,
                    "is_extern_c": extern_c,
                    "is_unsafe_fn": unsafe_fn,
                    "no_mangle": no_mangle,
                    "decision": decision,
                    "recommended_action": "preserve public ABI; extract private safe core when unsafe body is broader than required",
                    "reasons": reasons,
                }
            )
        for match in placeholder_re.finditer(text):
            placeholder_hits.append(
                {
                    "file": rel,
                    "abs_file": str(rust_file.resolve()),
                    "line": _line_no(starts, match.start()),
                    "detail": match.group(0),
                }
            )
    by_decision: dict[str, int] = {}
    for item in functions:
        decision = str(item.get("decision", ""))
        by_decision[decision] = by_decision.get(decision, 0) + 1
    return {
        "schema_version": "c2r_abi_refactor_inventory_v1",
        "gate": ABI_REFACTOR_INVENTORY,
        "mode": "informational",
        "project_profile": profile,
        "crate_dir": str(crate_dir),
        "source_fingerprint_sha256": rust_source_fingerprint(crate_dir),
        "summary": {
            "function_count": len(functions),
            "by_decision": by_decision,
            "placeholder_hit_count": len(placeholder_hits),
            "project_profile": profile,
        },
        "policy": _rust_native_refactor_policy(profile),
        "functions": functions,
        "placeholder_hits": placeholder_hits,
    }


def render_abi_inventory_markdown(report: dict[str, Any]) -> str:
    """渲染 ABI/native 候选清单 Markdown。"""
    summary = report.get("summary") if isinstance(report.get("summary"), dict) else {}
    profile = _normalize_project_profile(str(report.get("project_profile") or summary.get("project_profile") or "ohos"))
    policy = report.get("policy") if isinstance(report.get("policy"), dict) else _rust_native_refactor_policy(profile)
    lines = [
        "# ABI Refactor Inventory",
        "",
        f"- project_profile: {profile}",
        f"- function_count: {summary.get('function_count', 0)}",
        f"- placeholder_hit_count: {summary.get('placeholder_hit_count', 0)}",
        f"- source_fingerprint_sha256: {report.get('source_fingerprint_sha256', '')}",
        "",
        "## Rust-native Refactor Policy",
        "",
        *[f"- preserve: {item}" for item in policy.get("preserve", []) if str(item).strip()],
        *[f"- may_rewrite: {item}" for item in policy.get("may_rewrite", []) if str(item).strip()],
        *[f"- goal: {item}" for item in policy.get("goal", []) if str(item).strip()],
        "",
        "## Functions",
        "| file | line | name | decision | pub | extern_c | unsafe_fn | no_mangle | reasons |",
        "|---|---:|---|---|---:|---:|---:|---:|---|",
    ]
    for item in report.get("functions", []) if isinstance(report.get("functions"), list) else []:
        if not isinstance(item, dict):
            continue
        reasons = ", ".join(str(value) for value in item.get("reasons", []) if str(value).strip()) if isinstance(item.get("reasons"), list) else ""
        lines.append(
            "| "
            + " | ".join(
                [
                    _escape_md(item.get("rust_file", "")),
                    str(item.get("rust_line", 0)),
                    _escape_md(item.get("name", "")),
                    _escape_md(item.get("decision", "")),
                    str(bool(item.get("is_pub"))),
                    str(bool(item.get("is_extern_c"))),
                    str(bool(item.get("is_unsafe_fn"))),
                    str(bool(item.get("no_mangle"))),
                    _escape_md(reasons),
                ]
            )
            + " |"
        )
    if report.get("placeholder_hits"):
        lines.extend(["", "## Placeholder Hits", "| file | line | detail |", "|---|---:|---|"])
        for item in report.get("placeholder_hits", []) if isinstance(report.get("placeholder_hits"), list) else []:
            if isinstance(item, dict):
                lines.append(f"| {_escape_md(item.get('file', ''))} | {item.get('line', 0)} | {_escape_md(item.get('detail', ''))} |")
    lines.append("")
    return "\n".join(lines)


def run_abi_refactor_inventory(crate_dir: Path, output_json: Path, output_md: Path, project_profile: str = "ohos") -> dict[str, Any]:
    """运行 ABI/native 候选扫描并写盘。"""
    report = analyze_abi_refactor_inventory(crate_dir, project_profile=project_profile)
    _write_json(output_json, report)
    output_md.parent.mkdir(parents=True, exist_ok=True)
    output_md.write_text(render_abi_inventory_markdown(report), encoding="utf-8")
    return {
        "gate": ABI_REFACTOR_INVENTORY,
        "mode": "informational",
        "status": "available",
        "passed": True,
        "returncode": 0,
        "json_path": str(output_json.resolve()),
        "markdown_path": str(output_md.resolve()),
        "summary": report.get("summary", {}),
        "source_fingerprint_sha256": report.get("source_fingerprint_sha256", ""),
    }


def write_rust_native_refactor_task(
    *,
    crate_dir: Path,
    unsafe_json: Path,
    unsafe_md: Path,
    abi_json: Path,
    abi_md: Path,
    task_json: Path,
    project_profile: str = "ohos",
) -> dict[str, Any]:
    """生成供 unsafe auditor 定位的 Rust-native 重构任务索引。"""
    profile = _normalize_project_profile(project_profile)
    unsafe_payload = run_unsafe_scope_gate(crate_dir, unsafe_json, unsafe_md)
    abi_payload = run_abi_refactor_inventory(crate_dir, abi_json, abi_md, project_profile=profile)
    unsafe_report = _read_json_object(unsafe_json)
    abi_report = _read_json_object(abi_json)
    scopes = unsafe_report.get("scopes") if isinstance(unsafe_report.get("scopes"), list) else []
    functions = abi_report.get("functions") if isinstance(abi_report.get("functions"), list) else []
    functions_by_file: dict[str, list[dict[str, Any]]] = {}
    for item in functions:
        if not isinstance(item, dict):
            continue
        rel = str(item.get("rust_file") or "").strip()
        if rel:
            functions_by_file.setdefault(rel, []).append(item)
    items: list[dict[str, Any]] = []
    for file_item in unsafe_report.get("by_file", []) if isinstance(unsafe_report.get("by_file"), list) else []:
        if not isinstance(file_item, dict):
            continue
        rel = str(file_item.get("file") or "").strip()
        file_scopes = [scope for scope in scopes if isinstance(scope, dict) and str(scope.get("file") or "") == rel]
        file_scopes.sort(key=lambda item: int(item.get("scope_lines") or 0), reverse=True)
        items.append(
            {
                "id": f"F{len(items) + 1:04d}",
                "kind": "rust_native_unsafe_file_review",
                "file": rel,
                "abs_file": file_item.get("abs_file", ""),
                "unsafe_metrics": {
                    "scope_count": file_item.get("scope_count", 0),
                    "unsafe_total_lines": file_item.get("unsafe_total_lines", 0),
                    "unsafe_total_ratio": file_item.get("unsafe_total_ratio", 0),
                    "code_lines": file_item.get("code_lines", 0),
                },
                "largest_scopes": file_scopes[:12],
                "abi_candidates": functions_by_file.get(rel, [])[:16],
            }
        )
    payload = {
        "schema_version": "c2r_rust_native_refactor_task_v1",
        "gate": RUST_NATIVE_REFACTOR_TASK,
        "mode": "required_after_semantic_acceptance",
        "project_profile": profile,
        "project_root": str(crate_dir.expanduser().resolve()),
        "source_fingerprint_sha256": rust_source_fingerprint(crate_dir),
        "unsafe_scope_json_path": str(unsafe_json.resolve()),
        "unsafe_scope_markdown_path": str(unsafe_md.resolve()),
        "abi_inventory_json_path": str(abi_json.resolve()),
        "abi_inventory_markdown_path": str(abi_md.resolve()),
        "summary": {
            "item_count": len(items),
            "unsafe_scope": unsafe_report.get("summary", {}),
            "abi_refactor": abi_report.get("summary", {}),
        },
        "policy": _rust_native_refactor_policy(profile),
        "instructions": (
            [
                "unsafe auditor 读取本文件、unsafe scope 和 ABI inventory 后决定哪些 unsafe 可降低。",
                "当前是 generic 独立 C++ 项目翻译；原 C++ 生产入口形状用于确认语义，Rust 接口可采用等价的原生表示。",
                "优先改成 safe Rust API/safe core，目标 raw unsafe=0 或接近 0；只有真实外部 FFI、callback/function pointer、资源生命周期或 FFI layout 证据存在时才保留最小 unsafe。",
                "不要把大 unsafe block 整体判 hard_required；必须定位到最小 unsafe 表达式或说明为何无法拆分。",
            ]
            if profile == "generic"
            else [
                "unsafe auditor 读取本文件、unsafe scope 和 ABI inventory 后决定哪些 unsafe 可降低。",
                "只对保持 public observable semantics、public ABI、extern calling convention、repr(C) layout 和资源/回调副作用不变的修改提出 open item。",
                "不要把大 unsafe block 整体判 hard_required；必须定位到最小 unsafe 表达式或说明为何无法拆分。",
            ]
        ),
        "items": items,
    }
    _write_json(task_json, payload)
    return {
        "task_json_path": str(task_json.resolve()),
        "unsafe_scope_payload": unsafe_payload,
        "abi_inventory_payload": abi_payload,
        "summary": payload["summary"],
        "item_count": len(items),
    }


def unsafe_refactor_open_items(ledger: dict[str, Any]) -> list[dict[str, Any]]:
    """提取 auditor 交给 repair agent 的 open reducible items。"""
    result: list[dict[str, Any]] = []
    seen: set[str] = set()
    explicit = ledger.get("open_reducible_items")
    if isinstance(explicit, list):
        for item in explicit:
            if not isinstance(item, dict):
                continue
            key = str(item.get("id", "")).strip() or json.dumps(item, ensure_ascii=False, sort_keys=True)
            if key not in seen:
                result.append(dict(item))
                seen.add(key)
    items = ledger.get("items")
    if isinstance(items, list):
        for item in items:
            if not isinstance(item, dict):
                continue
            status = str(item.get("status", "")).strip()
            classification = str(item.get("classification", "")).strip()
            if status in {"open", "needs_repair"} and classification in {"reducible", "partially_reducible", "risky_reducible"}:
                key = str(item.get("id", "")).strip() or json.dumps(item, ensure_ascii=False, sort_keys=True)
                if key not in seen:
                    result.append(dict(item))
                    seen.add(key)
    return result


def unsafe_refactor_open_item_diagnostics(open_items: list[dict[str, Any]]) -> list[str]:
    """校验 open reducible item 是否包含 repair agent 可执行字段。"""
    diagnostics: list[str] = []
    required_text_fields = ("id", "file", "span", "problem", "repair_instruction")
    required_list_fields = ("must_preserve", "evidence")
    for index, item in enumerate(open_items, start=1):
        item_id = str(item.get("id", "")).strip() or f"<open_item_{index}>"
        for field in required_text_fields:
            if not str(item.get(field, "")).strip():
                diagnostics.append(f"unsafe refactor open item {item_id} missing required field: {field}")
        for field in required_list_fields:
            value = item.get(field)
            if not (isinstance(value, list) and any(str(entry).strip() for entry in value)):
                diagnostics.append(f"unsafe refactor open item {item_id} missing required non-empty list field: {field}")
    return diagnostics


def write_unsafe_refactor_chunk_plan(
    *,
    task_json: Path,
    unsafe_json: Path,
    abi_json: Path,
    output_dir: Path,
    target_scopes: int = UNSAFE_REFACTOR_AUDIT_CHUNK_TARGET_SCOPES,
    max_scopes: int = UNSAFE_REFACTOR_AUDIT_CHUNK_MAX_SCOPES,
) -> dict[str, Any]:
    """把 unsafe 审计输入按文件/范围切成可并行审计的小任务。"""
    task = _read_json_object(task_json)
    unsafe_report = _read_json_object(unsafe_json)
    abi_report = _read_json_object(abi_json)
    scopes = [item for item in unsafe_report.get("scopes", []) if isinstance(item, dict)]
    scopes.sort(key=lambda item: (str(item.get("file") or ""), int(item.get("start_line") or 0), str(item.get("id") or "")))
    functions_by_file: dict[str, list[dict[str, Any]]] = {}
    for item in abi_report.get("functions", []) if isinstance(abi_report.get("functions"), list) else []:
        if isinstance(item, dict):
            rel = str(item.get("rust_file") or "").strip()
            if rel:
                functions_by_file.setdefault(rel, []).append(item)

    target = max(1, int(target_scopes))
    maximum = max(target, int(max_scopes))
    chunks: list[dict[str, Any]] = []
    current: list[dict[str, Any]] = []
    current_file = ""

    def flush() -> None:
        if not current:
            return
        chunk_id = f"unsafe_chunk_{len(chunks) + 1:04d}"
        files = sorted({str(item.get("file") or "") for item in current if str(item.get("file") or "").strip()})
        chunk_path = output_dir / "chunks" / f"{chunk_id}.task.json"
        ledger_path = output_dir / "chunks" / f"{chunk_id}.ledger.json"
        report_path = output_dir / "chunks" / f"{chunk_id}.report.md"
        chunk_payload = {
            "schema_version": "c2r_unsafe_refactor_chunk_task_v1",
            "chunk_id": chunk_id,
            "project_profile": task.get("project_profile", "ohos"),
            "project_root": task.get("project_root", ""),
            "source_fingerprint_sha256": task.get("source_fingerprint_sha256", ""),
            "policy": task.get("policy", {}),
            "instructions": task.get("instructions", []),
            "summary": {
                "scope_count": len(current),
                "files": files,
                "unsafe_scope": unsafe_report.get("summary", {}),
                "abi_refactor": abi_report.get("summary", {}),
            },
            "scopes": list(current),
            "abi_candidates": [fn for file_name in files for fn in functions_by_file.get(file_name, [])[:64]],
            "output": {
                "ledger_path": str(ledger_path.resolve()),
                "report_path": str(report_path.resolve()),
            },
        }
        _write_json(chunk_path, chunk_payload)
        chunks.append(
            {
                "chunk_id": chunk_id,
                "task_json_path": str(chunk_path.resolve()),
                "ledger_path": str(ledger_path.resolve()),
                "report_path": str(report_path.resolve()),
                "scope_count": len(current),
                "scope_ids": [str(item.get("id") or "").strip() for item in current if str(item.get("id") or "").strip()],
                "files": files,
            }
        )
        current.clear()

    for scope in scopes:
        file_name = str(scope.get("file") or "")
        if current and file_name != current_file and len(current) >= target:
            flush()
        current.append(scope)
        current_file = file_name
        if len(current) >= maximum:
            flush()
    flush()

    plan = {
        "schema_version": "c2r_unsafe_refactor_chunk_plan_v1",
        "chunk_count": len(chunks),
        "target_scopes": target,
        "max_scopes": maximum,
        "source_fingerprint_sha256": task.get("source_fingerprint_sha256", ""),
        "scope_count": len(scopes),
        "chunks": chunks,
    }
    plan_path = output_dir / "unsafe_refactor_chunk_plan.json"
    _write_json(plan_path, plan)
    plan["plan_path"] = str(plan_path.resolve())
    return plan


def merge_unsafe_refactor_chunk_ledgers(
    *,
    chunk_plan: dict[str, Any],
    ledger_path: Path,
    report_path: Path,
    expected_fingerprint: str,
    agent_results: list[dict[str, Any]],
) -> dict[str, Any]:
    """确定性合并 chunk ledger，重算 open items 和最终 verdict。"""
    items: list[dict[str, Any]] = []
    hard_required: list[dict[str, Any]] = []
    feedback: list[Any] = []
    diagnostics: list[str] = []
    seen_item_keys: set[str] = set()

    chunks = [item for item in chunk_plan.get("chunks", []) if isinstance(item, dict)]
    result_by_name = {str(item.get("name") or item.get("chunk_id") or ""): item for item in agent_results}
    for chunk in chunks:
        chunk_id = str(chunk.get("chunk_id") or "").strip()
        run_result = result_by_name.get(chunk_id) or result_by_name.get(f"unsafe_refactor_audit_{chunk_id}") or {}
        try:
            returncode = int(run_result.get("returncode", 1))
        except (TypeError, ValueError):
            returncode = 1
        if returncode != 0:
            diagnostics.append(f"{chunk_id} auditor failed: returncode={run_result.get('returncode')}")
        chunk_ledger_path = Path(str(chunk.get("ledger_path") or ""))
        ledger = _read_json_object(chunk_ledger_path)
        if not ledger:
            diagnostics.append(f"{chunk_id} ledger missing or invalid: {chunk_ledger_path}")
            continue
        if str(ledger.get("schema_version") or "") != "c2r_unsafe_refactor_ledger_v1":
            diagnostics.append(f"{chunk_id} ledger schema invalid")
        if str(ledger.get("source_fingerprint_sha256") or "") != expected_fingerprint:
            diagnostics.append(f"{chunk_id} ledger source fingerprint missing or stale")
        chunk_items: list[dict[str, Any]] = []
        for item in ledger.get("items", []) if isinstance(ledger.get("items"), list) else []:
            if not isinstance(item, dict):
                continue
            key = str(item.get("id") or "").strip() or json.dumps(item, ensure_ascii=False, sort_keys=True)
            if key in seen_item_keys:
                continue
            seen_item_keys.add(key)
            normalized = dict(item)
            normalized.setdefault("audit_chunk_id", chunk_id)
            chunk_items.append(normalized)
            items.append(normalized)
        for item in ledger.get("hard_required_items", []) if isinstance(ledger.get("hard_required_items"), list) else []:
            if isinstance(item, dict):
                hard_required.append(dict(item))
        for item in ledger.get("repair_feedback_consumed", []) if isinstance(ledger.get("repair_feedback_consumed"), list) else []:
            feedback.append(item)
        expected_scope_ids = [str(item).strip() for item in chunk.get("scope_ids", []) if str(item).strip()] if isinstance(chunk.get("scope_ids"), list) else []
        if expected_scope_ids:
            covered_scope_ids: set[str] = set()
            for item in chunk_items:
                covered_scope_ids.update(_unsafe_scope_tokens_for_item(item))
            missing_scope_ids = [scope_id for scope_id in expected_scope_ids if scope_id not in covered_scope_ids]
            if missing_scope_ids:
                preview = ", ".join(missing_scope_ids[:20])
                suffix = f"; showing first 20 of {len(missing_scope_ids)}" if len(missing_scope_ids) > 20 else ""
                diagnostics.append(f"{chunk_id} ledger missing coverage for unsafe scopes: {preview}{suffix}")

    items.sort(key=lambda item: (str(item.get("file") or ""), str(item.get("span") or ""), str(item.get("id") or "")))
    open_items = unsafe_refactor_open_items({"items": items, "open_reducible_items": []})
    verdict = "rejected" if diagnostics else ("needs_repair" if open_items else "accepted")
    merged = {
        "schema_version": "c2r_unsafe_refactor_ledger_v1",
        "status": verdict,
        "verdict": verdict,
        "done": verdict == "accepted",
        "source_fingerprint_sha256": expected_fingerprint,
        "items": items,
        "open_reducible_items": open_items,
        "hard_required_items": hard_required,
        "repair_feedback_consumed": feedback,
        "report_path": str(report_path.resolve()),
        "summary": {
            "chunk_count": len(chunks),
            "item_count": len(items),
            "open_reducible_item_count": len(open_items),
            "diagnostic_count": len(diagnostics),
        },
    }
    _write_json(ledger_path, merged)
    report_lines = [
        "# Unsafe Refactor Audit",
        "",
        f"- verdict: {verdict}",
        f"- chunks: {len(chunks)}",
        f"- items: {len(items)}",
        f"- open_reducible_items: {len(open_items)}",
    ]
    if diagnostics:
        report_lines.extend(["", "## Diagnostics", *[f"- {item}" for item in diagnostics]])
    if open_items:
        report_lines.extend(["", "## Open Reducible Items"])
        for item in open_items[:200]:
            report_lines.append(f"- {item.get('id', '<unknown>')} {item.get('file', '')}:{item.get('span', '')} - {item.get('problem', '')}")
    report_path.parent.mkdir(parents=True, exist_ok=True)
    report_path.write_text("\n".join(report_lines).rstrip() + "\n", encoding="utf-8")
    return {"diagnostics": diagnostics, "ledger": merged}


def _unsafe_scope_key(scope: dict[str, Any]) -> str:
    """生成稳定 unsafe scope 覆盖 key。"""
    file_name = str(scope.get("file") or "").strip()
    scope_id = str(scope.get("id") or "").strip()
    function = str(scope.get("function") or "").strip()
    start = str(scope.get("start_line") or "").strip()
    end = str(scope.get("end_line") or "").strip()
    return "::".join(part for part in (file_name, function, scope_id, f"{start}-{end}") if part)


def _unsafe_scope_index(plan: dict[str, Any]) -> dict[str, dict[str, Any]]:
    """读取 unsafe scope plan 中所有需要审计的 scope。"""
    scopes = plan.get("scopes")
    if not isinstance(scopes, list):
        return {}
    result: dict[str, dict[str, Any]] = {}
    for scope in scopes:
        if not isinstance(scope, dict):
            continue
        key = _unsafe_scope_key(scope)
        if key:
            result[key] = dict(scope)
    return result


def _unsafe_scope_tokens_for_item(item: dict[str, Any]) -> set[str]:
    """从 ledger item 提取已覆盖的 unsafe scope id。"""
    tokens: set[str] = set()
    for field in ("scope_id", "unsafe_scope_id"):
        value = str(item.get(field) or "").strip()
        if value:
            tokens.add(value)
    for field in ("scope_ids", "unsafe_scope_ids", "covered_scope_ids"):
        values = item.get(field)
        if isinstance(values, list):
            tokens.update(str(value).strip() for value in values if str(value).strip())
    evidence = item.get("evidence")
    if isinstance(evidence, list):
        for entry in evidence:
            tokens.update(re.findall(r"\bU\d{4}\b", str(entry)))
    tokens.update(re.findall(r"\bU\d{4}\b", str(item.get("id") or "")))
    return tokens


def unsafe_refactor_coverage_gaps(ledger: dict[str, Any], scope_plan: dict[str, Any]) -> list[dict[str, Any]]:
    """计算 unsafe auditor ledger 未覆盖的 scope；该结果只记录，不阻断 accepted。"""
    scope_index = _unsafe_scope_index(scope_plan)
    scopes_by_id: dict[str, list[str]] = {}
    for key, scope in scope_index.items():
        scope_id = str(scope.get("id") or "").strip()
        if scope_id:
            scopes_by_id.setdefault(scope_id, []).append(key)

    covered: set[str] = set()
    items: list[Any] = []
    for field in ("items", "open_reducible_items", "hard_required_items"):
        values = ledger.get(field)
        if isinstance(values, list):
            items.extend(values)
    for item in items:
        if not isinstance(item, dict):
            continue
        for token in _unsafe_scope_tokens_for_item(item):
            covered.update(scopes_by_id.get(token, []))
        file_name = str(item.get("file") or item.get("file_path") or "").strip()
        span = str(item.get("span") or "").strip()
        function = str(item.get("function") or item.get("function_name") or "").strip()
        for key, scope in scope_index.items():
            if file_name and file_name != str(scope.get("file") or "").strip():
                continue
            if function and function != str(scope.get("function") or "").strip():
                continue
            if span and span == f"{scope.get('start_line')}-{scope.get('end_line')}":
                covered.add(key)
    return [scope_index[key] for key in scope_index if key not in covered]


def unsafe_refactor_audit_passed(result: dict[str, Any] | None) -> bool:
    """判断 unsafe refactor auditor 是否已无可执行降低项。"""
    if not isinstance(result, dict):
        return True
    if str(result.get("mode", "")).strip() == "off":
        return True
    diagnostics = result.get("diagnostics")
    open_items = result.get("open_reducible_items")
    return (
        bool(result.get("accepted") or result.get("passed"))
        and not (isinstance(diagnostics, list) and any(str(item).strip() for item in diagnostics))
        and not (isinstance(open_items, list) and any(isinstance(item, dict) for item in open_items))
    )


def unsafe_refactor_payload_from_ledger(
    *,
    ledger_path: Path,
    report_path: Path,
    log_path: Path,
    agent_payload: dict[str, Any],
    elapsed_sec: float,
    expected_fingerprint: str,
    mutations: list[str],
    feedback_paths: list[str],
    coverage_gaps: list[dict[str, Any]] | None = None,
) -> dict[str, Any]:
    """把 auditor ledger 转成 gate payload，并做结构校验。"""
    ledger = _read_json_object(ledger_path)
    diagnostics: list[str] = []
    try:
        raw_returncode = agent_payload.get("returncode", 1)
        agent_returncode = 1 if raw_returncode is None else int(raw_returncode)
    except (TypeError, ValueError):
        agent_returncode = 1
    if agent_returncode != 0:
        diagnostics.append(f"unsafe auditor agent failed: returncode={agent_payload.get('returncode')}")
    if not ledger:
        diagnostics.append(f"unsafe refactor ledger missing or invalid: {ledger_path}")
    elif str(ledger.get("schema_version", "")).strip() != "c2r_unsafe_refactor_ledger_v1":
        diagnostics.append(f"unsafe refactor ledger schema invalid: {ledger_path}")
    verdict = str((ledger.get("verdict") or ledger.get("status") or "") if ledger else "").strip()
    if ledger and verdict not in {"accepted", "needs_repair", "rejected"}:
        diagnostics.append(f"unsafe refactor verdict invalid: {verdict or '<empty>'}")
    ledger_fingerprint = str(ledger.get("source_fingerprint_sha256", "") if ledger else "").strip()
    if ledger and ledger_fingerprint != expected_fingerprint:
        diagnostics.append(f"unsafe refactor ledger source fingerprint missing or stale: expected {expected_fingerprint}")
    open_items = unsafe_refactor_open_items(ledger) if ledger else []
    diagnostics.extend(unsafe_refactor_open_item_diagnostics(open_items))
    if ledger and verdict == "accepted" and open_items:
        diagnostics.append("unsafe refactor ledger is accepted but still has open reducible items")
    if ledger and verdict == "accepted" and not bool(ledger.get("done")):
        diagnostics.append("unsafe refactor ledger is accepted but done is not true")
    if ledger and verdict == "needs_repair" and not open_items:
        diagnostics.append("unsafe refactor ledger needs_repair but open_reducible_items is empty")
    if mutations:
        diagnostics.append("unsafe refactor auditor modified Rust project files: " + ", ".join(mutations[:12]))
    if ledger and not report_path.is_file():
        diagnostics.append(f"unsafe refactor report missing: {report_path}")
    coverage_gaps = coverage_gaps or []
    accepted = not diagnostics and verdict == "accepted" and bool(ledger.get("done")) and not open_items
    return {
        "gate": UNSAFE_REFACTOR_AUDIT_GATE,
        "mode": "required",
        "status": "accepted" if accepted else ("needs_repair" if not diagnostics and verdict == "needs_repair" else "rejected"),
        "passed": accepted,
        "accepted": accepted,
        "returncode": 0 if accepted else 1,
        "elapsed_sec": elapsed_sec,
        "verdict": verdict or "rejected",
        "ledger_path": str(ledger_path.resolve()),
        "report_path": str(report_path.resolve()),
        "text_log_path": str(log_path.with_suffix(".log").resolve()),
        "open_reducible_items": open_items,
        "open_reducible_item_count": len(open_items),
        "hard_required_items": ledger.get("hard_required_items", []) if isinstance(ledger.get("hard_required_items"), list) else [],
        "feedback_paths": feedback_paths,
        "source_fingerprint_sha256": expected_fingerprint,
        "unsafe_refactor_coverage_gaps": coverage_gaps,
        "unsafe_refactor_coverage_gap_count": len(coverage_gaps),
        "unsafe_refactor_coverage_satisfied": not coverage_gaps,
        "agent_result": agent_payload,
        "diagnostics": diagnostics,
    }


def build_unsafe_refactor_audit_prompt(
    *,
    rendered_root: Path,
    manifest_path: Path,
    context_path: Path,
    ledger_path: Path,
    report_path: Path,
    expected_fingerprint: str,
    feedback_paths: list[str],
    done_token: str,
    project_profile: str = "ohos",
) -> str:
    """构造只读 unsafe refactor auditor 提示词。"""
    profile = _normalize_project_profile(project_profile)
    feedback_lines = "\n".join(f"- {path}" for path in feedback_paths) if feedback_paths else "- <none>"
    token = str(done_token).strip() or "COMPLETE_TASK_AND_SUBMIT_FINAL_OUTPUT"
    if profile == "generic":
        profile_policy = """- 当前是 generic 独立 C++ 项目翻译；原 C++ 生产入口形状用于确认语义，Rust 接口可采用等价的原生表示。
- 对每个 open item，必须优先给出 safe Rust API/safe core 方案；普通算法、private helper、private state、普通 extern C/raw-pointer 入口形状都不应因为 C++ 源码形状而保留 unsafe。
- 只有真实外部 FFI、系统 API、callback/function pointer、资源生命周期、无法安全表达的 raw pointer 交互或 FFI layout 证据存在时，才允许给出 partially_reducible/缩窄 unsafe 或 hard_required。
- 不要建议删除业务逻辑、默认返回、改变算法结果、改变返回值、跳过回调/锁/资源生命周期/项目可观察副作用来降低 unsafe。"""
    else:
        profile_policy = """- 只有在没有等价安全 API、必须保持 extern ABI/repr(C) layout/raw pointer contract、或安全化会改变 public observable semantics 时，才允许给出 partially_reducible/缩窄 unsafe 的 repair_instruction，并说明为什么不能完全安全化。
- hard_required 只能覆盖最小 unsafe 表达式、最小 FFI 调用点、最小 raw pointer deref/offset、最小 ABI thunk 签名或 public repr(C) 访问；不能把函数、循环或大块 unsafe 整体判成 required。
- callback/extern ABI 优先考虑 thin ABI thunk + private safe core；private helper、private state、intrusive list、手写 singleton 可建议 Rust-owned registry、NonNull/newtype、窄 unsafe helper 或安全容器化重写。
- 不要建议删除业务逻辑、改变 public ABI、改变 extern 调用约定、改变公开 repr(C) 类型布局、跳过回调/锁/资源生命周期/外部副作用来降低 unsafe。"""
    return f"""# Unsafe Refactor Audit Task

你是 Rust unsafe 重构审计 agent。你只审计、写 ledger/report，不修改 Rust 源码。

目标：
- 在 semantic audit 已 accepted 的前提下，判断当前 Rust crate 是否还有可安全降低的 unsafe。
- 如果有，写出 repair agent 能直接执行的 `open_reducible_items`。
- 如果没有，必须证明剩余 unsafe 是最小必要范围，写 accepted ledger。

必须读取的结构：
- unsafe_refactor_context_json: {context_path.resolve()}
- rendered_root: {rendered_root.resolve()}
- cargo_manifest: {manifest_path.resolve()}
- project_profile: {profile}
- expected_source_fingerprint_sha256: {expected_fingerprint}
- 具体 unsafe scope、ABI/native inventory、rust native refactor task、semantic ledger/report 路径都在 context 的 `information_paths` 中。

审计原则：
- {STRICT_TEST_ISOLATION}
- 不要修改 Rust、C/C++、requirements、RDS、semantic ledger/report 或 gate 日志。
- 如果旧 unsafe_refactor_ledger.json 已存在，先复查旧 open/hard_required/semantic_risk item 和 repair feedback，不能因为本轮没重新想到就删除旧项。
- 对每个 open item，必须给出当前证据支持的最大语义保持安全化方案：如果已有 bounds check、非空检查、Option/Result 分支、slice/string/container 安全 API、引用借用或 Rust 标准库安全函数能表达同一行为，repair_instruction 必须要求完全移除该 unsafe，而不是只缩小 unsafe block。
{profile_policy}
- 如果 repair feedback 说明某项会破坏 public observable semantics，必须读证据并复核：可改为 hard_required、缩窄成 partially_reducible，或说明反馈不成立并保留 open。

输出 ledger JSON contract：
{{
  "schema_version": "c2r_unsafe_refactor_ledger_v1",
  "status": "accepted | needs_repair | rejected",
  "verdict": "accepted | needs_repair | rejected",
  "done": false,
  "source_fingerprint_sha256": "{expected_fingerprint}",
      "items": [
        {{
          "id": "UNSAFE::file::function::scope",
          "scope_ids": ["U0001"],
          "file": "absolute or rendered_root-relative Rust path",
      "span": "line-start-line-end",
      "function": "function name if known",
      "classification": "reducible | partially_reducible | risky_reducible | hard_required | semantic_risk | fixed | obsolete",
      "status": "open | fixed | hard_required | semantic_risk | obsolete",
      "problem": "why this unsafe remains too broad or why it is required",
      "repair_instruction": "specific Rust repair instruction; empty for hard_required",
      "must_preserve": ["ABI/semantic/resource facts"],
      "evidence": ["path:line evidence"],
      "expected_effect": "expected unsafe reduction"
    }}
  ],
  "open_reducible_items": [],
  "hard_required_items": [],
  "repair_feedback_consumed": [],
  "report_path": "{report_path.resolve()}",
  "summary": "one-line summary"
}}

严格完成条件：
- `needs_repair` 必须有非空 `open_reducible_items`，每项必须是完整 JSON object，且包含 id/file/span/problem/repair_instruction/must_preserve/evidence；不要只写 item id 字符串。
- `accepted` 必须满足 done=true、open_reducible_items 为空、每个剩余 unsafe scope 都有 hard_required 或 semantic_risk 解释；每个 item 必须用 `scope_ids` 或 evidence 中的 Uxxxx 对应 unsafe scope。
- 写 `needs_repair` 前自检每条 repair_instruction：是否仍留下可用安全 Rust API 消除的 unsafe；如果是，必须把 instruction 改成完全安全替换。
- report 保持简短，优先列 open items 和 hard_required 摘要，不粘贴长源码。

输出路径：
- unsafe_refactor_ledger.json: {ledger_path.resolve()}
- unsafe_refactor_report.md: {report_path.resolve()}

历史 repair feedback：
{feedback_lines}

	完成时输出：`echo {token}`。
	"""


def build_unsafe_refactor_chunk_audit_prompt(
    *,
    chunk_task_path: Path,
    rendered_root: Path,
    manifest_path: Path,
    expected_fingerprint: str,
    done_token: str,
) -> str:
    """构造单个 unsafe chunk 的只读审计提示词。"""
    token = str(done_token).strip() or "COMPLETE_TASK_AND_SUBMIT_FINAL_OUTPUT"
    return f"""# Unsafe Refactor Audit Chunk Task

你是 Rust unsafe 重构审计 agent。你只审计一个 chunk，写该 chunk 的 ledger/report，不修改 Rust 源码。

必须读取：
- chunk_task_json: {chunk_task_path.resolve()}
- rendered_root: {rendered_root.resolve()}
- cargo_manifest: {manifest_path.resolve()}
- expected_source_fingerprint_sha256: {expected_fingerprint}

规则：
- 只审计 chunk_task_json 中 `scopes` 列出的 unsafe scope。
- 可以读取这些 scope 对应 Rust 文件和 chunk_task_json 中的 ABI candidates。
- 不读取全量 unsafe_scope_gate.json、abi_refactor_inventory.json 或 rust_native_refactor_task.json。
- {STRICT_TEST_ISOLATION}
- 不修改 Rust 源码。
- 输出路径只使用 chunk_task_json.output.ledger_path 和 chunk_task_json.output.report_path。

chunk ledger contract：
{{
  "schema_version": "c2r_unsafe_refactor_ledger_v1",
  "status": "accepted | needs_repair | rejected",
  "verdict": "accepted | needs_repair | rejected",
  "done": false,
  "source_fingerprint_sha256": "{expected_fingerprint}",
  "items": [
    {{
      "id": "UNSAFE::file::function::scope",
      "scope_ids": ["U0001"],
      "file": "rendered_root-relative Rust path",
      "span": "line-start-line-end",
      "function": "function name if known",
      "classification": "reducible | partially_reducible | risky_reducible | hard_required | semantic_risk | fixed | obsolete",
      "status": "open | fixed | hard_required | semantic_risk | obsolete",
      "problem": "why this unsafe remains too broad or why it is required",
      "repair_instruction": "specific Rust repair instruction; empty for hard_required",
      "must_preserve": ["ABI/semantic/resource facts"],
      "evidence": ["path:line or unsafe_scope:Uxxxx evidence"],
      "expected_effect": "expected unsafe reduction"
    }}
  ],
  "open_reducible_items": [],
  "hard_required_items": [],
  "repair_feedback_consumed": [],
  "report_path": "<chunk report path>",
  "summary": "one-line summary"
}}

严格完成条件：
- 每个 chunk scope 都必须在 `items` 中有覆盖记录，使用 `scope_ids` 或 evidence 中的 Uxxxx。
- `open_reducible_items` 可以填写，但 reducer 会从 `items` 重新计算；仍请保持一致。
- open item 必须包含 id/file/span/problem/repair_instruction/must_preserve/evidence。
- report 简短列出 open 与 hard_required 摘要，不粘贴长源码。

完成时输出：`echo {token}`。
"""


__all__ = [
    "UNSAFE_REFACTOR_AUDIT_GATE",
    "analyze_unsafe_scopes",
    "build_unsafe_refactor_audit_prompt",
    "build_unsafe_refactor_chunk_audit_prompt",
    "mask_comments_and_strings",
    "merge_unsafe_refactor_chunk_ledgers",
    "run_abi_refactor_inventory",
    "run_unsafe_scope_gate",
    "rust_source_fingerprint",
    "unsafe_refactor_coverage_gaps",
    "unsafe_refactor_audit_passed",
    "unsafe_refactor_open_item_diagnostics",
    "unsafe_refactor_open_items",
    "unsafe_refactor_payload_from_ledger",
    "write_unsafe_refactor_chunk_plan",
    "write_rust_native_refactor_task",
]
