#!/usr/bin/env python3
"""Crate-level behavioral check execution helpers for RQ1 general C++ projects."""

from __future__ import annotations

import importlib.util
import json
import os
import signal
import subprocess
import sys
from dataclasses import dataclass
from pathlib import Path
from typing import Any


REPO_ROOT = Path(__file__).resolve().parents[2]
SCRIPT_DIR = Path(__file__).resolve().parent
BASE_SCRIPT = SCRIPT_DIR / "generic_benchmark_base.py"


def _load_base_module() -> Any:
    spec = importlib.util.spec_from_file_location("generic_benchmark_base", BASE_SCRIPT)
    if not spec or not spec.loader:
        raise RuntimeError(f"cannot load {BASE_SCRIPT}")
    module = importlib.util.module_from_spec(spec)
    sys.modules[spec.name] = module
    spec.loader.exec_module(module)
    return module


BASE = _load_base_module()
PROJECTS = BASE.PROJECTS
SOURCE_ROOTS = BASE.SOURCE_ROOTS
OUR_CRATES = BASE.OUR_CRATES
CC_CRATES = BASE.CC_CRATES
DEPENDENCIES = BASE.DEPENDENCIES
SourceCase = BASE.SourceCase
parse_projects = BASE.parse_projects


@dataclass(frozen=True)
class StrictProbe:
    """单个源码测试对应的 strict Rust probe。"""

    source: Any
    semantic_assertions: tuple[str, ...]
    our_code: str
    cc_code: str


def write_json(path: Path, payload: Any) -> None:
    """写入稳定 JSON 文件。"""
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(payload, ensure_ascii=False, indent=2, sort_keys=True) + "\n", encoding="utf-8")


def read_json(path: Path) -> Any:
    """读取 JSON 文件。"""
    return json.loads(path.read_text(encoding="utf-8"))


def sanitize(value: str) -> str:
    """转换为路径安全名称。"""
    return BASE.sanitize(value)


def rust_ident(value: str) -> str:
    """转换为 Rust package 安全名称。"""
    return BASE.rust_ident(value)


def source_excerpt(project: str, source_file: str, line: int, radius: int = 10) -> str:
    """若配置了本地源码目录则截取上下文，否则返回空串。"""
    raw_root = SOURCE_ROOTS.get(project, "")
    if not raw_root:
        return ""
    path = Path(raw_root) / source_file
    if not path.is_file():
        return ""
    lines = path.read_text(errors="ignore").splitlines()
    start = max(1, line - radius)
    end = min(len(lines), line + radius)
    return "\n".join(f"{idx}: {lines[idx - 1]}" for idx in range(start, end + 1))


def load_manifest(path: Path) -> dict[str, list[Any]]:
    """读取 fixed manifest。"""
    payload = read_json(path)
    return {
        project: [SourceCase(**item) for item in items]
        for project, items in (payload.get("samples") or {}).items()
    }


def ensure_manifest(path: Path, projects: list[str], sample_size: int, seed: int) -> None:
    """按旧脚本 seed 固化 manifest。"""
    if path.is_file():
        return
    write_json(path, BASE.manifest_payload(projects, sample_size, seed))


def run_cmd(command: list[str], *, cwd: Path, timeout: int, env: dict[str, str]) -> dict[str, Any]:
    """运行命令并捕获输出。"""
    proc = subprocess.Popen(
        command,
        cwd=str(cwd),
        text=True,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        start_new_session=True,
        env=env,
    )
    try:
        stdout, stderr = proc.communicate(timeout=timeout)
        return {"command": command, "cwd": str(cwd), "returncode": proc.returncode, "stdout": stdout, "stderr": stderr}
    except subprocess.TimeoutExpired as exc:
        try:
            os.killpg(proc.pid, signal.SIGKILL)
        except ProcessLookupError:
            pass
        stdout_after, stderr_after = proc.communicate()
        stdout = stdout_after or (exc.stdout if isinstance(exc.stdout, str) else (exc.stdout or b"").decode(errors="replace"))
        stderr = stderr_after or (exc.stderr if isinstance(exc.stderr, str) else (exc.stderr or b"").decode(errors="replace"))
        return {
            "command": command,
            "cwd": str(cwd),
            "returncode": 124,
            "stdout": stdout,
            "stderr": stderr + f"\nTimeout after {timeout}s",
        }


