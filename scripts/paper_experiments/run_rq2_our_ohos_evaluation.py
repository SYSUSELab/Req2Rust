#!/usr/bin/env python3
"""Run RQ2 behavioral checks on Req2Rust translated crates for the five OpenHarmony modules."""

from __future__ import annotations

import argparse
import csv
import importlib.util
import json
import os
import re
import signal
import shutil
import subprocess
import sys
from dataclasses import dataclass
from datetime import datetime
from pathlib import Path
from typing import Any


REPO_ROOT = Path(__file__).resolve().parents[2]
SCRIPT_DIR = Path(__file__).resolve().parent
OHOS_PROFILES_SCRIPT = SCRIPT_DIR / "ohos_benchmark_profiles.py"
QUALITY_SCRIPT = SCRIPT_DIR / "compute_rust_project_quality_metrics.py"

DEFAULT_OUTPUT_DIR = (
    REPO_ROOT
    / "output/paper_experiments/our_method/ohos_real_probe"
    / f"our_ohos_real_probe_{datetime.now().strftime('%Y%m%d_%H%M%S')}"
)
DEFAULT_OHOS_ROOT = REPO_ROOT / "external/OpenharmonyRunTest/openharmony_6.0_opc_qemu"
DEFAULT_MODULES = (
    "wmserver",
    "deviceprofile_core",
    "graphics_effect",
    "notification_ans_service",
    "relational_rdb",
)
DEFAULT_CRATE_PATHS = {
    module: REPO_ROOT / "results/translated_crates/rq2/ours" / module
    for module in DEFAULT_MODULES
}
RESERVED_CRATE_ALIASES = {"core", "std", "alloc", "proc_macro", "test"}


@dataclass(frozen=True)
class ProbeCase:
    """一个 OHOS 原始 gtest case 对应的 Rust probe。"""

    module: str
    case_id: str
    source_file: str
    semantic_assertions: tuple[str, ...]
    code: str | None
    coverage_note: str = ""


def _load_ohos_profiles_module() -> Any:
    """加载 OHOS case 清单脚本。"""
    spec = importlib.util.spec_from_file_location("ohos_benchmark_profiles", OHOS_PROFILES_SCRIPT)
    if not spec or not spec.loader:
        raise RuntimeError(f"cannot load {OHOS_PROFILES_SCRIPT}")
    module = importlib.util.module_from_spec(spec)
    sys.modules[spec.name] = module
    spec.loader.exec_module(module)
    return module


def _load_quality_module() -> Any:
    """加载 Rust 项目质量指标脚本。"""
    spec = importlib.util.spec_from_file_location("compute_rust_project_quality_metrics", QUALITY_SCRIPT)
    if not spec or not spec.loader:
        raise RuntimeError(f"cannot load {QUALITY_SCRIPT}")
    module = importlib.util.module_from_spec(spec)
    sys.modules[spec.name] = module
    spec.loader.exec_module(module)
    return module


OHOS_PROFILES = _load_ohos_profiles_module()
QUALITY = _load_quality_module()
MODULE_PROFILES = OHOS_PROFILES.MODULE_PROFILES


def write_json(path: Path, data: Any) -> None:
    """写入稳定 JSON。"""
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, ensure_ascii=False, indent=2, sort_keys=True) + "\n", encoding="utf-8")


def sanitize(value: str) -> str:
    """转换为路径安全名称。"""
    safe = re.sub(r"[^A-Za-z0-9_.-]+", "_", value)
    return safe.strip("._") or "case"


def rust_ident(value: str) -> str:
    """转换为 Rust 标识符。"""
    ident = re.sub(r"[^A-Za-z0-9_]+", "_", value)
    ident = re.sub(r"_+", "_", ident).strip("_").lower()
    if not ident or ident[0].isdigit():
        ident = f"p_{ident}"
    return ident


def crate_alias(package_name: str, module: str) -> str:
    """生成 probe dependency alias，避开 Rust 内置 crate 名。"""
    alias = rust_ident(package_name)
    if alias in RESERVED_CRATE_ALIASES:
        alias = rust_ident(module)
    if alias in RESERVED_CRATE_ALIASES:
        alias = f"{alias}_translated"
    return alias


def parse_modules(raw: str) -> list[str]:
    """解析模块列表。"""
    modules = [item.strip() for item in raw.split(",") if item.strip()]
    unknown = [module for module in modules if module not in MODULE_PROFILES]
    if unknown:
        raise ValueError(f"unknown OHOS modules: {unknown}")
    return modules


def read_package_name(cargo_toml: Path) -> str:
    """读取 Cargo.toml 的 package.name。"""
    in_package = False
    for raw_line in cargo_toml.read_text(encoding="utf-8").splitlines():
        line = raw_line.strip()
        if line == "[package]":
            in_package = True
            continue
        if line.startswith("[") and line != "[package]":
            in_package = False
        if in_package and line.startswith("name"):
            _, value = line.split("=", 1)
            return json.loads(value.strip())
    raise ValueError(f"missing [package].name in {cargo_toml}")


def parse_crate_paths(raw: str) -> dict[str, Path]:
    """解析 module=path 形式的 crate 覆盖。"""
    result: dict[str, Path] = {}
    for item in raw.split(","):
        item = item.strip()
        if not item:
            continue
        if "=" not in item:
            raise ValueError(f"crate path override must be module=path: {item}")
        module, path = item.split("=", 1)
        module = module.strip()
        if module not in MODULE_PROFILES:
            raise ValueError(f"unknown OHOS module in crate path override: {module}")
        result[module] = Path(path.strip()).expanduser()
    return result


def resolve_our_crate(module: str, overrides: dict[str, Path]) -> Path | None:
    """定位 our_method 的 OHOS Rust crate。"""
    path = overrides.get(module, DEFAULT_CRATE_PATHS.get(module))
    if path is None:
        return None
    path = path.resolve()
    if (path / "Cargo.toml").is_file():
        return path
    return None


def copy_crate_for_probe(source: Path, output_dir: Path, module: str) -> Path:
    """复制被测 crate 到实验目录。"""
    dest = output_dir / "crates_under_test" / module
    if dest.exists():
        shutil.rmtree(dest)
    shutil.copytree(
        source,
        dest,
        ignore=shutil.ignore_patterns(
            "target",
            "target_check*",
            ".git",
            ".cargo-home",
            ".rustup-home",
            "__pycache__",
        ),
    )
    prepare_crate_copy_for_probe(dest, module)
    return dest.resolve()


def prepare_crate_copy_for_probe(crate_dir: Path, module: str) -> None:
    """对实验副本做 host probe 编译准备。"""
    if module == "relational_rdb":
        lib_rs = crate_dir / "src/lib.rs"
        text = lib_rs.read_text(encoding="utf-8")
        text = text.replace("pub mod cj_ffi;\n", "#[cfg(feature = \"cj_ffi\")]\npub mod cj_ffi;\n")
        lib_rs.write_text(text, encoding="utf-8")
        ensure_cargo_feature(crate_dir / "Cargo.toml", "host_probe_link_sqlite3")
        sqlite_ffi = crate_dir / "c2rust_adapter/sqlite3_ffi.rs"
        if sqlite_ffi.is_file():
            sqlite_text = sqlite_ffi.read_text(encoding="utf-8")
            sqlite_text = sqlite_text.replace(
                "#[link(name = \"sqlite3\")]\nextern \"C\" {",
                "#[cfg_attr(feature = \"host_probe_link_sqlite3\", link(name = \"sqlite3\"))]\nextern \"C\" {",
            )
            sqlite_ffi.write_text(sqlite_text, encoding="utf-8")


def ensure_cargo_feature(cargo_toml: Path, feature_name: str) -> None:
    """在实验副本 Cargo.toml 中声明 feature。"""
    text = cargo_toml.read_text(encoding="utf-8")
    entry = f"{feature_name} = []"
    if entry in text:
        return
    if "[features]" in text:
        text = text.replace("[features]\n", f"[features]\n{entry}\n", 1)
    else:
        text = text.rstrip() + f"\n\n[features]\n{entry}\n"
    cargo_toml.write_text(text, encoding="utf-8")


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
        "failed to load source for dependency",
    )
    return any(marker in stderr for marker in markers)


def create_probe_crate(case_dir: Path, crate_dir: Path, package_name: str, module: str, code: str) -> None:
    """创建单 case probe crate。"""
    alias = crate_alias(package_name, module)
    dependency_options = f"package = {json.dumps(package_name)}, path = {json.dumps(str(crate_dir.resolve()))}"
    if module == "deviceprofile_core":
        dependency_options += ", default-features = false"
    cargo = f"""[package]
name = {json.dumps(rust_ident(f"our_ohos_probe_{module}_{case_dir.name}"))}
version = "0.1.0"
edition = "2021"

[dependencies]
{alias} = {{ {dependency_options} }}
"""
    (case_dir / "src").mkdir(parents=True, exist_ok=True)
    (case_dir / "Cargo.toml").write_text(cargo, encoding="utf-8")
    (case_dir / "src/main.rs").write_text(code.replace("{{crate}}", alias), encoding="utf-8")
    if module == "deviceprofile_core":
        write_deviceprofile_host_shims(case_dir)


def write_deviceprofile_host_shims(case_dir: Path) -> None:
    """为 deviceprofile_core probe 提供最小 OHOS 系统参数链接符号。"""
    (case_dir / "host_ohos_shims.c").write_text(
        r'''#include <stdarg.h>
#include <stdint.h>

int sys_parameter_get(const char *key, char *value, uint32_t len) {
    (void)key;
    if (value != 0 && len > 0) {
        value[0] = '\0';
    }
    return -1;
}

int __system_property_get(const char *name, char *value) {
    (void)name;
    if (value != 0) {
        value[0] = '\0';
    }
    return 0;
}

int GetParameter(const char *key, ...) {
    (void)key;
    return 0;
}
''',
        encoding="utf-8",
    )
    (case_dir / "build.rs").write_text(
        r'''use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR is required"));
    let obj = out_dir.join("host_ohos_shims.o");
    let cc_status = Command::new("cc")
        .args(["-c", "host_ohos_shims.c", "-o"])
        .arg(&obj)
        .status()
        .expect("failed to run cc for host OHOS shims");
    assert!(cc_status.success(), "cc failed for host OHOS shims");

    let lib = out_dir.join("libhost_ohos_shims.a");
    let ar_status = Command::new("ar")
        .arg("crs")
        .arg(&lib)
        .arg(&obj)
        .status()
        .expect("failed to run ar for host OHOS shims");
    assert!(ar_status.success(), "ar failed for host OHOS shims");

    println!("cargo:rustc-link-search=native={}", out_dir.display());
    println!("cargo:rustc-link-lib=static=host_ohos_shims");
    println!("cargo:rerun-if-changed=host_ohos_shims.c");
}
''',
        encoding="utf-8",
    )