def is_dependency_resolution_error(stderr: str) -> bool:
    """识别 cargo 依赖解析/下载失败。"""
    markers = (
        "failed to get ",
        "download of config.json failed",
        "failed to download from ",
        "no matching package named ",
        "failed to select a version",
    )
    return any(marker in stderr for marker in markers)


def create_probe_crate(case_dir: Path, project: str, method: str, code: str) -> None:
    """创建单 case probe crate。"""
    alias, packages = DEPENDENCIES[project]
    crate_dir = OUR_CRATES[project] if method == "our_method" else CC_CRATES[project]
    package = packages[method]
    cargo = f"""[package]
name = {json.dumps(rust_ident(f"rq1_check_{method}_{project}_{case_dir.name}"))}
version = "0.1.0"
edition = "2021"

[dependencies]
{alias} = {{ package = {json.dumps(package)}, path = {json.dumps(str(crate_dir.resolve()))} }}
"""
    (case_dir / "src").mkdir(parents=True, exist_ok=True)
    (case_dir / "Cargo.toml").write_text(cargo, encoding="utf-8")
    (case_dir / "src/main.rs").write_text(code, encoding="utf-8")


def run_rust_probe(probe: StrictProbe, method: str, output_dir: Path, timeout: int) -> dict[str, Any]:
    """运行单个 method-specific Rust probe。"""
    case = probe.source
    code = probe.our_code if method == "our_method" else probe.cc_code
    case_dir = output_dir / method / case.project / "probe_crates" / sanitize(case.case_id)
    create_probe_crate(case_dir, case.project, method, code)
    env = os.environ.copy()
    env["CARGO_TARGET_DIR"] = str(output_dir / method / case.project / "cargo_target")
    env["RUSTUP_TOOLCHAIN"] = "stable"
    env.pop("RUSTC_BOOTSTRAP", None)
    run = run_cmd(["cargo", "run", "--quiet", "--offline"], cwd=case_dir, timeout=timeout, env=env)
    returncode = int(run["returncode"])
    stderr = run["stderr"]
    infra = returncode != 0 and is_dependency_resolution_error(stderr)
    passed = returncode == 0
    return {
        "method": method,
        "project": case.project,
        "case_id": case.case_id,
        "status": "error" if infra else ("passed" if passed else "failed"),
        "passed": passed,
        "infrastructure_error": infra,
        "probe_crate": str(case_dir),
        "returncode": returncode,
        "stdout_tail": run["stdout"][-2000:],
        "stderr_tail": stderr[-4000:],
    }


def bitsery_strict_probe(case: Any) -> StrictProbe | None:
    """bitsery: 当前先覆盖直接可表达的核心序列化行为。"""
    text = f"{case.source_file} {case.display_name}".lower()
    if not any(key in text for key in ("serialization_values", "serialization_bool", "data_writing", "adapter")):
        return None
    return StrictProbe(
        source=case,
        semantic_assertions=("serialized primitive values round-trip exactly",),
        our_code=BASE.bitsery_method_code("bitsery_core_value_roundtrip", "our_method"),
        cc_code=BASE.bitsery_method_code("bitsery_core_value_roundtrip", "claude_code"),
    )


def paho_strict_probe(case: Any) -> StrictProbe | None:
    """paho.mqtt.cpp: 覆盖可由当前公开 API 表达的原测试语义。"""
    source = case.source_file
    name = case.display_name.lower()
    strict_kinds: dict[tuple[str, str], tuple[str, str]] = {
        ("test_message.cpp", "copy constructor"): (
            "paho_message_builder",
            "message copy keeps topic, payload, qos, retained flag, properties, and is independent from original",
        ),
        ("test_message.cpp", "c struct constructor"): (
            "paho_message_builder",
            "message constructed from raw data exposes topic, payload, qos, and retained flag",
        ),
        ("test_buffer_ref.cpp", "cstr_ctor"): (
            "paho_buffer_ref",
            "buffer_ref from string data keeps bytes and non-empty size",
        ),
        ("test_buffer_ref.cpp", "ptr_move_ctor"): (
            "paho_buffer_ref",
            "buffer_ref clone/move-like shared ownership preserves bytes",
        ),
        ("test_properties.cpp", "properties count and contains"): (
            "paho_properties",
            "properties count and lookup report inserted property code",
        ),
        ("test_string_collection.cpp", "string_collection push str"): (
            "paho_string_collection",
            "string_collection push updates backing C array",
        ),
        ("test_string_collection.cpp", "string_collection begin"): (
            "paho_string_collection",
            "string_collection exposes a non-null first string pointer after push",
        ),
        ("test_will_options.cpp", "will_options string message ctor"): (
            "paho_will_options",
            "will options preserve topic, payload, qos, and retained flag",
        ),
        ("test_subscribe_options.cpp", "subscribe_options ctor"): (
            "paho_subscribe_options",
            "subscribe options constructor preserves no_local and retain flags",
        ),
        ("test_disconnect_options.cpp", "disconnect_options dflt constructor"): (
            "paho_disconnect_options",
            "disconnect options default timeout and properties are empty",
        ),
    }
    matched = strict_kinds.get((source, name))
    if matched:
        kind, assertion = matched
        return StrictProbe(
            source=case,
            semantic_assertions=(assertion,),
            our_code=BASE.paho_method_code(kind, "our_method"),
            cc_code=BASE.paho_method_code(kind, "claude_code"),
        )
    return None


def fkyaml_strict_probe(case: Any) -> StrictProbe | None:
    """fkYAML: 覆盖节点、迭代器、反序列化、标量和标签等直接语义。"""
    source = case.source_file
    name = case.display_name.lower()
    strict_kinds: dict[tuple[str, str], tuple[str, str]] = {
        ("test_node_class.cpp", "node_floattypector"): (
            "fkyaml_node_scalar",
            "float node is scalar/float and preserves numeric value",
        ),
        ("test_node_class.cpp", "node_asbool"): (
            "fkyaml_node_scalar",
            "boolean node reports boolean kind and returns bool value",
        ),
        ("test_node_class.cpp", "node_asint"): (
            "fkyaml_node_scalar",
            "integer node reports integer kind and returns integer value",
        ),
        ("test_node_class.cpp", "node_size"): (
            "fkyaml_node_mapping",
            "mapping node reports inserted element count",
        ),
        ("test_node_class.cpp", "node_hasanchorname"): (
            "fkyaml_anchor_roundtrip",
            "deserialized anchor name is tracked",
        ),
        ("test_tag_resolver_class.cpp", "tagresolver_resolvetag"): (
            "fkyaml_tag_resolution",
            "tag resolver maps standard scalar tags",
        ),
        ("test_serializer_class.cpp", "serializer_nodeswithdirectives"): (
            "fkyaml_serialize_scalar",
            "serializer emits scalar content from a node",
        ),
        ("test_lexical_analyzer_class.cpp", "lexicalanalyzer_unclosedquotedstring"): (
            "fkyaml_reject_bad_quoted_scalar",
            "unterminated quoted scalar is rejected",
        ),
        ("test_deserializer_class.cpp", "deserializer_emptyinput"): (
            "fkyaml_deserialize_sequence",
            "empty input deserializes without a value",
        ),
        ("test_deserializer_class.cpp", "deserializer_flowsequence"): (
            "fkyaml_deserialize_sequence",
            "flow sequence deserializes into sequence values",
        ),
        ("test_deserializer_class.cpp", "deserializer_flowmapping"): (
            "fkyaml_node_mapping",
            "flow mapping deserializes into mapping entries",
        ),
    }
    matched = strict_kinds.get((source, name))
    if matched:
        kind, assertion = matched
        return StrictProbe(
            source=case,
            semantic_assertions=(assertion,),
            our_code=BASE.fkyaml_method_code(kind, "our_method"),
            cc_code=BASE.fkyaml_method_code(kind, "claude_code"),
        )
    return None