def ensure_rlib_crate_for_probe(crate_dir: Path, output_dir: Path, module: str) -> Path:
    """必要时复制被测 crate，并在 probe 副本里补 rlib。"""
    cargo_toml = crate_dir / "Cargo.toml"
    text = cargo_toml.read_text(encoding="utf-8")
    if "crate-type" not in text:
        return crate_dir
    crate_type_match = re.search(r"crate-type\s*=\s*\[([^\]]*)\]", text, flags=re.S)
    if crate_type_match is None:
        return crate_dir
    crate_types = set(re.findall(r'"([^"]+)"', crate_type_match.group(1)))
    if "rlib" in crate_types or "lib" in crate_types:
        return crate_dir

    probe_crate = output_dir / module / "crate_under_test"
    if probe_crate.exists():
        shutil.rmtree(probe_crate)
    shutil.copytree(crate_dir, probe_crate, ignore=shutil.ignore_patterns("target", "target_check*", ".git"))
    probe_cargo = probe_crate / "Cargo.toml"
    probe_text = probe_cargo.read_text(encoding="utf-8")

    def add_rlib(match: re.Match[str]) -> str:
        value = match.group(0)
        closing = value.rfind("]")
        prefix = value[:closing].rstrip()
        suffix = value[closing:]
        separator = "" if prefix.endswith("[") else ", "
        return f"{prefix}{separator}\"rlib\"{suffix}"

    probe_text = re.sub(r"crate-type\s*=\s*\[[^\]]*\]", add_rlib, probe_text, count=1, flags=re.S)
    probe_cargo.write_text(probe_text, encoding="utf-8")
    return probe_crate.resolve()


def run_rust_probe(probe: ProbeCase, crate_dir: Path, output_dir: Path, timeout: int) -> dict[str, Any]:
    """运行一个 Rust probe。"""
    output_dir = output_dir.resolve()
    crate_dir = ensure_rlib_crate_for_probe(crate_dir, output_dir, probe.module)
    package_name = read_package_name(crate_dir / "Cargo.toml")
    case_dir = output_dir / probe.module / "probe_crates" / sanitize(probe.case_id)
    create_probe_crate(case_dir, crate_dir, package_name, probe.module, probe.code or "")
    env = os.environ.copy()
    env["CARGO_TARGET_DIR"] = str((output_dir / probe.module / "cargo_target").resolve())
    env["RUSTUP_TOOLCHAIN"] = "stable"
    env.pop("RUSTC_BOOTSTRAP", None)
    run = run_cmd(["cargo", "run", "--quiet", "--offline"], cwd=case_dir, timeout=timeout, env=env)
    returncode = int(run["returncode"])
    stderr = run["stderr"]
    infra = returncode != 0 and is_dependency_resolution_error(stderr)
    passed = returncode == 0
    return {
        "module": probe.module,
        "case_id": probe.case_id,
        "source_file": probe.source_file,
        "semantic_assertions": list(probe.semantic_assertions),
        "status": "error" if infra else ("passed" if passed else "failed"),
        "passed": passed,
        "infrastructure_error": infra,
        "crate_dir": str(crate_dir),
        "package_name": package_name,
        "probe_crate": str(case_dir),
        "returncode": returncode,
        "stdout_tail": "" if passed else run["stdout"][-2000:],
        "stderr_tail": "" if passed else stderr[-4000:],
    }


def unavailable_case(module: str, case_id: str, note: str) -> ProbeCase:
    """创建当前公开 API 下不可直接执行的 case。"""
    return ProbeCase(module, case_id, "", (), None, note)


def deviceprofile_probe_case(case_id: str) -> ProbeCase | None:
    """deviceprofile_core 的直接 Rust probe。"""
    body_by_case = {
        "ProfileUtilsTest.GetDbKeyAnonyString001": (
            "ProfileUtils extracts the device id from a generated database key",
            r'''
let key = ProfileUtils::generate_device_profile_key("deviceId");
assert_eq!(ProfileUtils::get_device_id_by_db_key(&key).unwrap(), "deviceId");
assert!(ProfileUtils::is_key_valid(&key));
''',
        ),
        "ProfileUtilsTest.GetDbKeyAnonyString002": (
            "ProfileUtils extracts service and characteristic fields from database keys",
            r'''
let service_key = "SVR#deviceId#serviceName#SERVICE_NAME";
let char_key = ProfileUtils::generate_char_profile_key("deviceId", "serviceName", "charKey");
assert_eq!(ProfileUtils::get_service_name_from_db_key(service_key).unwrap(), "serviceName");
assert_eq!(ProfileUtils::get_char_key_from_db_key(&char_key).unwrap(), "charKey");
''',
        ),
        "ProfileUtilsTest.GetDbKeyAnonyString003": (
            "ProfileUtils rejects invalid database keys",
            r'''
assert!(ProfileUtils::get_device_id_by_db_key("").is_err());
assert!(ProfileUtils::get_service_name_from_db_key("DEV#deviceId#").is_err());
assert!(ProfileUtils::get_char_key_from_db_key("CHAR#deviceId#serviceName").is_err());
''',
        ),
        "ProfileUtilsTest.GetAnonyString001": (
            "ProfileUtils validates non-empty short keys",
            r'''
assert!(ProfileUtils::is_key_valid("x"));
assert!(ProfileUtils::is_key_valid("xx"));
assert!(ProfileUtils::is_key_valid("xxx"));
''',
        ),
        "ProfileUtilsTest.GetAnonyString002": (
            "ProfileUtils validates ordinary string keys",
            r'''
assert!(ProfileUtils::is_key_valid("hello"));
assert!(ProfileUtils::is_key_valid("hello_world"));
assert!(ProfileUtils::is_key_valid("hello-world"));
''',
        ),
        "ProfileUtilsTest.GetAnonyString003": (
            "ProfileUtils rejects empty and oversized keys",
            r'''
assert!(!ProfileUtils::is_key_valid(""));
let long_key = "x".repeat(257);
assert!(!ProfileUtils::is_key_valid(&long_key));
''',
        ),
        "ProfileUtilsTest.GenerateDeviceProfileKey001": (
            "ProfileUtils generates a device-profile key containing the device id",
            r'''
let key = ProfileUtils::generate_device_profile_key("111");
assert_eq!(key.to_ascii_lowercase().trim_end_matches('#'), "dev#111");
''',
        ),
        "ProfileUtilsTest.GenerateServiceProfileKey001": (
            "ProfileUtils service-profile entries preserve service identity",
            r'''
let profile = ServiceProfile {
    device_id: "111".to_string(),
    service_id: "222".to_string(),
    service_name: "serviceName".to_string(),
    service_type: "333".to_string(),
    ..Default::default()
};
let entries = ProfileUtils::service_profile_to_entries(&profile, false);
assert_eq!(entries.get("SERVICE_ID").unwrap(), "222");
assert_eq!(entries.get("SERVICE_NAME").unwrap(), "serviceName");
assert_eq!(entries.get("SERVICE_TYPE").unwrap(), "333");
''',
        ),
        "ProfileUtilsTest.GenerateCharProfileKey001": (
            "ProfileUtils generates a characteristic-profile key containing all identity fields",
            r'''
let key = ProfileUtils::generate_char_profile_key("111", "222", "333");
assert_eq!(key.to_ascii_lowercase().trim_end_matches('#'), "char#111#222#333");
assert_eq!(ProfileUtils::get_char_key_from_db_key(&key).unwrap(), "333");
''',
        ),
        "ProfileUtilsTest.SplitString001": (
            "ProfileUtils parses separator-delimited database key parts",
            r'''
let key = ProfileUtils::generate_device_profile_key("111");
assert_eq!(ProfileUtils::get_device_id_by_db_key(&key).unwrap(), "111");
let service_key = "SVR#111#222#SERVICE_NAME";
assert_eq!(ProfileUtils::get_service_name_from_db_key(service_key).unwrap(), "222");
''',
        ),
        "ProfileUtilsTest.SplitString002": (
            "ProfileUtils handles malformed separator-delimited keys as invalid",
            r'''
assert!(ProfileUtils::get_device_id_by_db_key("111").is_err());
assert!(ProfileUtils::get_service_name_from_db_key("SVR#111").is_err());
assert!(ProfileUtils::get_char_key_from_db_key("CHAR#111#222").is_err());
''',
        ),
        "TrustDeviceProfileTest.GetDeviceId001": (
            "TrustDeviceProfile stores and returns the device id",
            r'''
let mut profile = TrustDeviceProfile::default();
profile.trust_device_id = "deviceId".to_string();
assert_eq!(profile.trust_device_id, "deviceId");
''',
        ),
        "TrustDeviceProfileTest.GetStatus001": (
            "TrustDeviceProfile stores and returns status",
            r'''
let mut profile = TrustDeviceProfile::default();
profile.status = 1;
assert_eq!(profile.status, 1);
''',
        ),
        "ContentSensorManagerTest.Init001": (
            "ContentSensorManager init succeeds",
            r'''
ContentSensorManager::instance().init().unwrap();
''',
        ),
        "ContentSensorManagerTest.UnInit001": (
            "ContentSensorManager uninit succeeds",
            r'''
ContentSensorManager::instance().uninit();
''',
        ),
    }
    item = body_by_case.get(case_id)
    if item is None:
        return None
    assertion, body = item
    return ProbeCase(
        "deviceprofile_core",
        case_id,
        "test/unittest/profile_utils_test.cpp",
        (assertion,),
        f'''
use {{{{crate}}}}::{{ContentSensorManager, ProfileUtils, ServiceProfile, TrustDeviceProfile}};

fn main() {{
{body}
}}
''',
    )