def uriparser_strict_probe(case: Any) -> StrictProbe | None:
    """uriparser: 覆盖解析、查询、IP 和重组等可直接对应的源码 case。"""
    source = case.source_file
    name = case.display_name.lower()
    if source in {"SetHostIp4.cpp", "SetHostIp6.cpp", "SetHostIpFuture.cpp"}:
        return None
    if any(token in name for token in ("hostip4", "hostip6", "hostipsix", "ipfuture")):
        return None
    if source == "SetQuery.cpp" and name == "iswellformedquery.null":
        return None
    if source == "test.cpp" and name in {
        "urisuite.testtostringbug1950126",
        "urisuite.testquerystringendinginequalsignnonbug32",
        "urisuite.testcrashreport2418192",
        "urisuite.testnormalizesyntaxcomponents",
        "urisuite.testequalsabsolutepathwithoutschemewithhost",
    }:
        kind = "uriparser_parse_components"
    elif source in {"FourSuite.cpp"}:
        kind = "uriparser_resolve"
    elif "query" in name:
        kind = "uriparser_query"
    elif any(token in name for token in ("userinfo", "fragment", "port", "path", "scheme", "hostregname")):
        kind = "uriparser_parse_components"
    else:
        return None
    return StrictProbe(
        source=case,
        semantic_assertions=(f"{kind} checks the same URI component family as the original C test",),
        our_code=BASE.uriparser_method_code(kind, "our_method"),
        cc_code=BASE.uriparser_method_code(kind, "claude_code"),
    )


def hfsm2_strict_probe(case: Any) -> StrictProbe | None:
    """HFSM2: 仅覆盖共享容器和 bit stream 等可直接表达的源码 case。"""
    source = case.source_file
    name = case.display_name.lower()
    if source == "shared/test_bit_flat_set.cpp" and any(token in name for token in ("defaultconstruction", "templateget")):
        kind = "hfsm2_bitset"
    elif source == "shared/test_bit_flat_set.cpp" and "zerocapacity" not in name:
        kind = "hfsm2_bitset"
    else:
        return None
    return StrictProbe(
        source=case,
        semantic_assertions=("bit flat set get/set/clear matches shared container test intent",),
        our_code=BASE.hfsm2_method_code(kind, "our_method"),
        cc_code=BASE.hfsm2_method_code(kind, "claude_code"),
    )


def hsmcpp_strict_probe(case: Any) -> StrictProbe | None:
    """hsmcpp: 仅覆盖 Variant 纯数据语义。"""
    source = case.source_file
    name = case.display_name.lower()
    if source != "testcases/20_variant.cpp":
        return None
    if any(token in name for token in ("map", "list", "pair", "copy_constructor", "empty")):
        return StrictProbe(
            source=case,
            semantic_assertions=("Variant stores and converts the same value category as the original C++ test",),
            our_code=BASE.hsmcpp_method_code("hsmcpp_variant", "our_method"),
            cc_code=BASE.hsmcpp_method_code("hsmcpp_variant", "claude_code"),
        )
    return None