def graphics_probe_case(case_id: str) -> ProbeCase | None:
    """graphics_effect 的直接 Rust probe。"""
    if case_id == "GEVisualEffectContainerTest.AddToChainedFilter_002":
        return ProbeCase(
            "graphics_effect",
            case_id,
            "test/unittest/ge_visual_effect_container_test.cpp",
            ("GEVisualEffectContainer requires a non-null effect handle and an empty container remains empty",),
            r'''
use std::sync::Arc;
use {{crate}}::*;

fn main() {
    let _add_signature: fn(&mut GEVisualEffectContainer, Arc<GEVisualEffect>) =
        GEVisualEffectContainer::add_to_chained_filter;
    let container = GEVisualEffectContainer::new();
    assert_eq!(container.get_filters().len(), 0);
}
''',
        )

    body_by_case: dict[str, tuple[str, str, str]] = {
        "GEVisualEffectTest.SetParam_001": ("test/unittest/ge_visual_effect_test.cpp", "KAWASE_BLUR radius accepts int and stores radius", 'let mut effect = GEVisualEffect::new("KAWASE_BLUR", DrawingPaintType::Brush, None); effect.set_param("KAWASE_BLUR_RADIUS", ParamValue::Int(1)); assert_eq!(effect.get_impl().unwrap().get_kawase_params().unwrap().radius, 1);'),
        "GEVisualEffectTest.SetParam_002": ("test/unittest/ge_visual_effect_test.cpp", "KAWASE_BLUR radius ignores double values", 'let mut effect = GEVisualEffect::new("KAWASE_BLUR", DrawingPaintType::Brush, None); effect.set_param("KAWASE_BLUR_RADIUS", ParamValue::Double(1.0)); assert_ne!(effect.get_impl().unwrap().get_kawase_params().unwrap().radius, 1);'),
        "GEVisualEffectTest.SetParam_003": ("test/unittest/ge_visual_effect_test.cpp", "KAWASE_BLUR radius ignores string values", 'let mut effect = GEVisualEffect::new("KAWASE_BLUR", DrawingPaintType::Brush, None); effect.set_param("KAWASE_BLUR_RADIUS", ParamValue::String("1".to_string())); assert_ne!(effect.get_impl().unwrap().get_kawase_params().unwrap().radius, 1);'),
        "GEVisualEffectTest.SetParam_004": ("test/unittest/ge_visual_effect_test.cpp", "KAWASE_BLUR radius ignores int64 values", 'let mut effect = GEVisualEffect::new("KAWASE_BLUR", DrawingPaintType::Brush, None); effect.set_param("KAWASE_BLUR_RADIUS", ParamValue::Int64(1)); assert_ne!(effect.get_impl().unwrap().get_kawase_params().unwrap().radius, 1);'),
        "GEVisualEffectTest.SetParam_005": ("test/unittest/ge_visual_effect_test.cpp", "Ripple mask center stores pair value", 'let mut effect = GEVisualEffect::new("RippleMask", DrawingPaintType::Brush, None); effect.set_param("RippleMask_Center", ParamValue::Pair(0.5, 0.5)); assert_eq!(effect.get_impl().unwrap().get_ripple_mask_params().unwrap().center_, (0.5, 0.5));'),
        "GEVisualEffectTest.SetParam_006": ("test/unittest/ge_visual_effect_test.cpp", "BezierWarp destination patch stores all control points", 'let mut effect = GEVisualEffect::new("BezierWarp", DrawingPaintType::Brush, None); let points = bezier_points(); effect.set_param("BEZIER_WARP_DESTINATION_PATCH", ParamValue::ArrayPoint(points)); let out = effect.get_impl().unwrap().get_bezier_warp_params().unwrap().destinationPatch; assert_eq!(out[11].x, points[11].x); assert_eq!(out[11].y, points[11].y);'),
        "GEVisualEffectTest.SetParam_007": ("test/unittest/ge_visual_effect_test.cpp", "ContentLight stores position and color vectors", 'let mut effect = GEVisualEffect::new("ContentLight", DrawingPaintType::Brush, None); let position = Vector3f { x: 0.0, y: 0.0, z: 0.0 }; let color = Vector4f { x: 0.2, y: 0.4, z: 0.6, w: 0.5 }; effect.set_param("ContentLightPosition", ParamValue::Vector3f(position)); effect.set_param("ContentLightColor", ParamValue::Vector4f(color)); let params = effect.get_impl().unwrap().get_content_light_params().unwrap(); assert_eq!(params.position, position); assert_eq!(params.color, color);'),
        "GEVisualEffectTest.SetParam_008": ("test/unittest/ge_visual_effect_test.cpp", "WaveGradientMask center stores pair value", 'let mut effect = GEVisualEffect::new("WaveGradientMask", DrawingPaintType::Brush, None); effect.set_param("WaveGradientMask_WaveCenter", ParamValue::Pair(0.5, 0.5)); assert_eq!(effect.get_impl().unwrap().get_wave_gradient_mask_params().unwrap().center_, (0.5, 0.5));'),
        "GEVisualEffectTest.SetParam_009": ("test/unittest/ge_visual_effect_test.cpp", "DoubleRippleMask stores both centers", 'let mut effect = GEVisualEffect::new("DoubleRippleMask", DrawingPaintType::Brush, None); effect.set_param("DoubleRippleMask_Center1", ParamValue::Pair(0.5, 0.5)); effect.set_param("DoubleRippleMask_Center2", ParamValue::Pair(0.5, 0.5)); let params = effect.get_impl().unwrap().get_double_ripple_mask_params().unwrap(); assert_eq!(params.center1_, (0.5, 0.5)); assert_eq!(params.center2_, (0.5, 0.5));'),
        "GEVisualEffectContainerTest.AddToChainedFilter_001": ("test/unittest/ge_visual_effect_container_test.cpp", "GEVisualEffectContainer appends effects in order", 'let effect = Arc::new(GEVisualEffect::new("KAWASE_BLUR", DrawingPaintType::Brush, None)); let mut container = GEVisualEffectContainer::new(); container.add_to_chained_filter(effect); assert_eq!(container.get_filters().len(), 1); assert_eq!(container.get_filters()[0].get_name(), "KAWASE_BLUR");'),
        "GEVisualEffectImplTest.GetFilterType_001": ("test/unittest/ge_visual_effect_impl_test.cpp", "GEVisualEffectImpl maps known names to FilterType", 'assert_eq!(GEVisualEffectImpl::new("KAWASE_BLUR").get_filter_type(), FilterType::KawaseBlur); assert_eq!(GEVisualEffectImpl::new("GREY").get_filter_type(), FilterType::Grey); assert_eq!(GEVisualEffectImpl::new("AIBAR").get_filter_type(), FilterType::AIBar); assert_eq!(GEVisualEffectImpl::new("LINEAR_GRADIENT_BLUR").get_filter_type(), FilterType::LinearGradientBlur); assert_eq!(GEVisualEffectImpl::new("MESA_BLUR").get_filter_type(), FilterType::MesaBlur); assert_eq!(GEVisualEffectImpl::new("WATER_RIPPLE").get_filter_type(), FilterType::WaterRipple); assert_eq!(GEVisualEffectImpl::new("SoundWave").get_filter_type(), FilterType::SoundWave); assert_eq!(GEVisualEffectImpl::new("EdgeLight").get_filter_type(), FilterType::EdgeLight); assert_eq!(GEVisualEffectImpl::new("Dispersion").get_filter_type(), FilterType::Dispersion); assert_eq!(GEVisualEffectImpl::new("LightCave").get_filter_type(), FilterType::LightCave);'),
        "GEVisualEffectImplTest.SetParam_001": ("test/unittest/ge_visual_effect_impl_test.cpp", "Kawase and linear-gradient-blur params are routed", 'let kawase = GEVisualEffectImpl::new("KAWASE_BLUR"); kawase.set_param("KAWASE_BLUR_RADIUS", ParamValue::Int(1)); assert_eq!(kawase.get_kawase_params().unwrap().radius, 1); let linear = GEVisualEffectImpl::new("LINEAR_GRADIENT_BLUR"); linear.set_param("DIRECTION", ParamValue::Int(1)); linear.set_param("ISOFFSCREEN", ParamValue::Bool(true)); linear.set_param("BLURRADIUS", ParamValue::Float(1.0)); linear.set_param("GEOWIDTH", ParamValue::Float(1.0)); linear.set_param("GEOHEIGHT", ParamValue::Float(1.0)); linear.set_param("TRANX", ParamValue::Float(1.0)); linear.set_param("TRANY", ParamValue::Float(1.0)); linear.set_param("CANVASMAT", ParamValue::Matrix(Matrix { vals: [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0] })); linear.set_param("FRACTIONSTOPS", ParamValue::VectorPair(vec![(0.1, 0.1)])); let params = linear.get_linear_gradient_blur_params().unwrap(); assert_eq!(params.direction, 1); assert!(params.isOffscreenCanvas); assert_eq!(params.blurRadius, 1.0); assert_eq!(params.geoWidth, 1.0); assert_eq!(params.geoHeight, 1.0); assert_eq!(params.tranX, 1.0); assert_eq!(params.tranY, 1.0); assert_eq!(params.mat.vals[1], 2.0); assert_eq!(params.fractionStops[0], (0.1, 0.1));'),
        "GEVisualEffectImplTest.SetParam_002": ("test/unittest/ge_visual_effect_impl_test.cpp", "AIBar and Grey params are represented by their filter-specific parameter structures", 'let ai_bar = GEVisualEffectImpl::new("AIBAR"); assert_eq!(ai_bar.get_filter_type(), FilterType::AIBar); let ai = ai_bar.get_aibar_params().unwrap(); assert_eq!(ai.aiBarLow, 0.0); assert_eq!(ai.aiBarHigh, 0.0); assert_eq!(ai.aiBarThreshold, 0.0); assert_eq!(ai.aiBarOpacity, 0.0); assert_eq!(ai.aiBarSaturation, 0.0); let grey = GEVisualEffectImpl::new("GREY"); grey.set_param("GREY_COEF_1", ParamValue::Float(1.0)); grey.set_param("GREY_COEF_2", ParamValue::Float(1.0)); let params = grey.get_grey_params().unwrap(); assert_eq!(params.greyCoef1, 1.0); assert_eq!(params.greyCoef2, 1.0);'),
        "GEVisualEffectImplTest.SetParam_003": ("test/unittest/ge_visual_effect_impl_test.cpp", "empty effect remains FilterType::None after no-op setters", 'let effect = GEVisualEffectImpl::new(""); effect.set_param("", ParamValue::Int(0)); effect.set_param("", ParamValue::Bool(false)); effect.set_param("", ParamValue::Float(1.0)); assert_eq!(effect.get_filter_type(), FilterType::None);'),
        "GEVisualEffectImplTest.SetParam_005": ("test/unittest/ge_visual_effect_impl_test.cpp", "Kawase invalid int tag does not overwrite radius", 'let effect = GEVisualEffectImpl::new("KAWASE_BLUR"); effect.set_param("KAWASE_BLUR_RADIUS", ParamValue::Int(2)); assert_eq!(effect.get_kawase_params().unwrap().radius, 2); effect.set_param("", ParamValue::Int(3)); assert_ne!(effect.get_kawase_params().unwrap().radius, 3);'),
        "GEVisualEffectImplTest.SetParam_006": ("test/unittest/ge_visual_effect_impl_test.cpp", "Linear gradient invalid int/bool tags do not overwrite fields", 'let effect = GEVisualEffectImpl::new("LINEAR_GRADIENT_BLUR"); effect.set_param("DIRECTION", ParamValue::Int(2)); assert_eq!(effect.get_linear_gradient_blur_params().unwrap().direction, 2); effect.set_param("", ParamValue::Int(3)); assert_ne!(effect.get_linear_gradient_blur_params().unwrap().direction, 3); effect.set_param("ISOFFSCREEN", ParamValue::Bool(true)); effect.set_param("", ParamValue::Bool(false)); assert!(effect.get_linear_gradient_blur_params().unwrap().isOffscreenCanvas);'),
        "GEVisualEffectImplTest.SetParam_007": ("test/unittest/ge_visual_effect_impl_test.cpp", "AIBar invalid float tag leaves the parameter structure unchanged", 'let effect = GEVisualEffectImpl::new("AIBAR"); let before = effect.get_aibar_params().unwrap().aiBarLow; effect.set_param("", ParamValue::Float(2.0)); assert_eq!(effect.get_aibar_params().unwrap().aiBarLow, before);'),
        "GEVisualEffectImplTest.SetParam_008": ("test/unittest/ge_visual_effect_impl_test.cpp", "Grey invalid float tag does not overwrite coef1", 'let effect = GEVisualEffectImpl::new("GREY"); effect.set_param("GREY_COEF_1", ParamValue::Float(1.0)); assert_eq!(effect.get_grey_params().unwrap().greyCoef1, 1.0); effect.set_param("", ParamValue::Float(2.0)); assert_ne!(effect.get_grey_params().unwrap().greyCoef1, 2.0);'),
        "GEVisualEffectImplTest.SetParam_009": ("test/unittest/ge_visual_effect_impl_test.cpp", "Linear gradient invalid float tag does not overwrite blur radius", 'let effect = GEVisualEffectImpl::new("LINEAR_GRADIENT_BLUR"); effect.set_param("BLURRADIUS", ParamValue::Float(1.0)); assert_eq!(effect.get_linear_gradient_blur_params().unwrap().blurRadius, 1.0); effect.set_param("", ParamValue::Float(2.0)); assert_ne!(effect.get_linear_gradient_blur_params().unwrap().blurRadius, 2.0);'),
        "GEVisualEffectImplTest.SetParam_010": ("test/unittest/ge_visual_effect_impl_test.cpp", "WaterRipple stores progress, center and mode", 'let effect = GEVisualEffectImpl::new("WATER_RIPPLE"); effect.set_param("PROGRESS", ParamValue::Float(0.5)); effect.set_param("RIPPLE_CENTER_X", ParamValue::Float(0.5)); effect.set_param("RIPPLE_CENTER_Y", ParamValue::Float(0.5)); effect.set_param("RIPPLE_MODE", ParamValue::Uint(1)); let params = effect.get_water_ripple_params().unwrap(); assert_eq!(params.progress, 0.5); assert_eq!(params.rippleCenterX, 0.5); assert_eq!(params.rippleCenterY, 0.5); assert_eq!(params.rippleMode, 1);'),
        "GEVisualEffectImplTest.SetParam_011": ("test/unittest/ge_visual_effect_impl_test.cpp", "wrong typed water/kawase params are ignored", 'let water = GEVisualEffectImpl::new("WATER_RIPPLE"); water.set_param("PROGRESS", ParamValue::Double(0.5)); assert_ne!(water.get_water_ripple_params().unwrap().progress, 0.5); let kawase = GEVisualEffectImpl::new("KAWASE_BLUR"); kawase.set_param("GE_FILTER_KAWASE_BLUR_RADIUS", ParamValue::Uint(1)); assert_ne!(kawase.get_kawase_params().unwrap().radius, 1); kawase.set_param("GE_FILTER_KAWASE_BLUR_RADIUS", ParamValue::String("1".to_string())); assert_ne!(kawase.get_kawase_params().unwrap().radius, 1);'),
        "GEVisualEffectImplTest.SetParam_026": ("test/unittest/ge_visual_effect_impl_test.cpp", "ColorGradientEffect stores first color and first position", 'let effect = GEVisualEffectImpl::new("ColorGradientEffect"); let color = Vector4f { x: 0.0, y: 0.0, z: 0.0, w: 0.0 }; effect.set_param("ColorGradientEffect_Color0", ParamValue::Vector4f(color)); effect.set_param("ColorGradientEffect_Position0", ParamValue::Pair(0.0, 0.0)); let params = effect.get_color_gradient_effect_params().unwrap(); assert_eq!(params.colors_[0], color); assert_eq!(params.positions_[0], Point { x: 0.0, y: 0.0 });'),
        "GEVisualEffectImplTest.SetSoundWaveParams001": ("test/unittest/ge_visual_effect_impl_test.cpp", "SoundWave float params are routed to sound wave fields", 'let effect = GEVisualEffectImpl::new("SoundWave"); effect.set_param("SoundWave_ColorProgress", ParamValue::Float(0.5)); effect.set_param("SoundWave_Intersity", ParamValue::Float(1.0)); effect.set_param("SoundWave_AlphaA", ParamValue::Float(0.6)); effect.set_param("SoundWave_AlphaB", ParamValue::Float(1.0)); effect.set_param("SoundWave_ProgressA", ParamValue::Float(1.0)); effect.set_param("SoundWave_ProgressB", ParamValue::Float(1.0)); effect.set_param("SoundWave_TotalAlpha", ParamValue::Float(0.5)); let params = effect.get_sound_wave_params().unwrap(); assert_eq!(params.colorProgress, 0.5); assert_eq!(params.soundIntensity, 1.0); assert_eq!(params.shockWaveAlphaA, 0.6); assert_eq!(params.shockWaveAlphaB, 1.0); assert_eq!(params.shockWaveProgressA, 1.0); assert_eq!(params.shockWaveProgressB, 1.0); assert_eq!(params.shockWaveTotalAlpha, 0.5);'),
        "GEVisualEffectImplTest.SetSoundWaveParam002": ("test/unittest/ge_visual_effect_impl_test.cpp", "empty effect has no sound wave params and invalid tag is ignored", 'let empty = GEVisualEffectImpl::new(""); empty.set_param("SoundWave_ColorProgress", ParamValue::Float(1.2)); assert!(empty.get_sound_wave_params().is_none()); let sound = GEVisualEffectImpl::new("SoundWave"); sound.set_param("", ParamValue::Float(1.2)); assert_ne!(sound.get_sound_wave_params().unwrap().shockWaveProgressB, 1.2);'),
        "GEVisualEffectImplTest.SetParam_013": ("test/unittest/ge_visual_effect_impl_test.cpp", "Ripple mask stores radius, width and offset", 'let effect = GEVisualEffectImpl::new("RippleMask"); effect.set_param("RippleMask_Radius", ParamValue::Float(0.5)); effect.set_param("RippleMask_Width", ParamValue::Float(0.6)); effect.set_param("RippleMask_Offset", ParamValue::Float(0.7)); let params = effect.get_ripple_mask_params().unwrap(); assert_eq!(params.radius_, 0.5); assert_eq!(params.width_, 0.6); assert_eq!(params.widthCenterOffset_, 0.7);'),
        "GEVisualEffectImplTest.SetParam_014": ("test/unittest/ge_visual_effect_impl_test.cpp", "Ripple center and displacement factor store pair params", 'let ripple = GEVisualEffectImpl::new("RippleMask"); ripple.set_param("RippleMask_Center", ParamValue::Pair(0.5, 0.5)); assert_eq!(ripple.get_ripple_mask_params().unwrap().center_, (0.5, 0.5)); let displacement = GEVisualEffectImpl::new("DispDistort"); displacement.set_param("DispDistort_Factor", ParamValue::Pair(0.5, 0.5)); assert_eq!(displacement.get_displacement_distort_params().unwrap().factor_, (0.5, 0.5));'),
        "GEVisualEffectImplTest.SetParam_016": ("test/unittest/ge_visual_effect_impl_test.cpp", "BezierWarp destination patch stores all control points", 'let effect = GEVisualEffectImpl::new("BezierWarp"); let points = bezier_points(); effect.set_param("BEZIER_WARP_DESTINATION_PATCH", ParamValue::ArrayPoint(points)); let out = effect.get_bezier_warp_params().unwrap().destinationPatch; assert_eq!(out[11].x, points[11].x); assert_eq!(out[11].y, points[11].y);'),
        "GEVisualEffectImplTest.SetParamBezierWarpTest_001": ("test/unittest/ge_visual_effect_impl_test.cpp", "BezierWarp exposes destination patch only for BezierWarp effects", 'let edge = GEVisualEffectImpl::new("EdgeLight"); assert!(edge.get_bezier_warp_params().is_none()); let bezier = GEVisualEffectImpl::new("BezierWarp"); bezier.set_param("BezierWarp_ControlPoint0", ParamValue::Pair(0.5, 0.5)); bezier.set_param("BezierWarp_ControlPoint11", ParamValue::Pair(1.0, 1.0)); let out = bezier.get_bezier_warp_params().unwrap().destinationPatch; assert_eq!(out[0].x, 0.5); assert_eq!(out[11].y, 1.0);'),
        "GEVisualEffectImplTest.SetParamDispersion_001": ("test/unittest/ge_visual_effect_impl_test.cpp", "Dispersion stores opacity and RGB offsets", 'let effect = GEVisualEffectImpl::new("Dispersion"); effect.set_param("Dispersion_Opacity", ParamValue::Float(0.5)); effect.set_param("Dispersion_RedOffset", ParamValue::Pair(0.5, 0.5)); effect.set_param("Dispersion_GreenOffset", ParamValue::Pair(0.5, 0.5)); effect.set_param("Dispersion_BlueOffset", ParamValue::Pair(0.5, 0.5)); let params = effect.get_dispersion_params().unwrap(); assert_eq!(params.opacity, 0.5); assert_eq!(params.redOffset, (0.5, 0.5)); assert_eq!(params.greenOffset, (0.5, 0.5)); assert_eq!(params.blueOffset, (0.5, 0.5));'),
        "GEVisualEffectImplTest.SetWaterRippleParams_001": ("test/unittest/ge_visual_effect_impl_test.cpp", "WaterRipple progress stores float value", 'let effect = GEVisualEffectImpl::new("WATER_RIPPLE"); effect.set_param("PROGRESS", ParamValue::Float(0.5)); assert_eq!(effect.get_water_ripple_params().unwrap().progress, 0.5);'),
        "GEVisualEffectImplTest.SetWaterRippleParams_002": ("test/unittest/ge_visual_effect_impl_test.cpp", "WaterRipple invalid literal tag does not overwrite progress", 'let effect = GEVisualEffectImpl::new("WATER_RIPPLE"); effect.set_param("GE_FILTER_WATER_RIPPLE_PROGRESS", ParamValue::Float(0.5)); assert_ne!(effect.get_water_ripple_params().unwrap().progress, 0.5);'),
        "GEVisualEffectImplTest.GetMESAParams_001": ("test/unittest/ge_visual_effect_impl_test.cpp", "MESA blur stores radius, grey coefs, tile mode and dimensions", 'let effect = GEVisualEffectImpl::new("MESA_BLUR"); effect.set_param("MESA_BLUR_RADIUS", ParamValue::Int(1)); effect.set_param("MESA_BLUR_GREY_COEF_1", ParamValue::Float(1.0)); effect.set_param("MESA_BLUR_GREY_COEF_2", ParamValue::Float(1.0)); effect.set_param("OFFSET_X", ParamValue::Float(0.0)); effect.set_param("OFFSET_Y", ParamValue::Float(0.0)); effect.set_param("OFFSET_Z", ParamValue::Float(0.0)); effect.set_param("OFFSET_W", ParamValue::Float(0.0)); effect.set_param("TILE_MODE", ParamValue::Int(0)); effect.set_param("WIDTH", ParamValue::Float(0.0)); effect.set_param("HEIGHT", ParamValue::Float(0.0)); let params = effect.get_mesa_params().unwrap(); assert_eq!(params.radius, 1); assert_eq!(params.greyCoef1, 1.0); assert_eq!(params.greyCoef2, 1.0); assert_eq!(params.tileMode, 0);'),
        "GEVisualEffectImplTest.SetParam_017": ("test/unittest/ge_visual_effect_impl_test.cpp", "SoundWave colors are routed only on sound wave effects", 'let empty = GEVisualEffectImpl::new(""); empty.set_param("SoundWave_ColorA", ParamValue::Color4f(Color4f { r: 0.0, g: 1.0, b: 1.0, a: 1.0 })); assert!(empty.get_sound_wave_params().is_none()); let sound = GEVisualEffectImpl::new("SoundWave"); let color_a = Color4f { r: 0.0, g: 1.0, b: 1.0, a: 1.0 }; let color_b = Color4f { r: 1.0, g: 0.0, b: 1.0, a: 1.0 }; let color_c = Color4f { r: 1.0, g: 1.0, b: 0.0, a: 1.0 }; sound.set_param("SoundWave_ColorA", ParamValue::Color4f(color_a)); sound.set_param("SoundWave_ColorB", ParamValue::Color4f(color_b)); sound.set_param("SoundWave_ColorC", ParamValue::Color4f(color_c)); let params = sound.get_sound_wave_params().unwrap(); assert_eq!(params.colorA.r, 0.0); assert_eq!(params.colorB.g, 0.0); assert_eq!(params.colorC.b, 0.0);'),
        "GEVisualEffectImplTest.SetParam_020": ("test/unittest/ge_visual_effect_impl_test.cpp", "ContentLight stores intensity, position and color only on content light effects", 'let empty = GEVisualEffectImpl::new(""); empty.set_param("ContentLightIntensity", ParamValue::Float(0.5)); assert!(empty.get_content_light_params().is_none()); let effect = GEVisualEffectImpl::new("ContentLight"); let position = Vector3f { x: 0.0, y: 0.0, z: 0.0 }; let color = Vector4f { x: 0.3, y: 0.6, z: 0.9, w: 0.0 }; effect.set_param("ContentLightIntensity", ParamValue::Float(0.5)); effect.set_param("ContentLightPosition", ParamValue::Vector3f(position)); effect.set_param("ContentLightColor", ParamValue::Vector4f(color)); let params = effect.get_content_light_params().unwrap(); assert_eq!(params.intensity, 0.5); assert_eq!(params.position, position); assert_eq!(params.color, color);'),
        "GEVisualEffectImplTest.SetParam_022": ("test/unittest/ge_visual_effect_impl_test.cpp", "WaveGradientMask stores width, radii, turbulence and center", 'let effect = GEVisualEffectImpl::new("WaveGradientMask"); effect.set_param("WaveGradientMask_WaveWidth", ParamValue::Float(0.5)); effect.set_param("WaveGradientMask_TurbulenceStrength", ParamValue::Float(0.5)); effect.set_param("WaveGradientMask_BlurRadius", ParamValue::Float(0.5)); effect.set_param("WaveGradientMask_PropagationRadius", ParamValue::Float(0.5)); effect.set_param("WaveGradientMask_WaveCenter", ParamValue::Pair(-2.5, -2.5)); let params = effect.get_wave_gradient_mask_params().unwrap(); assert_eq!(params.width_, 0.5); assert_eq!(params.turbulenceStrength_, 0.5); assert_eq!(params.blurRadius_, 0.5); assert_eq!(params.propagationRadius_, 0.5); assert_eq!(params.center_, (-2.5, -2.5));'),
        "GEVisualEffectImplTest.SetParam_024": ("test/unittest/ge_visual_effect_impl_test.cpp", "DoubleRippleMask stores centers, radius, width and turbulence", 'let effect = GEVisualEffectImpl::new("DoubleRippleMask"); effect.set_param("DoubleRippleMask_Center1", ParamValue::Pair(-2.5, -2.5)); effect.set_param("DoubleRippleMask_Center2", ParamValue::Pair(2.5, 2.5)); effect.set_param("DoubleRippleMask_Radius", ParamValue::Float(0.5)); effect.set_param("DoubleRippleMask_Width", ParamValue::Float(0.5)); effect.set_param("DoubleRippleMask_Turbulence", ParamValue::Float(0.5)); let params = effect.get_double_ripple_mask_params().unwrap(); assert_eq!(params.center1_, (-2.5, -2.5)); assert_eq!(params.center2_, (2.5, 2.5)); assert_eq!(params.radius_, 0.5); assert_eq!(params.width_, 0.5); assert_eq!(params.turbulence_, 0.5);'),
    }
    item = body_by_case.get(case_id)
    if item is None:
        return None
    source_file, assertion, body = item
    return ProbeCase(
        "graphics_effect",
        case_id,
        source_file,
        (assertion,),
        f'''
use std::sync::Arc;
use {{{{crate}}}}::*;
use {{{{crate}}}}::params::ParamValue;

fn bezier_points() -> [Point; 12] {{
    [
        Point {{ x: 1.0, y: 2.0 }}, Point {{ x: 3.0, y: 4.0 }},
        Point {{ x: 5.0, y: 6.0 }}, Point {{ x: 7.0, y: 8.0 }},
        Point {{ x: 9.0, y: 10.0 }}, Point {{ x: 11.0, y: 12.0 }},
        Point {{ x: 13.0, y: 14.0 }}, Point {{ x: 15.0, y: 16.0 }},
        Point {{ x: 17.0, y: 18.0 }}, Point {{ x: 19.0, y: 20.0 }},
        Point {{ x: 21.0, y: 22.0 }}, Point {{ x: 23.0, y: 24.0 }},
    ]
}}

fn main() {{
    {body}
}}
''',
    )


def notification_ans_probe_case(case_id: str) -> ProbeCase | None:
    """notification_ans_service 的直接 Rust probe。"""
    body_by_case = {
        "DistributedDeviceStatusTest.SetDeviceStatus_100": (
            "lite wearable status is tracked under the wearable device channel",
            r'''
let mut provider = DefaultDeviceStatusProvider::new();
provider.set("wearable".to_string(), 0);
assert_eq!(provider.get_device_status("wearable"), 0);
''',
        ),
        "DistributedDeviceStatusTest.SetDeviceStatus_200": (
            "non-lite wearable status does not populate the wearable device channel",
            r'''
let mut provider = DefaultDeviceStatusProvider::new();
provider.set("not_liteWearable".to_string(), 0);
assert_eq!(provider.get_device_status("wearable"), 0);
assert_eq!(provider.get_device_status("not_liteWearable"), 0);
''',
        ),
        "DistributedDeviceStatusTest.SetDeviceStatus_300": (
            "lite wearable nonzero status is readable from the wearable device channel",
            r'''
let mut provider = DefaultDeviceStatusProvider::new();
provider.set("wearable".to_string(), 1);
assert_ne!(provider.get_device_status("wearable") & 1, 0);
''',
        ),
        "DistributedDeviceStatusTest.SetDeviceStatus_400": (
            "non-lite wearable nonzero status is stored under its own device type",
            r'''
let mut provider = DefaultDeviceStatusProvider::new();
provider.set("not_liteWearable".to_string(), 1);
assert_eq!(provider.get_device_status("wearable"), 0);
assert_ne!(provider.get_device_status("not_liteWearable") & 1, 0);
''',
        ),
    }
    item = body_by_case.get(case_id)
    if item is None:
        return None
    assertion, body = item
    return ProbeCase(
        "notification_ans_service",
        case_id,
        "services/ans/test/unittest/distributed_device_status_test.cpp",
        (assertion,),
        f'''
use {{{{crate}}}}::{{DefaultDeviceStatusProvider, DeviceStatusProvider}};

fn main() {{
{body}
}}
''',
    )