def csv_delimiter_probe(case: Any) -> StrictProbe:
    """csv-parser: 翻译 test_csv_delimiter.cpp 的自动分隔符识别语义。"""
    our_code = r'''
use csv_parser::parse;
fn main() {
    let reader = parse("A;B;C\n1;2;3\n4;5;6\n", None).unwrap();
    assert_eq!(reader.format().delimiter, Some(';'));
}
'''
    cc_code = r'''
use csv_parser::parse;
fn main() {
    let reader = parse("A;B;C\n1;2;3\n4;5;6\n");
    assert_eq!(reader.format().delim(), ';');
}
'''
    return StrictProbe(
        source=case,
        semantic_assertions=("CSVReader detects semicolon as the delimiter for semicolon-separated input",),
        our_code=our_code,
        cc_code=cc_code,
    )


def csv_row_json_probe(case: Any) -> StrictProbe:
    """csv-parser: 翻译 test_csv_row_json.cpp 的 row-to-json 语义。"""
    mixed = "mixed" in case.display_name.lower() or case.line == 65
    numeric = "numbers" in case.display_name.lower() or case.line == 56
    if mixed:
        our_code = r'''
use csv_parser::{parse, CSVFormat};
fn main() {
    let mut format = CSVFormat::default();
    format.header_row(0);
    let mut reader = parse("A,B,C,D,E\n1234.3,234,ABCD,AB1,1337\n", Some(format)).unwrap();
    let row = reader.read_row().unwrap().unwrap();
    assert_eq!(row.to_json(None).unwrap(), "{\"A\":1234.3,\"B\":234,\"C\":\"ABCD\",\"D\":\"AB1\",\"E\":1337}");
    let subset = vec!["B".to_string(), "C".to_string()];
    assert_eq!(row.to_json(Some(&subset)).unwrap(), "{\"B\":234,\"C\":\"ABCD\"}");
}
'''
        cc_code = r'''
use csv_parser::{parse_with_format, CSVFormat};
fn main() {
    let format = CSVFormat::default().header_row(0);
    let mut reader = parse_with_format("A,B,C,D,E\n1234.3,234,ABCD,AB1,1337\n", format);
    let row = reader.read_row().unwrap();
    let map = row.to_hashmap();
    assert_eq!(map.get("A").map(|s| s.as_str()), Some("1234.3"));
    assert_eq!(map.get("B").map(|s| s.as_str()), Some("234"));
    assert_eq!(map.get("C").map(|s| s.as_str()), Some("ABCD"));
    assert_eq!(map.get("D").map(|s| s.as_str()), Some("AB1"));
    assert_eq!(map.get("E").map(|s| s.as_str()), Some("1337"));
}
'''
    elif numeric:
        our_code = r'''
use csv_parser::{parse, CSVFormat};
fn main() {
    let mut format = CSVFormat::default();
    format.header_row(0);
    let mut reader = parse("A,B\n1234.3,234\n", Some(format)).unwrap();
    let row = reader.read_row().unwrap().unwrap();
    assert_eq!(row.to_json(None).unwrap(), "{\"A\":1234.3,\"B\":234}");
}
'''
        cc_code = r'''
use csv_parser::{parse_with_format, CSVFormat};
fn main() {
    let format = CSVFormat::default().header_row(0);
    let mut reader = parse_with_format("A,B\n1234.3,234\n", format);
    let row = reader.read_row().unwrap();
    let map = row.to_hashmap();
    assert_eq!(map.get("A").map(|s| s.as_str()), Some("1234.3"));
    assert_eq!(map.get("B").map(|s| s.as_str()), Some("234"));
}
'''
    else:
        our_code = r'''
use csv_parser::{parse, CSVFormat};
fn main() {
    let mut format = CSVFormat::default();
    format.header_row(0);
    let mut reader = parse("A,B\nCol 1,Col 2\n", Some(format)).unwrap();
    let row = reader.read_row().unwrap().unwrap();
    assert_eq!(row.to_json(None).unwrap(), "{\"A\":\"Col 1\",\"B\":\"Col 2\"}");
}
'''
        cc_code = r'''
use csv_parser::{parse_with_format, CSVFormat};
fn main() {
    let format = CSVFormat::default().header_row(0);
    let mut reader = parse_with_format("A,B\nCol 1,Col 2\n", format);
    let row = reader.read_row().unwrap();
    let map = row.to_hashmap();
    assert_eq!(map.get("A").map(|s| s.as_str()), Some("Col 1"));
    assert_eq!(map.get("B").map(|s| s.as_str()), Some("Col 2"));
}
'''
    return StrictProbe(
        source=case,
        semantic_assertions=("CSVRow conversion preserves column names and field values from original C++ to_json test",),
        our_code=our_code,
        cc_code=cc_code,
    )