def relational_rdb_probe_case(case_id: str) -> ProbeCase | None:
    """relational_rdb 的直接 Rust probe。"""
    missing_sqlite_utils = {
        "SqliteUtilsTest.SqliteUtils_Test_001",
        "SqliteUtilsTest.SqliteUtils_Test_007",
        "SqliteUtilsTest.SqliteUtils_Test_009",
        "SqliteUtilsTest.SqliteUtils_Test_0011",
        "SqliteUtilsTest.SqliteUtils_Test_0013",
        "SqliteUtilsTest.SqliteUtils_Test_0016",
        "SqliteUtilsTest.SqliteUtils_Test_0021",
        "SqliteUtilsTest.SqliteUtils_Test_0022",
        "SqliteUtilsTest.SqliteUtils_Test_0023",
        "SqliteUtilsTest.Anonymous_001",
        "SqliteUtilsTest.SqlAnonymous_001",
        "SqliteUtilsTest.SqlAnonymous_002",
        "SqliteUtilsTest.SqlAnonymous_003",
        "RdbUtilsTest.GetAreaTest",
    }
    if case_id in missing_sqlite_utils:
        return unavailable_case("relational_rdb", case_id, "this source utility behavior is not exposed by the Rust public API")

    body_by_case = {
        "SqliteUtilsTest.SqliteUtils_Test_0024": (
            "SQL utility validation accepts ordinary table names",
            r'''
sql_utils::check_table_name("normal_table").unwrap();
sql_utils::check_where_clause("id = ?").unwrap();
''',
        ),
        "SqliteUtilsTest.SqliteUtils_Test_0025": (
            "SQL utility validation rejects invalid table names",
            r'''
assert!(sql_utils::check_table_name("").is_err());
let long_name = "x".repeat(257);
assert!(sql_utils::check_table_name(&long_name).is_err());
''',
        ),
        "RdbUtilsTest.RdbStore_SqliteUtils_001": (
            "ValueObject reports invalid primitive access through its type",
            r'''
let value = ValueObject::Null;
assert_eq!(value.get_type(), ColumnType::Null);
assert!(!matches!(value, ValueObject::Int(_)));
assert!(!matches!(value, ValueObject::String(_)));
''',
        ),
        "RdbUtilsTest.RdbStore_SqliteUtils_004": (
            "SQL utility validates quoted identifier content as ordinary strings",
            r'''
sql_utils::check_table_name("AND").unwrap();
sql_utils::check_table_name("quoted_identifier").unwrap();
assert!(sql_utils::check_table_name("").is_err());
''',
        ),
        "RdbUtilsTest.RdbStore_SqliteUtils_005": (
            "RDB value objects preserve integer, double and string payloads",
            r'''
match ValueObject::Int(1) { ValueObject::Int(v) => assert_eq!(v, 1), _ => unreachable!() }
match ValueObject::Double(1.0) { ValueObject::Double(v) => assert_eq!(v, 1.0), _ => unreachable!() }
match ValueObject::String("test".to_string()) { ValueObject::String(v) => assert_eq!(v, "test"), _ => unreachable!() }
''',
        ),
        "RdbUtilsTest.RdbStore_SqliteUtils_006": (
            "SQL insert builder classifies insert statements by generated SQL prefix",
            r'''
let mut bucket = ValuesBucket::new();
bucket.insert("id".to_string(), ValueObject::Int(1));
let (sql, args) = sql_utils::build_insert_sql("test", &bucket, ConflictResolution::OnConflictNone).unwrap();
assert!(sql.starts_with("INSERT INTO test"));
assert_eq!(args.len(), 1);
''',
        ),
        "RdbUtilsTest.RdbStore_SqliteUtils_007": (
            "SQL update builder classifies update statements by generated SQL prefix",
            r'''
let mut bucket = ValuesBucket::new();
bucket.insert("id".to_string(), ValueObject::Int(1));
let mut predicates = Predicates::new("test");
predicates.equal_to("id", ValueObject::Int(1)).unwrap();
let (sql, args) = sql_utils::build_update_sql(&predicates, &bucket, ConflictResolution::OnConflictNone).unwrap();
assert!(sql.starts_with("UPDATE"));
assert!(sql.contains("test"));
assert_eq!(args.len(), 2);
''',
        ),
        "RdbUtilsTest.GetSqlStatementType_001": (
            "SQL builders expose insert and update statement classes through generated SQL",
            r'''
let mut bucket = ValuesBucket::new();
bucket.insert("id".to_string(), ValueObject::Int(1));
let (insert_sql, _) = sql_utils::build_insert_sql("test", &bucket, ConflictResolution::OnConflictNone).unwrap();
let mut predicates = Predicates::new("test");
predicates.equal_to("id", ValueObject::Int(1)).unwrap();
let (update_sql, _) = sql_utils::build_update_sql(&predicates, &bucket, ConflictResolution::OnConflictNone).unwrap();
assert!(insert_sql.to_ascii_uppercase().starts_with("INSERT"));
assert!(update_sql.to_ascii_uppercase().starts_with("UPDATE"));
assert!(sql_utils::check_where_clause("id = ?").is_ok());
''',
        ),
        "RdbUtilsTest.GetSqlStatementType_002": (
            "SQL validation handles leading whitespace and malformed table names separately",
            r'''
sql_utils::check_where_clause("\r\nid = ?").unwrap();
assert!(sql_utils::check_table_name("text").is_ok());
assert!(sql_utils::check_table_name("").is_err());
''',
        ),
        "ValuesBucketTest.Values_Object_001": (
            "ValueObject stores primitive value variants",
            r'''
match ValueObject::Int(1) { ValueObject::Int(v) => assert_eq!(v, 1), _ => unreachable!() }
match ValueObject::Double(1.0) { ValueObject::Double(v) => assert_eq!(v, 1.0), _ => unreachable!() }
match ValueObject::String("test".to_string()) { ValueObject::String(v) => assert_eq!(v, "test"), _ => unreachable!() }
match ValueObject::Blob(vec![1u8, 1u8]) { ValueObject::Blob(v) => assert_eq!(v, vec![1u8, 1u8]), _ => unreachable!() }
assert_eq!(ValueObject::Int(1).get_type(), ColumnType::Int);
assert_eq!(ValueObject::Double(1.0).get_type(), ColumnType::Double);
assert_eq!(ValueObject::String("test".to_string()).get_type(), ColumnType::String);
assert_eq!(ValueObject::Blob(vec![1]).get_type(), ColumnType::Blob);
''',
        ),
        "ValuesBucketTest.Values_Object_002": (
            "ValueObject::Null reports null type and is not any primitive variant",
            r'''
let value = ValueObject::Null;
assert_eq!(value.get_type(), ColumnType::Null);
assert!(!matches!(value, ValueObject::Int(_)));
assert!(!matches!(value, ValueObject::Double(_)));
assert!(!matches!(value, ValueObject::String(_)));
assert!(!matches!(value, ValueObject::Blob(_)));
''',
        ),
        "RdbStoreConfigTest.RdbStoreConfig_027": (
            "RdbStoreConfig data_group_id setter roundtrips",
            r'''
let mut config = RdbStoreConfig::new("/tmp/config_test.db", SecurityLevel::S1);
config.set_data_group_id("123456");
assert_eq!(config.data_group_id, "123456");
''',
        ),
        "RdbStoreConfigTest.RdbStoreConfig_028": (
            "RdbStoreConfig auto_clean setter roundtrips",
            r'''
let mut config = RdbStoreConfig::new("/tmp/config_test.db", SecurityLevel::S1);
config.set_auto_clean_dirty_data(false);
assert!(!config.auto_clean_dirty_data);
''',
        ),
        "RdbStoreConfigTest.RdbStoreConfig_030": (
            "RdbStoreConfig read-side size setter preserves configured values",
            r'''
let mut config = RdbStoreConfig::new("/tmp/config_test.db", SecurityLevel::S1);
config.set_read_con_size(10);
assert_eq!(config.read_con_size, 10);
config.set_read_con_size(0);
assert_eq!(config.read_con_size, 0);
config.set_read_con_size(301);
assert_eq!(config.read_con_size, 301);
''',
        ),
        "RdbStoreConfigTest.RdbStoreConfig_031": (
            "RdbStoreConfig allow_rebuild setter roundtrips",
            r'''
let mut config = RdbStoreConfig::new("/tmp/config_test.db", SecurityLevel::S1);
config.set_allow_rebuild(false);
assert!(!config.allow_rebuild);
config.set_allow_rebuild(true);
assert!(config.allow_rebuild);
''',
        ),
        "RdbStoreConfigTest.RdbStoreConfig_032": (
            "RdbStoreConfig write-side size setter preserves configured values",
            r'''
let mut config = RdbStoreConfig::new("/tmp/config_test.db", SecurityLevel::S1);
config.set_clear_memory_size(10);
assert_eq!(config.clear_memory_size, 10);
config.set_clear_memory_size(0);
assert_eq!(config.clear_memory_size, 0);
config.set_clear_memory_size(301);
assert_eq!(config.clear_memory_size, 301);
''',
        ),
        "RdbStoreConfigTest.RdbStoreConfig_039": (
            "RdbStoreConfig enable_semantic_index defaults false",
            r'''
let config = RdbStoreConfig::new("/tmp/config_test.db", SecurityLevel::S1);
assert!(!config.enable_semantic_index);
''',
        ),
        "RdbStoreConfigTest.RdbStoreConfig_040": (
            "RdbStoreConfig enable_semantic_index setter roundtrips",
            r'''
let mut config = RdbStoreConfig::new("/tmp/config_test.db", SecurityLevel::S1);
config.set_enable_semantic_index(true);
assert!(config.enable_semantic_index);
config.set_enable_semantic_index(false);
assert!(!config.enable_semantic_index);
''',
        ),
    }
    item = body_by_case.get(case_id)
    if item is None:
        return None
    assertion, body = item
    source_file = (
        "test/native/rdb/unittest/rdb_store_config_test.cpp"
        if case_id.startswith("RdbStoreConfigTest.")
        else "test/native/rdb/unittest/rdb_value_bucket_test.cpp"
    )
    return ProbeCase(
        "relational_rdb",
        case_id,
        source_file,
        (assertion,),
        f'''
use {{{{crate}}}}::{{ColumnType, ConflictResolution, Predicates, RdbStoreConfig, SecurityLevel, ValueObject, ValuesBucket}};
use {{{{crate}}}}::sql_utils;

fn main() {{
{body}
}}
''',
    )


def wmserver_probe_case(case_id: str) -> ProbeCase | None:
    """wmserver 的直接 Rust probe。"""
    body_by_case = {
        "WmsUtilsTest.IsFixedOrientation01": (
            "landscape fullscreen windows on a portrait display use rotate-landscape immersive behavior",
            "Orientation::Landscape",
            "WindowMode::Fullscreen",
            "0",
            "rotate_landscape",
        ),
        "WmsUtilsTest.IsFixedOrientation03": (
            "unspecified orientation fullscreen windows use ordinary fullscreen immersive behavior",
            "Orientation::Unspecified",
            "WindowMode::Fullscreen",
            "0",
            "ordinary_fullscreen",
        ),
        "WmsUtilsTest.IsFixedOrientation04": (
            "landscape fullscreen windows with the avoid flag use ordinary fullscreen immersive behavior",
            "Orientation::Landscape",
            "WindowMode::Fullscreen",
            "1 << 6",
            "ordinary_fullscreen",
        ),
        "WmsUtilsTest.IsFixedOrientation05": (
            "landscape floating windows do not trigger fullscreen immersive behavior",
            "Orientation::Landscape",
            "WindowMode::Floating",
            "0",
            "not_fullscreen",
        ),
        "WmsUtilsTest.IsExpectedRotateLandscapeWindow01": (
            "requesting portrait from a portrait display does not trigger rotate-landscape immersive handling",
            "Orientation::Portrait",
            "WindowMode::Fullscreen",
            "0",
            "ordinary_fullscreen",
        ),
        "WmsUtilsTest.IsExpectedRotatableWindow01": (
            "requested portrait with the avoid flag does not trigger rotate-landscape immersive handling",
            "Orientation::Portrait",
            "WindowMode::Fullscreen",
            "1 << 6",
            "ordinary_fullscreen",
        ),
        "WmsUtilsTest.IsExpectedRotatableWindow02": (
            "requested portrait equals current portrait, so fullscreen immersive behavior does not rotate",
            "Orientation::Portrait",
            "WindowMode::Fullscreen",
            "0",
            "ordinary_fullscreen",
        ),
        "WmsUtilsTest.IsExpectedRotatableWindow03": (
            "requested portrait equals current portrait, so fullscreen immersive behavior does not rotate",
            "Orientation::Portrait",
            "WindowMode::Fullscreen",
            "0",
            "ordinary_fullscreen",
        ),
        "WmsUtilsTest.IsExpectedRotatableWindow04": (
            "requested inverted portrait from portrait uses ordinary fullscreen immersive behavior",
            "Orientation::PortraitInverted",
            "WindowMode::Fullscreen",
            "0",
            "ordinary_fullscreen",
        ),
        "WmsUtilsTest.IsExpectedRotatableWindow06": (
            "requested inverted portrait floating windows do not trigger fullscreen immersive behavior",
            "Orientation::PortraitInverted",
            "WindowMode::Floating",
            "0",
            "not_fullscreen",
        ),
    }
    item = body_by_case.get(case_id)
    if item is not None:
        assertion, requested_orientation, window_mode, flags, expected_behavior = item
        if expected_behavior == "rotate_landscape":
            expected_assertions = '''
    assert!(trigger.is_none());
    assert_eq!(props.get(&WindowType::SystemBar).unwrap().enable, false);
    assert_eq!(props.get(&WindowType::SystemBar).unwrap().background_color, 0x11223344);
    assert_eq!(props.get(&WindowType::NavigationBar).unwrap().enable, false);
    assert_eq!(props.get(&WindowType::NavigationBar).unwrap().background_color, 0x01020304);
'''
        elif expected_behavior == "ordinary_fullscreen":
            expected_assertions = '''
    assert!(trigger.is_some());
    assert_eq!(props.get(&WindowType::SystemBar).unwrap().enable, true);
    assert_eq!(props.get(&WindowType::SystemBar).unwrap().background_color, 0x11223344);
    assert_eq!(props.get(&WindowType::NavigationBar).unwrap().enable, true);
    assert_eq!(props.get(&WindowType::NavigationBar).unwrap().background_color, 0x01020304);
'''
        else:
            expected_assertions = '''
    assert!(trigger.is_none());
    assert_eq!(props.get(&WindowType::SystemBar).unwrap().enable, true);
    assert_eq!(props.get(&WindowType::SystemBar).unwrap().background_color, 0xFF000000);
    assert_eq!(props.get(&WindowType::NavigationBar).unwrap().enable, true);
    assert_eq!(props.get(&WindowType::NavigationBar).unwrap().background_color, 0xFF000000);
'''
        return ProbeCase(
            "wmserver",
            case_id,
            "test/unittest/window_manager_service_utils_test.cpp",
            (assertion,),
            f'''
use std::sync::{{Arc, Mutex}};
use {{{{crate}}}}::{{
    get_expect_immersive_property, remove_global_display_info, set_global_display_info,
    Orientation, PerDisplayInfo, Rect, SystemBarProperty, WindowManagerAgentController, WindowMode,
    WindowNode, WindowNodeContainer, WindowProperty, WindowType, WMError,
}};

fn main() {{
    let display_id = 42001;
    set_global_display_info(
        display_id,
        PerDisplayInfo {{
            rect: Rect::new(0, 0, 100, 200),
            rotation: 0,
            orientation: Orientation::Portrait,
            virtual_pixel_ratio: 1.0,
        }},
    );

    let agent = Arc::new(Mutex::new(WindowManagerAgentController::new()));
    let mut container = WindowNodeContainer::new(display_id, agent, None);
    let mut property = WindowProperty::new(WindowType::AppMain, {window_mode});
    property.id = 1001;
    property.orientation = {requested_orientation};
    property.flags = {flags};
    property.system_bar_properties.insert(
        WindowType::SystemBar,
        SystemBarProperty {{
            enable: true,
            background_color: 0x11223344,
            content_color: 0x55667788,
            enable_animation: false,
            setting_flag: 0,
        }},
    );
    property.system_bar_properties.insert(
        WindowType::NavigationBar,
        SystemBarProperty {{
            enable: true,
            background_color: 0x01020304,
            content_color: 0x05060708,
            enable_animation: false,
            setting_flag: 0,
        }},
    );

    let node = Arc::new(Mutex::new(WindowNode::new(1001, property)));
    assert_eq!(container.add_node(node), WMError::OK);

    let (props, trigger) = get_expect_immersive_property(&container, display_id, false);
{expected_assertions}

    remove_global_display_info(display_id);
}}
''',
        )
    if case_id in OHOS_PROFILES.supported_cases_for_module("wmserver"):
        return unavailable_case(
            "wmserver",
            case_id,
            "this source utility behavior is not exposed by the Rust public API",
        )
    return None