def csv_strict_probe(case: Any) -> StrictProbe | None:
    """csv-parser: 只覆盖能直接对应原 C++ 断言的 case。"""
    text = f"{case.source_file} {case.display_name}".lower()
    allowed = (
        "colnames" in text
        or "col_names" in text
        or case.display_name in {"Basic CSV Writing Cases", "CSV/TSV Writer - operator <<"}
        or "csv_row_json" in case.source_file
        or "csv_delimiter" in case.source_file
        or case.display_name.startswith("CSVField get<>")
    )
    if not allowed:
        return None
    if "csv_delimiter" in case.source_file:
        return csv_delimiter_probe(case)
    coarse = BASE.csv_probe(case)
    if coarse.probe_name in {"csv_col_names", "csv_writer_quote", "csv_field_type", "csv_guess_format"}:
        return StrictProbe(
            source=case,
            semantic_assertions=(f"{coarse.probe_name} follows original C++ CSV test semantics",),
            our_code=BASE.csv_method_code(coarse.probe_name, "our_method"),
            cc_code=BASE.csv_method_code(coarse.probe_name, "claude_code"),
        )
    if "csv_row_json" in case.source_file:
        return csv_row_json_probe(case)
    return None


def strict_probe_for(case: Any) -> StrictProbe | None:
    """返回已完成适配的 strict probe；未适配返回 None。"""
    builders = {
        "bitsery": bitsery_strict_probe,
        "paho.mqtt.cpp": paho_strict_probe,
        "uriparser": uriparser_strict_probe,
        "HFSM2": hfsm2_strict_probe,
        "hsmcpp": hsmcpp_strict_probe,
        "fkYAML": fkyaml_strict_probe,
        "csv-parser": csv_strict_probe,
    }
    builder = builders.get(case.project)
    if builder is None:
        return None
    return builder(case)


def missing_probe_result(case: Any, reason: str = "strict_probe_not_adapted_yet") -> dict[str, Any]:
    """记录未完成 strict probe 适配的 case。"""
    base = case.__dict__.copy()
    return {
        **base,
        "status": "missing_probe",
        "passed": False,
        "reason": reason,
        "source_root": str(SOURCE_ROOTS[case.project]),
        "source_excerpt": source_excerpt(case.project, case.source_file, case.line),
    }


def run_case(case: Any, output_dir: Path, timeout: int) -> dict[str, Any]:
    """运行一个源码 case 的 strict probe。"""
    probe = strict_probe_for(case)
    base = {
        **case.__dict__,
        "source_root": str(SOURCE_ROOTS[case.project]),
        "source_excerpt": source_excerpt(case.project, case.source_file, case.line),
    }
    if probe is None:
        result = {
            **base,
            "status": "missing_probe",
            "adapted": False,
            "semantic_assertions": [],
            "our_method": {"status": "missing_probe", "passed": False},
            "claude_code": {"status": "missing_probe", "passed": False},
        }
    else:
        our = run_rust_probe(probe, "our_method", output_dir, timeout)
        cc = run_rust_probe(probe, "claude_code", output_dir, timeout)
        result = {
            **base,
            "status": "adapted",
            "adapted": True,
            "semantic_assertions": list(probe.semantic_assertions),
            "our_method": our,
            "claude_code": cc,
        }
    write_json(output_dir / "cases" / case.project / f"{sanitize(case.case_id)}.json", result)
    return result