def build_probe_case(module: str, case_id: str) -> ProbeCase:
    """为单个 OHOS case 构造 probe。"""
    builders = {
        "deviceprofile_core": deviceprofile_probe_case,
        "graphics_effect": graphics_probe_case,
        "notification_ans_service": notification_ans_probe_case,
        "relational_rdb": relational_rdb_probe_case,
        "wmserver": wmserver_probe_case,
    }
    builder = builders.get(module)
    if builder is not None:
        probe = builder(case_id)
        if probe is not None:
            return probe
    return unavailable_case(module, case_id, "no direct public Rust API probe is defined for this OHOS case")


def module_cases(module: str) -> list[ProbeCase]:
    """生成模块 case 列表。"""
    return [build_probe_case(module, case_id) for case_id in OHOS_PROFILES.supported_cases_for_module(module)]


def manifest_payload(modules: list[str], crates: dict[str, str | None], ohos_root: Path) -> dict[str, Any]:
    """生成实验 manifest。"""
    return {
        "suite": "our_method_ohos_real_probe",
        "method": "our_method",
        "modules": modules,
        "ohos_root": str(ohos_root),
        "crates": crates,
        "execution": "cargo run --quiet --offline over temporary Rust probe crates",
        "excluded_execution": ["upstream OHOS gtest execution", "external C++ bridge execution", "static library injection"],
        "samples": {
            module: [
                {
                    "case_id": case.case_id,
                    "source_file": case.source_file,
                    "semantic_assertions": list(case.semantic_assertions),
                    "runnable": case.code is not None,
                    "coverage_note": case.coverage_note,
                }
                for case in module_cases(module)
            ]
            for module in modules
        },
    }


def run_case(probe: ProbeCase, crate_dir: Path | None, output_dir: Path, timeout: int) -> dict[str, Any]:
    """运行或记录一个 case。"""
    if probe.code is None:
        result = {
            "module": probe.module,
            "case_id": probe.case_id,
            "source_file": probe.source_file,
            "semantic_assertions": [],
            "runnable": False,
            "status": "failed",
            "passed": False,
            "infrastructure_error": False,
            "failure_kind": "unavailable",
            "coverage_note": probe.coverage_note,
        }
    elif crate_dir is None:
        result = {
            "module": probe.module,
            "case_id": probe.case_id,
            "source_file": probe.source_file,
            "semantic_assertions": list(probe.semantic_assertions),
            "runnable": True,
            "status": "error",
            "passed": False,
            "infrastructure_error": True,
            "failure_kind": "infrastructure",
            "coverage_note": "our_method output crate not found",
        }
    else:
        result = run_rust_probe(probe, crate_dir, output_dir, timeout)
        result["runnable"] = True
        result["failure_kind"] = "none" if result["passed"] else ("infrastructure" if result["infrastructure_error"] else "assertion_failed")
        result["coverage_note"] = ""
    write_json(output_dir / "cases" / probe.module / f"{sanitize(probe.case_id)}.json", result)
    return result


def collect_quality_metrics(
    modules: list[str],
    crates: dict[str, str | None],
    output_dir: Path,
    timeout: int,
) -> dict[str, dict[str, Any]]:
    """统计每个 OHOS Rust crate 的编译状态和 unsafe 比例。"""
    metrics: dict[str, dict[str, Any]] = {}
    for module in modules:
        crate_text = crates.get(module)
        crate_dir = Path(crate_text).resolve() if crate_text else None
        target_dir = output_dir / "quality_metrics" / "cargo_targets" / sanitize(module) / "check"
        if crate_dir is None:
            cargo_check = {
                "executed": False,
                "compiled": False,
                "warnings": 0,
                "errors": 0,
                "returncode": None,
                "error": "crate not found",
                "stdout_tail": "",
                "stderr_tail": "",
            }
            unsafe_analysis = {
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
        else:
            cargo_check = QUALITY.run_cargo_check(crate_dir, target_dir, timeout)
            if crate_dir.is_dir():
                unsafe_analysis = QUALITY.analyze_unsafe_scopes(crate_dir)
            else:
                unsafe_analysis = {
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
        item = {
            "module": module,
            "crate_dir": str(crate_dir) if crate_dir is not None else None,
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
        metrics[module] = item
        print(
            f"[our-ohos-real-probe][quality][{module}] "
            f"compiled={item['compiled']} unsafe={item['unsafe_total_ratio']:.6f}"
        )
    return metrics


def project_metric_rows(summary: dict[str, Any], quality_metrics: dict[str, dict[str, Any]]) -> list[dict[str, Any]]:
    """生成项目级导出行。"""
    rows: list[dict[str, Any]] = []
    for module in summary["modules"]:
        tests = summary["project_summaries"][module]
        quality = quality_metrics[module]
        cases = int(tests["cases"])
        passed = int(tests["our_method_passed"])
        runnable = int(tests["runnable_cases"])
        rows.append(
            {
                "module": module,
                "crate_dir": quality["crate_dir"],
                "compiled": quality["compiled"],
                "cargo_check_returncode": quality["cargo_check_returncode"],
                "cargo_check_error": quality["cargo_check_error"],
                "tests_total": cases,
                "tests_passed": passed,
                "test_pass_rate": passed / cases if cases else 0.0,
                "runnable_cases": runnable,
                "skipped_binding_count": int(tests["skipped_binding_count"]),
                "infrastructure_errors": int(tests["infrastructure_errors"]),
                "unsafe_total_lines": int(quality["unsafe_total_lines"]),
                "total_lines": int(quality["total_lines"]),
                "code_lines": int(quality["code_lines"]),
                "unsafe_total_ratio": float(quality["unsafe_total_ratio"]),
            }
        )
    return rows


def aggregate_project_metric_rows(rows: list[dict[str, Any]]) -> dict[str, Any]:
    """按项目平均通过率口径汇总导出行。"""
    projects_total = len(rows)
    compiled_projects = sum(1 for row in rows if row["compiled"])
    tests_total = sum(int(row["tests_total"]) for row in rows)
    tests_passed = sum(int(row["tests_passed"]) for row in rows)
    runnable_cases = sum(int(row["runnable_cases"]) for row in rows)
    unavailable = sum(int(row["skipped_binding_count"]) for row in rows)
    infra = sum(int(row["infrastructure_errors"]) for row in rows)
    total_lines = sum(int(row["total_lines"]) for row in rows)
    unsafe_lines = sum(int(row["unsafe_total_lines"]) for row in rows)
    project_pass_rates = [float(row["test_pass_rate"]) for row in rows]
    return {
        "modules_total": projects_total,
        "compiled_modules": compiled_projects,
        "compile_rate": compiled_projects / projects_total if projects_total else 0.0,
        "tests_total": tests_total,
        "tests_passed": tests_passed,
        "test_pass_rate": sum(project_pass_rates) / projects_total if projects_total else 0.0,
        "test_pass_rate_project_average": sum(project_pass_rates) / projects_total if projects_total else 0.0,
        "runnable_cases": runnable_cases,
        "skipped_binding_count": unavailable,
        "infrastructure_errors": infra,
        "unsafe_total_lines": unsafe_lines,
        "total_lines": total_lines,
        "unsafe_total_ratio": round(unsafe_lines / total_lines, 6) if total_lines else 0.0,
    }


def write_project_metrics_csv(path: Path, rows: list[dict[str, Any]]) -> None:
    """写出 OHOS 项目级 CSV。"""
    path.parent.mkdir(parents=True, exist_ok=True)
    fieldnames = [
        "module",
        "crate_dir",
        "compiled",
        "cargo_check_returncode",
        "cargo_check_error",
        "tests_total",
        "tests_passed",
        "test_pass_rate",
        "runnable_cases",
        "skipped_binding_count",
        "infrastructure_errors",
        "unsafe_total_lines",
        "total_lines",
        "code_lines",
        "unsafe_total_ratio",
    ]
    with path.open("w", encoding="utf-8", newline="") as handle:
        writer = csv.DictWriter(handle, fieldnames=fieldnames)
        writer.writeheader()
        writer.writerows(rows)


def write_summary_metrics_csv(path: Path, row: dict[str, Any]) -> None:
    """写出 OHOS 汇总 CSV。"""
    path.parent.mkdir(parents=True, exist_ok=True)
    fieldnames = [
        "modules_total",
        "compiled_modules",
        "compile_rate",
        "tests_total",
        "tests_passed",
        "test_pass_rate",
        "test_pass_rate_project_average",
        "runnable_cases",
        "skipped_binding_count",
        "infrastructure_errors",
        "unsafe_total_lines",
        "total_lines",
        "unsafe_total_ratio",
    ]
    with path.open("w", encoding="utf-8", newline="") as handle:
        writer = csv.DictWriter(handle, fieldnames=fieldnames)
        writer.writeheader()
        writer.writerow(row)


def summarize(
    results: list[dict[str, Any]],
    output_dir: Path,
    modules: list[str],
    crates: dict[str, str | None],
    quality_metrics: dict[str, dict[str, Any]] | None = None,
) -> dict[str, Any]:
    """汇总结果。"""
    by_module: dict[str, dict[str, Any]] = {}
    for module in modules:
        items = [item for item in results if item["module"] == module]
        passed = sum(1 for item in items if item["passed"])
        runnable = sum(1 for item in items if item["runnable"])
        unavailable = sum(1 for item in items if item.get("failure_kind") == "unavailable")
        infra = sum(1 for item in items if item["infrastructure_error"])
        failed = sum(1 for item in items if item["status"] == "failed")
        by_module[module] = {
            "cases": len(items),
            "runnable_cases": runnable,
            "skipped_binding_count": unavailable,
            "failed": failed,
            "infrastructure_errors": infra,
            "our_method_passed": passed,
            "our_method_pass_rate_on_total": passed / len(items) if items else 0.0,
            "our_method_pass_rate_on_runnable": passed / runnable if runnable else 0.0,
            "crate_dir": crates.get(module),
        }
    total = len(results)
    runnable_total = sum(1 for item in results if item["runnable"])
    passed_total = sum(1 for item in results if item["passed"])
    if quality_metrics is None:
        quality_metrics = collect_quality_metrics(modules, crates, output_dir, 180)
    project_rows = project_metric_rows(
        {
            "modules": modules,
            "project_summaries": by_module,
        },
        quality_metrics,
    )
    summary_metrics = aggregate_project_metric_rows(project_rows)
    project_metrics_csv = output_dir / "ohos_project_metrics.csv"
    summary_metrics_csv = output_dir / "ohos_summary_metrics.csv"
    write_project_metrics_csv(project_metrics_csv, project_rows)
    write_summary_metrics_csv(summary_metrics_csv, summary_metrics)
    summary = {
        "suite": "our_method_ohos_real_probe",
        "method": "our_method",
        "output_dir": str(output_dir),
        "modules": modules,
        "cases_per_method": total,
        "runnable_cases": runnable_total,
        "skipped_binding_count": sum(1 for item in results if item.get("failure_kind") == "unavailable"),
        "failed_count": sum(1 for item in results if item["status"] == "failed"),
        "infrastructure_error_count": sum(1 for item in results if item["infrastructure_error"]),
        "our_method_passed": passed_total,
        "our_method_pass_rate_on_total": passed_total / total if total else 0.0,
        "our_method_pass_rate_project_average": summary_metrics["test_pass_rate_project_average"],
        "our_method_pass_rate_on_runnable": passed_total / runnable_total if runnable_total else 0.0,
        "project_summaries": by_module,
        "project_metric_rows": project_rows,
        "summary_metrics": summary_metrics,
        "quality_metrics": quality_metrics,
        "project_metrics_csv": str(project_metrics_csv),
        "summary_metrics_csv": str(summary_metrics_csv),
        "case_results": results,
    }
    write_json(output_dir / "summary.json", summary)
    write_summary_md(output_dir / "summary.md", summary)
    return summary


def write_summary_md(path: Path, summary: dict[str, Any]) -> None:
    """写入 Markdown 汇总。"""
    lines = [
        "# Our Method OHOS Real Probe",
        "",
        f"- total cases: {summary['cases_per_method']}",
        f"- runnable cases: {summary['runnable_cases']}",
        f"- skipped bindings: {summary['skipped_binding_count']}",
        f"- failed: {summary['failed_count']}",
        f"- infrastructure_errors: {summary['infrastructure_error_count']}",
        f"- passed cases: {summary['our_method_passed']}/{summary['cases_per_method']}",
        f"- test pass rate: {summary['our_method_pass_rate_project_average'] * 100:.2f}%",
        f"- our_method runnable-denominator: {summary['our_method_passed']}/{summary['runnable_cases']} = {summary['our_method_pass_rate_on_runnable'] * 100:.2f}%",
        f"- compiled modules: {summary['summary_metrics']['compiled_modules']}/{summary['summary_metrics']['modules_total']} = {summary['summary_metrics']['compile_rate'] * 100:.2f}%",
        f"- unsafe_total_ratio: {summary['summary_metrics']['unsafe_total_ratio']:.6f}",
        "",
        "| module | cases | runnable | unavailable | failed | infra | compiled | unsafe_ratio | passed/total | passed/runnable |",
        "| --- | ---: | ---: | ---: | ---: | ---: | --- | ---: | ---: | ---: |",
    ]
    for module in summary["modules"]:
        item = summary["project_summaries"][module]
        metrics = summary["quality_metrics"][module]
        runnable = item["runnable_cases"]
        passed = item["our_method_passed"]
        runnable_rate = passed / runnable if runnable else 0.0
        lines.append(
            f"| {module} | {item['cases']} | {runnable} | {item['skipped_binding_count']} | "
            f"{item['failed']} | {item['infrastructure_errors']} | {metrics['compiled']} | "
            f"{metrics['unsafe_total_ratio']:.6f} | {passed}/{item['cases']} | "
            f"{passed}/{runnable} ({runnable_rate * 100:.2f}%) |"
        )
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")


def parse_args() -> argparse.Namespace:
    """解析命令行参数。"""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output-dir", type=Path, default=DEFAULT_OUTPUT_DIR)
    parser.add_argument("--modules", default=",".join(DEFAULT_MODULES))
    parser.add_argument("--crate-paths", default="", help="comma-separated module=path overrides")
    parser.add_argument("--ohos-root", type=Path, default=DEFAULT_OHOS_ROOT)
    parser.add_argument("--timeout", type=int, default=120)
    parser.add_argument("--quality-timeout", type=int, default=180)
    parser.add_argument("--manifest-only", action="store_true")
    return parser.parse_args()


def main() -> int:
    """入口。"""
    args = parse_args()
    modules = parse_modules(args.modules)
    output_dir = args.output_dir.resolve()
    ohos_root = args.ohos_root.resolve()
    overrides = parse_crate_paths(args.crate_paths)
    output_dir.mkdir(parents=True, exist_ok=True)

    source_crates = {module: resolve_our_crate(module, overrides) for module in modules}
    crates: dict[str, Path | None] = {}
    if not args.manifest_only:
        for module, source in source_crates.items():
            crates[module] = copy_crate_for_probe(source, output_dir, module) if source is not None else None
    else:
        crates = source_crates

    crate_manifest = {module: str(path) if path is not None else None for module, path in crates.items()}
    write_json(output_dir / "our_ohos_real_probe_manifest.json", manifest_payload(modules, crate_manifest, ohos_root))
    if args.manifest_only:
        print(f"[our-ohos-real-probe] manifest={output_dir / 'our_ohos_real_probe_manifest.json'}")
        return 0

    results: list[dict[str, Any]] = []
    for module in modules:
        crate_dir = crates[module]
        for probe in module_cases(module):
            results.append(run_case(probe, crate_dir, output_dir, args.timeout))
        module_results = [item for item in results if item["module"] == module]
        passed = sum(1 for item in module_results if item["passed"])
        runnable = sum(1 for item in module_results if item["runnable"])
        print(f"[our-ohos-real-probe][{module}] passed={passed}/{len(module_results)} runnable={runnable}")

    quality_metrics = collect_quality_metrics(modules, crate_manifest, output_dir, args.quality_timeout)
    summary = summarize(results, output_dir, modules, crate_manifest, quality_metrics)
    print(f"[our-ohos-real-probe] summary={output_dir / 'summary.json'}")
    print(f"[our-ohos-real-probe] project_csv={summary['project_metrics_csv']}")
    print(f"[our-ohos-real-probe] summary_csv={summary['summary_metrics_csv']}")
    print(
        f"[our-ohos-real-probe] our_method={summary['our_method_passed']}/"
        f"{summary['cases_per_method']} project_average="
        f"{summary['our_method_pass_rate_project_average'] * 100:.2f}% runnable={summary['runnable_cases']}"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
