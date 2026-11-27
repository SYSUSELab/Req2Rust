#!/usr/bin/env python3
"""论文实验：对 ClaudeCode-only OHOS Rust 产物运行直接 Rust real-probe。"""

from __future__ import annotations

import argparse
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

DEFAULT_OUTPUT_DIR = (
    REPO_ROOT
    / "output/paper_experiments/claudecode_only_ohos_real_probe"
    / f"claudecode_ohos_real_probe_{datetime.now().strftime('%Y%m%d_%H%M%S')}"
)
DEFAULT_CLAUDE_RUNS_ROOT = REPO_ROOT / "output/paper_experiments/claude_code_only_ohos_baseline"
DEFAULT_OHOS_ROOT = REPO_ROOT / "external/OpenharmonyRunTest/openharmony_6.0_opc_qemu"
DEFAULT_MODULES = (
    "audio_hdiadapter_new",
    "deviceprofile_core",
    "distributedhardwarefwkservice",
    "ets_ecmascript_builtins",
    "graphic_surface",
    "graphics_effect",
    "ipc_native",
    "notification_ans_service",
    "relational_rdb",
    "wmserver",
)


@dataclass(frozen=True)
class ProbeCase:
    """一个 OHOS 原始 gtest case 对应的 Rust probe。"""

    module: str
    case_id: str
    source_file: str
    semantic_assertions: tuple[str, ...]
    code: str | None
    missing_reason: str = ""


def _load_ohos_profiles_module() -> Any:
    """加载旧 OHOS 脚本，仅复用模块路径和 case 清单常量。"""
    spec = importlib.util.spec_from_file_location("ohos_benchmark_profiles", OHOS_PROFILES_SCRIPT)
    if not spec or not spec.loader:
        raise RuntimeError(f"cannot load {OHOS_PROFILES_SCRIPT}")
    module = importlib.util.module_from_spec(spec)
    sys.modules[spec.name] = module
    spec.loader.exec_module(module)
    return module


OHOS_PROFILES = _load_ohos_profiles_module()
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
    """转换为 Rust package/dependency 安全名称。"""
    ident = re.sub(r"[^A-Za-z0-9_]+", "_", value)
    ident = re.sub(r"_+", "_", ident).strip("_").lower()
    if not ident or ident[0].isdigit():
        ident = f"p_{ident}"
    return ident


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


def resolve_claude_output_crate(claude_runs_root: Path, module: str, stamp: str = "") -> Path | None:
    """Locate the translated baseline Rust crate for an OpenHarmony module."""
    bundled = REPO_ROOT / "results/translated_crates/rq2/claudecode" / module
    if not claude_runs_root.exists() and (bundled / "Cargo.toml").is_file():
        return bundled.resolve()
    direct = claude_runs_root / module
    if (direct / "Cargo.toml").is_file():
        return direct.resolve()
    if (direct / "output/Cargo.toml").is_file():
        return (direct / "output").resolve()
    pattern = f"*{module}*{stamp}*" if stamp else f"*{module}*"
    candidates = sorted(
        (path for path in claude_runs_root.glob(pattern) if path.is_dir()),
        key=lambda path: path.stat().st_mtime,
    )
    for run_dir in reversed(candidates):
        for candidate in (run_dir / module / "output", run_dir / "output", run_dir):
            if (candidate / "Cargo.toml").is_file():
                return candidate.resolve()
    if (bundled / "Cargo.toml").is_file():
        return bundled.resolve()
    return None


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


def create_probe_crate(case_dir: Path, crate_dir: Path, package_name: str, code: str) -> None:
    """创建单 case probe crate。"""
    alias = rust_ident(package_name)
    cargo = f"""[package]
name = {json.dumps(rust_ident(f"claudecode_ohos_probe_{case_dir.name}"))}
version = "0.1.0"
edition = "2021"

[dependencies]
{alias} = {{ package = {json.dumps(package_name)}, path = {json.dumps(str(crate_dir.resolve()))} }}
"""
    (case_dir / "src").mkdir(parents=True, exist_ok=True)
    (case_dir / "Cargo.toml").write_text(cargo, encoding="utf-8")
    (case_dir / "src/main.rs").write_text(code.replace("{{crate}}", alias), encoding="utf-8")


def ensure_rlib_crate_for_probe(crate_dir: Path, output_dir: Path, module: str) -> Path:
    """必要时复制被测 crate 到输出目录，并在 probe 副本里补 rlib。"""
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
    shutil.copytree(
        crate_dir,
        probe_crate,
        ignore=shutil.ignore_patterns("target", "target_check*", ".git"),
    )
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
    create_probe_crate(case_dir, crate_dir, package_name, probe.code or "")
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
        "stdout_tail": run["stdout"][-2000:],
        "stderr_tail": stderr[-4000:],
    }


def missing_case(module: str, case_id: str, reason: str) -> ProbeCase:
    """创建未翻译公开面的失败 case。"""
    return ProbeCase(module, case_id, "", (), None, reason)


def audio_probe_case(case_id: str) -> ProbeCase | None:
    """audio_hdiadapter_new 的直接 Rust probe。"""
    if case_id == "UtilUnitTest.IdHandlerUnitTest_001":
        return ProbeCase(
            "audio_hdiadapter_new",
            case_id,
            "test/unittest/util_unit_test.cpp",
            (
                "GetId for render/primary/default returns a non-invalid id",
                "empty render/capture device class returns HDI_INVALID_ID",
                "parsing zero id returns zero base and type",
                "parsing HDI_INVALID_ID returns empty info",
            ),
            r"""
use {{crate}}::{HDI_ID_INFO_DEFAULT, HDI_INVALID_ID, HdiIdBase, HdiIdType, SourceType};
use {{crate}}::util::id_handler::IdHandler;

fn main() {
    let id_handler = IdHandler::instance();
    let id = id_handler.get_id(
        HdiIdBase::Render,
        HdiIdType::Primary,
        HDI_ID_INFO_DEFAULT,
    );
    assert_ne!(id, HDI_INVALID_ID);
    assert_eq!(id_handler.get_render_id_by_device_class("", ""), HDI_INVALID_ID);
    assert_eq!(id_handler.get_capture_id_by_device_class("", SourceType::Mic, ""), HDI_INVALID_ID);
    id_handler.inc_info_id_use_count(HDI_INVALID_ID);
    id_handler.dec_info_id_use_count(HDI_INVALID_ID);
    assert!(!id_handler.check_id(HDI_INVALID_ID, HdiIdBase::Render));
    assert_eq!(id_handler.parse_base(0), 0);
    assert_eq!(id_handler.parse_type(0), 0);
    assert_eq!(id_handler.parse_info(HDI_INVALID_ID), "");
}
""",
        )
    if case_id == "UtilUnitTest.IdHandlerUnitTest_002":
        return ProbeCase(
            "audio_hdiadapter_new",
            case_id,
            "test/unittest/util_unit_test.cpp",
            (
                "GetId for render/bluetooth/hearing_aid returns a non-invalid id",
                "hearing_aid render device class maps to the same id",
            ),
            r"""
use {{crate}}::{HDI_ID_INFO_HEARING_AID, HDI_INVALID_ID, HdiIdBase, HdiIdType};
use {{crate}}::util::id_handler::IdHandler;

fn main() {
    let id_handler = IdHandler::instance();
    let id = id_handler.get_id(
        HdiIdBase::Render,
        HdiIdType::Bluetooth,
        HDI_ID_INFO_HEARING_AID,
    );
    assert_ne!(id, HDI_INVALID_ID);
    let hearing_aid_id = id_handler.get_render_id_by_device_class("hearing_aid", "");
    assert_eq!(hearing_aid_id, id);
}
""",
        )
    return None


def deviceprofile_probe_case(case_id: str) -> ProbeCase | None:
    """deviceprofile_core 的直接 Rust probe。"""
    profile_utils_cases = {
        "ProfileUtilsTest.GetDbKeyAnonyString001",
        "ProfileUtilsTest.GetDbKeyAnonyString002",
        "ProfileUtilsTest.GetDbKeyAnonyString003",
        "ProfileUtilsTest.GetAnonyString001",
        "ProfileUtilsTest.GetAnonyString002",
        "ProfileUtilsTest.GetAnonyString003",
        "ProfileUtilsTest.GenerateDeviceProfileKey001",
        "ProfileUtilsTest.GenerateServiceProfileKey001",
        "ProfileUtilsTest.GenerateCharProfileKey001",
        "ProfileUtilsTest.SplitString001",
        "ProfileUtilsTest.SplitString002",
    }
    if case_id in profile_utils_cases:
        return missing_case(
            "deviceprofile_core",
            case_id,
            "translated crate does not expose the ProfileUtils public surface required by this case",
        )

    code_by_case: dict[str, tuple[tuple[str, ...], str]] = {
        "TrustDeviceProfileTest.GetDeviceId001": (
            ("TrustDeviceProfile stores and returns device_id",),
            r"""
let mut profile = TrustDeviceProfile::default();
profile.device_id = "deviceId".to_string();
assert_eq!(profile.device_id, "deviceId");
""",
        ),
        "TrustDeviceProfileTest.GetStatus001": (
            ("TrustDeviceProfile stores and returns status",),
            r"""
let mut profile = TrustDeviceProfile::default();
profile.status = 1;
assert_eq!(profile.status, 1);
""",
        ),
        "ContentSensorManagerTest.Init001": (
            ("ContentSensorManager init succeeds",),
            r"""
ContentSensorManager::instance().init().unwrap();
""",
        ),
        "ContentSensorManagerTest.UnInit001": (
            ("ContentSensorManager uninit succeeds",),
            r"""
ContentSensorManager::instance().uninit().unwrap();
""",
        ),
    }
    item = code_by_case.get(case_id)
    if item is None:
        return None
    assertions, body = item
    return ProbeCase(
        "deviceprofile_core",
        case_id,
        "test/unittest/profile_utils_test.cpp",
        assertions,
        """
use {{crate}}::contentsensormanager::ContentSensorManager;
use {{crate}}::distributed_device_profile::interfaces::TrustDeviceProfile;

fn main() {{
"""
        + body
        + """
}}
""",
    )


def distributedhardware_probe_case(case_id: str) -> ProbeCase | None:
    """distributedhardwarefwkservice 的直接 Rust probe。"""
    if case_id == "ComponentDisableTest.OnUnregisterResult_001":
        return missing_case(
            "distributedhardwarefwkservice",
            case_id,
            "translated crate exposes ComponentDisable but not the unregister callback/on_unregister_result public surface",
        )
    if case_id == "ComponentDisableTest.OnUnregisterResult_002":
        return missing_case(
            "distributedhardwarefwkservice",
            case_id,
            "translated crate exposes ComponentDisable but not the unregister callback/on_unregister_result public surface",
        )
    return None


def graphic_surface_probe_case(case_id: str) -> ProbeCase | None:
    """graphic_surface 的直接 Rust probe。"""
    if case_id == "NativeBufferFuzzerTest.NativeBufferCoreSemantics":
        return ProbeCase(
            "graphic_surface",
            case_id,
            "surface/test/fuzztest/nativebuffer_fuzzer/nativebuffer_fuzzer.cpp",
            (
                "SurfaceBuffer alloc stores width/height/stride/format/usage",
                "map/unmap return GSERROR_OK",
                "color gamut, transform, scaling mode and metadata roundtrip through public API",
            ),
            r"""
use {{crate}}::{
    BufferRequestConfig, GSError, GraphicColorGamut, GraphicTransformType, ScalingMode,
    SurfaceBufferImpl, SurfaceBufferTrait,
};

fn main() {
    let buffer = SurfaceBufferImpl::new();
    assert_ne!(buffer.get_seq_num(), u32::MAX);
    let config = BufferRequestConfig {
        width: 64,
        height: 32,
        stride_alignment: 16,
        format: 3,
        usage: 0x60,
        timeout: 7,
        color_gamut: GraphicColorGamut::Srgb,
        transform: GraphicTransformType::RotateNone,
    };
    assert_eq!(buffer.alloc(&config, None), GSError::Ok);
    assert_eq!(buffer.get_width(), 64);
    assert_eq!(buffer.get_height(), 32);
    assert_eq!(buffer.get_stride(), 16);
    assert_eq!(buffer.get_format(), 3);
    assert_eq!(buffer.get_usage(), 0x60);
    assert_eq!(buffer.map(), GSError::Ok);
    assert_eq!(buffer.unmap(), GSError::Ok);

    buffer.set_surface_buffer_color_gamut(GraphicColorGamut::DisplayBt2020);
    assert_eq!(buffer.get_surface_buffer_color_gamut(), GraphicColorGamut::DisplayBt2020);
    buffer.set_surface_buffer_transform(GraphicTransformType::Rotate90);
    assert_eq!(buffer.get_surface_buffer_transform(), GraphicTransformType::Rotate90);
    buffer.set_surface_buffer_scaling_mode(ScalingMode::ScaleCrop);
    assert_eq!(buffer.get_surface_buffer_scaling_mode(), ScalingMode::ScaleCrop);

    assert_eq!(buffer.set_metadata(123, &456u32.to_ne_bytes(), true), GSError::Ok);
    let mut metadata = Vec::new();
    assert_eq!(buffer.get_metadata(123, &mut metadata), GSError::Ok);
    assert_eq!(metadata, 456u32.to_ne_bytes().to_vec());
}
""",
        )
    return None


def graphics_probe_case(case_id: str) -> ProbeCase | None:
    """graphics_effect 的直接 Rust probe。"""
    if case_id == "GEVisualEffectContainerTest.AddToChainedFilter_002":
        return missing_case(
            "graphics_effect",
            case_id,
            "translated GEVisualEffectContainer public API does not expose nullable add semantics",
        )

    bodies: dict[str, tuple[str, str, str]] = {
        "GEVisualEffectTest.SetParam_001": (
            "test/unittest/ge_visual_effect_test.cpp",
            "KAWASE_BLUR radius accepts int32 and stores radius 1",
            """
let mut effect = GEVisualEffect::new(GE_FILTER_KAWASE_BLUR, DrawingPaintType::Brush, None);
effect.set_param_i32(GE_FILTER_KAWASE_BLUR_RADIUS, 1);
assert_eq!(effect.impl_ref().params().kawase_params.as_ref().unwrap().radius, 1);
""",
        ),
        "GEVisualEffectTest.SetParam_002": (
            "test/unittest/ge_visual_effect_test.cpp",
            "KAWASE_BLUR radius ignores double value",
            """
let mut effect = GEVisualEffect::new(GE_FILTER_KAWASE_BLUR, DrawingPaintType::Brush, None);
effect.set_param_f64(GE_FILTER_KAWASE_BLUR_RADIUS, 1.0);
assert_ne!(effect.impl_ref().params().kawase_params.as_ref().unwrap().radius, 1);
""",
        ),
        "GEVisualEffectTest.SetParam_003": (
            "test/unittest/ge_visual_effect_test.cpp",
            "KAWASE_BLUR radius ignores string value",
            """
let mut effect = GEVisualEffect::new(GE_FILTER_KAWASE_BLUR, DrawingPaintType::Brush, None);
effect.set_param_str(GE_FILTER_KAWASE_BLUR_RADIUS, "1");
assert_ne!(effect.impl_ref().params().kawase_params.as_ref().unwrap().radius, 1);
""",
        ),
        "GEVisualEffectTest.SetParam_004": (
            "test/unittest/ge_visual_effect_test.cpp",
            "KAWASE_BLUR radius ignores int64 value",
            """
let mut effect = GEVisualEffect::new(GE_FILTER_KAWASE_BLUR, DrawingPaintType::Brush, None);
effect.set_param_i64(GE_FILTER_KAWASE_BLUR_RADIUS, 1);
assert_ne!(effect.impl_ref().params().kawase_params.as_ref().unwrap().radius, 1);
""",
        ),
        "GEVisualEffectTest.SetParam_005": (
            "test/unittest/ge_visual_effect_test.cpp",
            "RIPPLE_MASK center accepts pair<float,float>",
            """
let mut effect = GEVisualEffect::new(GE_MASK_RIPPLE, DrawingPaintType::Brush, None);
effect.set_param_pair(GE_MASK_RIPPLE_CENTER, (0.5, 0.5));
assert_eq!(effect.impl_ref().params().ripple_mask_params.as_ref().unwrap().center, (0.5, 0.5));
""",
        ),
        "GEVisualEffectTest.SetParam_006": (
            "test/unittest/ge_visual_effect_test.cpp",
            "BEZIER_WARP destination patch stores all control points",
            """
let mut effect = GEVisualEffect::new(GE_FILTER_BEZIER_WARP, DrawingPaintType::Brush, None);
let points = bezier_points();
effect.set_param_point_array(GE_FILTER_BEZIER_WARP_DESTINATION_PATCH, points);
let out = &effect.impl_ref().params().bezier_warp_params.as_ref().unwrap().destination_patch;
assert_eq!(out[11].x, points[11].x);
assert_eq!(out[11].y, points[11].y);
""",
        ),
        "GEVisualEffectTest.SetParam_007": (
            "test/unittest/ge_visual_effect_test.cpp",
            "CONTENT_LIGHT stores position and color vector params",
            """
let mut effect = GEVisualEffect::new(GE_FILTER_CONTENT_LIGHT, DrawingPaintType::Brush, None);
let position = Vector3f::new(0.0, 0.0, 0.0);
effect.set_param_vec3f(GE_FILTER_CONTENT_LIGHT_POSITION, position);
assert_eq!(effect.impl_ref().params().content_light_params.as_ref().unwrap().position, position);
let color = Vector4f::new(0.2, 0.4, 0.6, 0.5);
effect.set_param_vec4f(GE_FILTER_CONTENT_LIGHT_COLOR, color);
assert_eq!(effect.impl_ref().params().content_light_params.as_ref().unwrap().color, color);
""",
        ),
        "GEVisualEffectTest.SetParam_008": (
            "test/unittest/ge_visual_effect_test.cpp",
            "WAVE_GRADIENT_MASK center accepts pair<float,float>",
            """
let mut effect = GEVisualEffect::new(GE_MASK_WAVE_GRADIENT, DrawingPaintType::Brush, None);
effect.set_param_pair(GE_MASK_WAVE_GRADIENT_CENTER, (0.5, 0.5));
assert_eq!(effect.impl_ref().params().wave_gradient_mask_params.as_ref().unwrap().center, (0.5, 0.5));
""",
        ),
        "GEVisualEffectTest.SetParam_009": (
            "test/unittest/ge_visual_effect_test.cpp",
            "DOUBLE_RIPPLE_MASK stores both centers",
            """
let mut effect = GEVisualEffect::new(GE_MASK_DOUBLE_RIPPLE, DrawingPaintType::Brush, None);
effect.set_param_pair(GE_MASK_DOUBLE_RIPPLE_CENTER1, (0.5, 0.5));
effect.set_param_pair(GE_MASK_DOUBLE_RIPPLE_CENTER2, (0.5, 0.5));
let params = effect.impl_ref().params().double_ripple_mask_params.as_ref().unwrap();
assert_eq!(params.center1, (0.5, 0.5));
assert_eq!(params.center2, (0.5, 0.5));
""",
        ),
        "GEVisualEffectContainerTest.AddToChainedFilter_001": (
            "test/unittest/ge_visual_effect_test.cpp",
            "GEVisualEffectContainer appends effects in order",
            """
let effect = Arc::new(GEVisualEffect::new(GE_FILTER_KAWASE_BLUR, DrawingPaintType::Brush, None));
let mut container = GEVisualEffectContainer::new();
container.add_to_chained_filter(effect);
assert_eq!(container.filters().len(), 1);
assert_eq!(container.filters()[0].name(), GE_FILTER_KAWASE_BLUR);
""",
        ),
        "GEVisualEffectImplTest.GetFilterType_001": (
            "test/unittest/ge_visual_effect_impl_test.cpp",
            "GEVisualEffectImpl maps known filter names to concrete FilterType values",
            """
assert_eq!(GEVisualEffectImpl::new(GE_FILTER_KAWASE_BLUR).filter_type(), FilterType::KawaseBlur);
assert_eq!(GEVisualEffectImpl::new(GE_FILTER_GREY).filter_type(), FilterType::Grey);
assert_eq!(GEVisualEffectImpl::new(GE_FILTER_AI_BAR).filter_type(), FilterType::AIBar);
assert_eq!(GEVisualEffectImpl::new(GE_FILTER_LINEAR_GRADIENT_BLUR).filter_type(), FilterType::LinearGradientBlur);
assert_eq!(GEVisualEffectImpl::new(GE_FILTER_MESA_BLUR).filter_type(), FilterType::MESABlur);
assert_eq!(GEVisualEffectImpl::new(GE_FILTER_WATER_RIPPLE).filter_type(), FilterType::WaterRipple);
assert_eq!(GEVisualEffectImpl::new(GE_FILTER_SOUND_WAVE).filter_type(), FilterType::SoundWave);
assert_eq!(GEVisualEffectImpl::new(GE_FILTER_EDGE_LIGHT).filter_type(), FilterType::EdgeLight);
assert_eq!(GEVisualEffectImpl::new(GE_FILTER_DISPERSION).filter_type(), FilterType::Dispersion);
assert_eq!(GEVisualEffectImpl::new(GEX_SHADER_LIGHT_CAVE).filter_type(), FilterType::LightCave);
""",
        ),
        "GEVisualEffectImplTest.SetParam_001": (
            "test/unittest/ge_visual_effect_impl_test.cpp",
            "Kawase and linear-gradient-blur typed params are routed to the right fields",
            """
let mut kawase = GEVisualEffectImpl::new(GE_FILTER_KAWASE_BLUR);
kawase.set_param_i32(GE_FILTER_KAWASE_BLUR_RADIUS, 1);
assert_eq!(kawase.params().kawase_params.as_ref().unwrap().radius, 1);

let mut linear = GEVisualEffectImpl::new(GE_FILTER_LINEAR_GRADIENT_BLUR);
linear.set_param_i32(GE_FILTER_LINEAR_GRADIENT_BLUR_DIRECTION, 1);
linear.set_param_bool(GE_FILTER_LINEAR_GRADIENT_BLUR_IS_OFF_SCREEN, true);
linear.set_param_f32(GE_FILTER_LINEAR_GRADIENT_BLUR_RADIUS, 1.0);
linear.set_param_f32(GE_FILTER_LINEAR_GRADIENT_BLUR_GEO_WIDTH, 1.0);
linear.set_param_f32(GE_FILTER_LINEAR_GRADIENT_BLUR_GEO_HEIGHT, 1.0);
linear.set_param_f32(GE_FILTER_LINEAR_GRADIENT_BLUR_TRAN_X, 1.0);
linear.set_param_f32(GE_FILTER_LINEAR_GRADIENT_BLUR_TRAN_Y, 1.0);
linear.set_param_matrix(GE_FILTER_LINEAR_GRADIENT_BLUR_CANVAS_MAT, Matrix { m: [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0] });
linear.set_param_vec_pair(GE_FILTER_LINEAR_GRADIENT_BLUR_FRACTION_STOPS, vec![(0.1, 0.1)]);
let params = linear.params().linear_gradient_blur_params.as_ref().unwrap();
assert_eq!(params.direction, 1);
assert!(params.is_offscreen_canvas);
assert_eq!(params.blur_radius, 1.0);
assert_eq!(params.geo_width, 1.0);
assert_eq!(params.geo_height, 1.0);
assert_eq!(params.tran_x, 1.0);
assert_eq!(params.tran_y, 1.0);
assert_eq!(params.mat.m[1], 2.0);
assert_eq!(params.fraction_stops.len(), 1);
assert_eq!(params.fraction_stops[0], (0.1, 0.1));
""",
        ),
        "GEVisualEffectImplTest.SetParam_002": (
            "test/unittest/ge_visual_effect_impl_test.cpp",
            "AIBar and Grey float params are routed to the right fields",
            """
let mut ai_bar = GEVisualEffectImpl::new(GE_FILTER_AI_BAR);
ai_bar.set_param_f32(GE_FILTER_AI_BAR_LOW, 1.0);
ai_bar.set_param_f32(GE_FILTER_AI_BAR_HIGH, 1.0);
ai_bar.set_param_f32(GE_FILTER_AI_BAR_THRESHOLD, 1.0);
ai_bar.set_param_f32(GE_FILTER_AI_BAR_OPACITY, 1.0);
ai_bar.set_param_f32(GE_FILTER_AI_BAR_SATURATION, 1.0);
let ai = ai_bar.params().ai_bar_params.as_ref().unwrap();
assert_eq!(ai.ai_bar_low, 1.0);
assert_eq!(ai.ai_bar_high, 1.0);
assert_eq!(ai.ai_bar_threshold, 1.0);
assert_eq!(ai.ai_bar_opacity, 1.0);
assert_eq!(ai.ai_bar_saturation, 1.0);

let mut grey = GEVisualEffectImpl::new(GE_FILTER_GREY);
grey.set_param_f32(GE_FILTER_GREY_COEF_1, 1.0);
grey.set_param_f32(GE_FILTER_GREY_COEF_2, 1.0);
let grey_params = grey.params().grey_params.as_ref().unwrap();
assert_eq!(grey_params.grey_coef1, 1.0);
assert_eq!(grey_params.grey_coef2, 1.0);
""",
        ),
        "GEVisualEffectImplTest.SetParam_003": (
            "test/unittest/ge_visual_effect_impl_test.cpp",
            "empty effect remains FilterType::None after no-op setters",
            """
let mut effect = GEVisualEffectImpl::new("");
effect.set_param_i32("", 0);
effect.set_param_bool("", false);
effect.set_param_f32("", 1.0);
assert_eq!(effect.filter_type(), FilterType::None);
""",
        ),
        "GEVisualEffectImplTest.SetParam_005": (
            "test/unittest/ge_visual_effect_impl_test.cpp",
            "Kawase invalid int tag does not overwrite radius",
            """
let mut effect = GEVisualEffectImpl::new(GE_FILTER_KAWASE_BLUR);
effect.set_param_i32(GE_FILTER_KAWASE_BLUR_RADIUS, 2);
assert_eq!(effect.params().kawase_params.as_ref().unwrap().radius, 2);
effect.set_param_i32("", 3);
assert_ne!(effect.params().kawase_params.as_ref().unwrap().radius, 3);
""",
        ),
        "GEVisualEffectImplTest.SetParam_006": (
            "test/unittest/ge_visual_effect_impl_test.cpp",
            "Linear gradient invalid int/bool tags do not overwrite fields",
            """
let mut effect = GEVisualEffectImpl::new(GE_FILTER_LINEAR_GRADIENT_BLUR);
effect.set_param_i32(GE_FILTER_LINEAR_GRADIENT_BLUR_DIRECTION, 2);
assert_eq!(effect.params().linear_gradient_blur_params.as_ref().unwrap().direction, 2);
effect.set_param_i32("", 3);
assert_ne!(effect.params().linear_gradient_blur_params.as_ref().unwrap().direction, 3);
effect.set_param_bool(GE_FILTER_LINEAR_GRADIENT_BLUR_IS_OFF_SCREEN, true);
effect.set_param_bool("", false);
assert!(effect.params().linear_gradient_blur_params.as_ref().unwrap().is_offscreen_canvas);
""",
        ),
        "GEVisualEffectImplTest.SetParam_007": (
            "test/unittest/ge_visual_effect_impl_test.cpp",
            "AIBar invalid float tag does not overwrite low",
            """
let mut effect = GEVisualEffectImpl::new(GE_FILTER_AI_BAR);
effect.set_param_f32(GE_FILTER_AI_BAR_LOW, 1.0);
assert_eq!(effect.params().ai_bar_params.as_ref().unwrap().ai_bar_low, 1.0);
effect.set_param_f32("", 2.0);
assert_ne!(effect.params().ai_bar_params.as_ref().unwrap().ai_bar_low, 2.0);
""",
        ),
        "GEVisualEffectImplTest.SetParam_008": (
            "test/unittest/ge_visual_effect_impl_test.cpp",
            "Grey invalid float tag does not overwrite coef1",
            """
let mut effect = GEVisualEffectImpl::new(GE_FILTER_GREY);
effect.set_param_f32(GE_FILTER_GREY_COEF_1, 1.0);
assert_eq!(effect.params().grey_params.as_ref().unwrap().grey_coef1, 1.0);
effect.set_param_f32("", 2.0);
assert_ne!(effect.params().grey_params.as_ref().unwrap().grey_coef1, 2.0);
""",
        ),
        "GEVisualEffectImplTest.SetParam_009": (
            "test/unittest/ge_visual_effect_impl_test.cpp",
            "Linear gradient invalid float tag does not overwrite blur radius",
            """
let mut effect = GEVisualEffectImpl::new(GE_FILTER_LINEAR_GRADIENT_BLUR);
effect.set_param_f32(GE_FILTER_LINEAR_GRADIENT_BLUR_RADIUS, 1.0);
assert_eq!(effect.params().linear_gradient_blur_params.as_ref().unwrap().blur_radius, 1.0);
effect.set_param_f32("", 2.0);
assert_ne!(effect.params().linear_gradient_blur_params.as_ref().unwrap().blur_radius, 2.0);
""",
        ),
        "GEVisualEffectImplTest.SetParam_010": (
            "test/unittest/ge_visual_effect_impl_test.cpp",
            "Water ripple stores progress, center and mode",
            """
let mut effect = GEVisualEffectImpl::new(GE_FILTER_WATER_RIPPLE);
effect.set_param_f32(GE_FILTER_WATER_RIPPLE_PROGRESS, 0.5);
effect.set_param_f32(GE_FILTER_WATER_RIPPLE_RIPPLE_CENTER_X, 0.5);
effect.set_param_f32(GE_FILTER_WATER_RIPPLE_RIPPLE_CENTER_Y, 0.5);
effect.set_param_u32(GE_FILTER_WATER_RIPPLE_RIPPLE_MODE, 1);
let params = effect.params().water_ripple_params.as_ref().unwrap();
assert_eq!(params.progress, 0.5);
assert_eq!(params.ripple_center_x, 0.5);
assert_eq!(params.ripple_center_y, 0.5);
assert_eq!(params.ripple_mode, 1);
""",
        ),
        "GEVisualEffectImplTest.SetParam_011": (
            "test/unittest/ge_visual_effect_impl_test.cpp",
            "wrong typed water/kawase params are ignored",
            """
let mut water = GEVisualEffectImpl::new(GE_FILTER_WATER_RIPPLE);
water.set_param_f64(GE_FILTER_WATER_RIPPLE_PROGRESS, 0.5);
assert_ne!(water.params().water_ripple_params.as_ref().unwrap().progress, 0.5);

let mut kawase = GEVisualEffectImpl::new(GE_FILTER_KAWASE_BLUR);
kawase.set_param_u32("GE_FILTER_KAWASE_BLUR_RADIUS", 1);
assert_ne!(kawase.params().kawase_params.as_ref().unwrap().radius, 1);
kawase.set_param_str("GE_FILTER_KAWASE_BLUR_RADIUS", "1");
assert_ne!(kawase.params().kawase_params.as_ref().unwrap().radius, 1);
""",
        ),
        "GEVisualEffectImplTest.SetParam_026": (
            "test/unittest/ge_visual_effect_impl_test.cpp",
            "ColorGradientEffect stores color count, first color and first position",
            """
let mut effect = GEVisualEffectImpl::new(GEX_SHADER_COLOR_GRADIENT_EFFECT);
let color = Vector4f::new(0.0, 0.0, 0.0, 0.0);
effect.set_param_f32(GEX_SHADER_COLOR_GRADIENT_EFFECT_COLOR_NUMBER, 1.0);
effect.set_param_vec4f(GEX_SHADER_COLOR_GRADIENT_EFFECT_COLOR0, color);
effect.set_param_pair(GEX_SHADER_COLOR_GRADIENT_EFFECT_POS0, (0.0, 0.0));
let params = effect.params().color_gradient_effect_params.as_ref().unwrap();
assert_eq!(params.color_num, 1.0);
assert_eq!(params.colors[0], color);
assert_eq!(params.positions[0], Point::new(0.0, 0.0));
""",
        ),
        "GEVisualEffectImplTest.SetSoundWaveParams001": (
            "test/unittest/ge_visual_effect_impl_test.cpp",
            "SoundWave float params are routed to sound wave fields",
            """
let mut effect = GEVisualEffectImpl::new(GE_FILTER_SOUND_WAVE);
effect.set_param_f32(GE_FILTER_SOUND_WAVE_COLORPROGRESS, 0.5);
effect.set_param_f32(GE_FILTER_SOUND_WAVE_SOUNDINTENSITY, 1.0);
effect.set_param_f32(GE_FILTER_SOUND_WAVE_SHOCKWAVEALPHA_A, 0.6);
effect.set_param_f32(GE_FILTER_SOUND_WAVE_SHOCKWAVEALPHA_B, 1.0);
effect.set_param_f32(GE_FILTER_SOUND_WAVE_SHOCKWAVEPROGRESS_A, 1.0);
effect.set_param_f32(GE_FILTER_SOUND_WAVE_SHOCKWAVEPROGRESS_B, 1.0);
effect.set_param_f32(GE_FILTER_SOUND_WAVE_TOTAL_ALPHA, 0.5);
let params = effect.params().sound_wave_params.as_ref().unwrap();
assert_eq!(params.color_progress, 0.5);
assert_eq!(params.sound_intensity, 1.0);
assert_eq!(params.shock_wave_alpha_a, 0.6);
assert_eq!(params.shock_wave_alpha_b, 1.0);
assert_eq!(params.shock_wave_progress_a, 1.0);
assert_eq!(params.shock_wave_progress_b, 1.0);
assert_eq!(params.shock_wave_total_alpha, 0.5);
""",
        ),
        "GEVisualEffectImplTest.SetSoundWaveParam002": (
            "test/unittest/ge_visual_effect_impl_test.cpp",
            "empty effect has no sound wave params and invalid tag is ignored",
            """
let mut empty = GEVisualEffectImpl::new("");
empty.set_param_f32(GE_FILTER_SOUND_WAVE_COLORPROGRESS, 1.2);
assert!(empty.params().sound_wave_params.is_none());

let mut sound = GEVisualEffectImpl::new(GE_FILTER_SOUND_WAVE);
sound.set_param_f32("", 1.2);
assert_ne!(sound.params().sound_wave_params.as_ref().unwrap().shock_wave_progress_b, 1.2);
""",
        ),
        "GEVisualEffectImplTest.SetParam_013": (
            "test/unittest/ge_visual_effect_impl_test.cpp",
            "Ripple mask stores radius, width and offset",
            """
let mut effect = GEVisualEffectImpl::new(GE_MASK_RIPPLE);
effect.set_param_f32(GE_MASK_RIPPLE_RADIUS, 0.5);
effect.set_param_f32(GE_MASK_RIPPLE_WIDTH, 0.6);
effect.set_param_f32(GE_MASK_RIPPLE_WIDTH_CENTER_OFFSET, 0.7);
let params = effect.params().ripple_mask_params.as_ref().unwrap();
assert_eq!(params.radius, 0.5);
assert_eq!(params.width, 0.6);
assert_eq!(params.width_center_offset, 0.7);
""",
        ),
        "GEVisualEffectImplTest.SetParam_014": (
            "test/unittest/ge_visual_effect_impl_test.cpp",
            "Ripple center and displacement factor store pair params",
            """
let mut ripple = GEVisualEffectImpl::new(GE_MASK_RIPPLE);
ripple.set_param_pair(GE_MASK_RIPPLE_CENTER, (0.5, 0.5));
assert_eq!(ripple.params().ripple_mask_params.as_ref().unwrap().center, (0.5, 0.5));

let mut displacement = GEVisualEffectImpl::new(GE_FILTER_DISPLACEMENT_DISTORT);
displacement.set_param_pair(GE_FILTER_DISPLACEMENT_DISTORT_FACTOR, (0.5, 0.5));
assert_eq!(displacement.params().displacement_distort_params.as_ref().unwrap().factor, (0.5, 0.5));
""",
        ),
        "GEVisualEffectImplTest.SetParam_016": (
            "test/unittest/ge_visual_effect_impl_test.cpp",
            "BezierWarp destination patch stores all control points",
            """
let mut effect = GEVisualEffectImpl::new(GE_FILTER_BEZIER_WARP);
let points = bezier_points();
effect.set_param_point_array(GE_FILTER_BEZIER_WARP_DESTINATION_PATCH, points);
let out = &effect.params().bezier_warp_params.as_ref().unwrap().destination_patch;
assert_eq!(out[11].x, points[11].x);
assert_eq!(out[11].y, points[11].y);
""",
        ),
        "GEVisualEffectImplTest.SetParamBezierWarpTest_001": (
            "test/unittest/ge_visual_effect_impl_test.cpp",
            "BezierWarp exposes destination patch only for BezierWarp effects",
            """
let edge = GEVisualEffectImpl::new(GE_FILTER_EDGE_LIGHT);
assert!(edge.params().bezier_warp_params.is_none());

let mut bezier = GEVisualEffectImpl::new(GE_FILTER_BEZIER_WARP);
bezier.set_param_pair(GE_FILTER_BEZIER_WARP_CONTROL_POINT0, (0.5, 0.5));
bezier.set_param_pair(GE_FILTER_BEZIER_WARP_CONTROL_POINT11, (1.0, 1.0));
let out = &bezier.params().bezier_warp_params.as_ref().unwrap().destination_patch;
assert_eq!(out[0].x, 0.5);
assert_eq!(out[11].y, 1.0);
""",
        ),
        "GEVisualEffectImplTest.SetParamDispersion_001": (
            "test/unittest/ge_visual_effect_impl_test.cpp",
            "Dispersion stores opacity and RGB offsets",
            """
let mut effect = GEVisualEffectImpl::new(GE_FILTER_DISPERSION);
effect.set_param_f32(GE_FILTER_DISPERSION_OPACITY, 0.5);
effect.set_param_pair(GE_FILTER_DISPERSION_RED_OFFSET, (0.5, 0.5));
effect.set_param_pair(GE_FILTER_DISPERSION_GREEN_OFFSET, (0.5, 0.5));
effect.set_param_pair(GE_FILTER_DISPERSION_BLUE_OFFSET, (0.5, 0.5));
let params = effect.params().dispersion_params.as_ref().unwrap();
assert_eq!(params.opacity, 0.5);
assert_eq!(params.red_offset, (0.5, 0.5));
assert_eq!(params.green_offset, (0.5, 0.5));
assert_eq!(params.blue_offset, (0.5, 0.5));
""",
        ),
        "GEVisualEffectImplTest.SetWaterRippleParams_001": (
            "test/unittest/ge_visual_effect_impl_test.cpp",
            "WaterRipple progress stores float value",
            """
let mut effect = GEVisualEffectImpl::new(GE_FILTER_WATER_RIPPLE);
effect.set_param_f32(GE_FILTER_WATER_RIPPLE_PROGRESS, 0.5);
assert_eq!(effect.params().water_ripple_params.as_ref().unwrap().progress, 0.5);
""",
        ),
        "GEVisualEffectImplTest.SetWaterRippleParams_002": (
            "test/unittest/ge_visual_effect_impl_test.cpp",
            "WaterRipple invalid literal tag does not overwrite progress",
            """
let mut effect = GEVisualEffectImpl::new(GE_FILTER_WATER_RIPPLE);
effect.set_param_f32("GE_FILTER_WATER_RIPPLE_PROGRESS", 0.5);
assert_ne!(effect.params().water_ripple_params.as_ref().unwrap().progress, 0.5);
""",
        ),
        "GEVisualEffectImplTest.GetMESAParams_001": (
            "test/unittest/ge_visual_effect_impl_test.cpp",
            "MESA blur stores radius, grey coefs, tile mode and dimensions",
            """
let mut effect = GEVisualEffectImpl::new(GE_FILTER_MESA_BLUR);
effect.set_param_i32(GE_FILTER_MESA_BLUR_RADIUS, 1);
effect.set_param_f32(GE_FILTER_MESA_BLUR_GREY_COEF_1, 1.0);
effect.set_param_f32(GE_FILTER_MESA_BLUR_GREY_COEF_2, 1.0);
effect.set_param_f32(GE_FILTER_MESA_BLUR_STRETCH_OFFSET_X, 0.0);
effect.set_param_f32(GE_FILTER_MESA_BLUR_STRETCH_OFFSET_Y, 0.0);
effect.set_param_f32(GE_FILTER_MESA_BLUR_STRETCH_OFFSET_Z, 0.0);
effect.set_param_f32(GE_FILTER_MESA_BLUR_STRETCH_OFFSET_W, 0.0);
effect.set_param_i32(GE_FILTER_MESA_BLUR_STRETCH_TILE_MODE, 0);
effect.set_param_f32(GE_FILTER_MESA_BLUR_STRETCH_WIDTH, 0.0);
effect.set_param_f32(GE_FILTER_MESA_BLUR_STRETCH_HEIGHT, 0.0);
let params = effect.params().mesa_params.as_ref().unwrap();
assert_eq!(params.radius, 1);
assert_eq!(params.grey_coef1, 1.0);
assert_eq!(params.grey_coef2, 1.0);
assert_eq!(params.tile_mode, 0);
""",
        ),
        "GEVisualEffectImplTest.SetParam_017": (
            "test/unittest/ge_visual_effect_impl_test.cpp",
            "SoundWave vector colors are routed only on sound wave effects",
            """
let mut empty = GEVisualEffectImpl::new("");
empty.set_param_vec4f(GE_FILTER_SOUND_WAVE_COLOR_A, Vector4f::new(0.0, 1.0, 1.0, 1.0));
assert!(empty.params().sound_wave_params.is_none());

let mut sound = GEVisualEffectImpl::new(GE_FILTER_SOUND_WAVE);
let color_a = Vector4f::new(0.0, 1.0, 1.0, 1.0);
let color_b = Vector4f::new(1.0, 0.0, 1.0, 1.0);
let color_c = Vector4f::new(1.0, 1.0, 0.0, 1.0);
sound.set_param_vec4f(GE_FILTER_SOUND_WAVE_COLOR_A, color_a);
sound.set_param_vec4f(GE_FILTER_SOUND_WAVE_COLOR_B, color_b);
sound.set_param_vec4f(GE_FILTER_SOUND_WAVE_COLOR_C, color_c);
let params = sound.params().sound_wave_params.as_ref().unwrap();
assert_eq!(params.color_a.x, 0.0);
assert_eq!(params.color_b.y, 0.0);
assert_eq!(params.color_c.z, 0.0);
""",
        ),
        "GEVisualEffectImplTest.SetParam_020": (
            "test/unittest/ge_visual_effect_impl_test.cpp",
            "ContentLight stores intensity, position and color only on content light effects",
            """
let mut empty = GEVisualEffectImpl::new("");
empty.set_param_f32(GE_FILTER_CONTENT_LIGHT_INTENSITY, 0.5);
assert!(empty.params().content_light_params.is_none());

let mut effect = GEVisualEffectImpl::new(GE_FILTER_CONTENT_LIGHT);
let position = Vector3f::new(0.0, 0.0, 0.0);
let color = Vector4f::new(0.3, 0.6, 0.9, 0.0);
effect.set_param_f32(GE_FILTER_CONTENT_LIGHT_INTENSITY, 0.5);
effect.set_param_vec3f(GE_FILTER_CONTENT_LIGHT_POSITION, position);
effect.set_param_vec4f(GE_FILTER_CONTENT_LIGHT_COLOR, color);
let params = effect.params().content_light_params.as_ref().unwrap();
assert_eq!(params.intensity, 0.5);
assert_eq!(params.position, position);
assert_eq!(params.color, color);
""",
        ),
        "GEVisualEffectImplTest.SetParam_022": (
            "test/unittest/ge_visual_effect_impl_test.cpp",
            "WaveGradientMask stores width, radii, turbulence and center",
            """
let mut effect = GEVisualEffectImpl::new(GE_MASK_WAVE_GRADIENT);
effect.set_param_f32(GE_MASK_WAVE_GRADIENT_WIDTH, 0.5);
effect.set_param_f32(GE_MASK_WAVE_GRADIENT_TURBULENCE_STRENGTH, 0.5);
effect.set_param_f32(GE_MASK_WAVE_GRADIENT_BLUR_RADIUS, 0.5);
effect.set_param_f32(GE_MASK_WAVE_GRADIENT_PROPAGATION_RADIUS, 0.5);
effect.set_param_pair(GE_MASK_WAVE_GRADIENT_CENTER, (-2.5, -2.5));
let params = effect.params().wave_gradient_mask_params.as_ref().unwrap();
assert_eq!(params.width, 0.5);
assert_eq!(params.turbulence_strength, 0.5);
assert_eq!(params.blur_radius, 0.5);
assert_eq!(params.propagation_radius, 0.5);
assert_eq!(params.center, (-2.5, -2.5));
""",
        ),
        "GEVisualEffectImplTest.SetParam_024": (
            "test/unittest/ge_visual_effect_impl_test.cpp",
            "DoubleRippleMask stores centers, radius, width and turbulence",
            """
let mut effect = GEVisualEffectImpl::new(GE_MASK_DOUBLE_RIPPLE);
effect.set_param_pair(GE_MASK_DOUBLE_RIPPLE_CENTER1, (-2.5, -2.5));
effect.set_param_pair(GE_MASK_DOUBLE_RIPPLE_CENTER2, (2.5, 2.5));
effect.set_param_f32(GE_MASK_DOUBLE_RIPPLE_RADIUS, 0.5);
effect.set_param_f32(GE_MASK_DOUBLE_RIPPLE_WIDTH, 0.5);
effect.set_param_f32(GE_MASK_DOUBLE_RIPPLE_TURBULENCE, 0.5);
let params = effect.params().double_ripple_mask_params.as_ref().unwrap();
assert_eq!(params.center1, (-2.5, -2.5));
assert_eq!(params.center2, (2.5, 2.5));
assert_eq!(params.radius, 0.5);
assert_eq!(params.width, 0.5);
assert_eq!(params.turbulence, 0.5);
""",
        ),
    }
    item = bodies.get(case_id)
    if item is None:
        return None
    source_file, assertion, body = item
    return ProbeCase(
        "graphics_effect",
        case_id,
        source_file,
        (assertion,),
        f"""
use std::sync::Arc;
use {{{{crate}}}}::*;

fn bezier_points() -> [Point; POINT_NUM] {{
    [
        Point::new(1.0, 2.0), Point::new(3.0, 4.0), Point::new(5.0, 6.0),
        Point::new(7.0, 8.0), Point::new(9.0, 10.0), Point::new(11.0, 12.0),
        Point::new(13.0, 14.0), Point::new(15.0, 16.0), Point::new(17.0, 18.0),
        Point::new(19.0, 20.0), Point::new(21.0, 22.0), Point::new(23.0, 24.0),
    ]
}}

fn main() {{
    {body}
}}
""",
    )


def ets_probe_case(case_id: str) -> ProbeCase | None:
    """ets_ecmascript_builtins 的直接 Rust probe。"""
    if case_id in OHOS_PROFILES.supported_cases_for_module("ets_ecmascript_builtins"):
        return missing_case(
            "ets_ecmascript_builtins",
            case_id,
            "translated crate exposes Ark runtime extern C entrypoints requiring EcmaRuntimeCallInfo, not a runtime-free Rust public API",
        )
    return None


def ipc_native_probe_case(case_id: str) -> ProbeCase | None:
    """ipc_native 的直接 Rust probe。"""
    if case_id == "MessageOptionTest.MessageOptionInit001":
        return missing_case(
            "ipc_native",
            case_id,
            "translated crate does not expose the C MessageOptionInit/RPC_DEFAULT_SEND_WAIT_TIME/args surface required by this case",
        )
    if case_id == "IpcIoTest.WriteReadInt32001":
        return missing_case(
            "ipc_native",
            case_id,
            "translated crate does not expose the IpcIo/IpcIoInit/WriteInt32/ReadInt32 public surface required by this case",
        )
    return None


def notification_ans_probe_case(case_id: str) -> ProbeCase | None:
    """notification_ans_service 的直接 Rust probe。"""
    if case_id in {
        "DistributedDeviceStatusTest.SetDeviceStatus_100",
        "DistributedDeviceStatusTest.SetDeviceStatus_200",
        "DistributedDeviceStatusTest.SetDeviceStatus_300",
        "DistributedDeviceStatusTest.SetDeviceStatus_400",
    }:
        return missing_case(
            "notification_ans_service",
            case_id,
            "translated crate does not expose the three-argument SetDeviceStatus(controlFlag) and map Find surface required by this case",
        )
    return None


def relational_rdb_probe_case(case_id: str) -> ProbeCase | None:
    """relational_rdb 的直接 Rust probe。"""
    body_by_case: dict[str, tuple[str, str, str]] = {
        "SqliteUtilsTest.SqliteUtils_Test_001": ("test/native/rdb/unittest/sqlite_utils_test.cpp", "anonymous masks long rdb db file names", 'assert_eq!(SqliteUtils::anonymous("30005245854585524412855412_rdb_test.db"), "300***.db");'),
        "SqliteUtilsTest.SqliteUtils_Test_007": ("test/native/rdb/unittest/sqlite_utils_test.cpp", "anonymous masks path and long db filename", 'assert_eq!(SqliteUtils::anonymous("file /data/stage/el2/database/rdb/ddddddd/30005245854585524412855412_rdb_test.db"), "file /***/el2/***/300***.db");'),
        "SqliteUtilsTest.SqliteUtils_Test_009": ("test/native/rdb/unittest/sqlite_utils_test.cpp", "anonymous masks alpha-numeric db filename", 'assert_eq!(SqliteUtils::anonymous("file /data/stage/el2/database/rdb/ddddddd/3E00mnj5H54efg5G4K1ABC5412_rdb_test.db"), "file /***/el2/***/3E0***.db");'),
        "SqliteUtilsTest.SqliteUtils_Test_0011": ("test/native/rdb/unittest/sqlite_utils_test.cpp", "anonymous masks db filename", 'assert_eq!(SqliteUtils::anonymous("30005245854585524412855412.db"), "300***.db");'),
        "SqliteUtilsTest.SqliteUtils_Test_0013": ("test/native/rdb/unittest/sqlite_utils_test.cpp", "anonymous masks short db filename stem", 'assert_eq!(SqliteUtils::anonymous("123edf4.db"), "123***.db");'),
        "SqliteUtilsTest.SqliteUtils_Test_0016": ("test/native/rdb/unittest/sqlite_utils_test.cpp", "anonymous masks underscore db filename", 'assert_eq!(SqliteUtils::anonymous("__23edf__.db"), "__2***.db");'),
        "SqliteUtilsTest.SqliteUtils_Test_0021": ("test/native/rdb/unittest/sqlite_utils_test.cpp", "anonymous masks wal filename", 'assert_eq!(SqliteUtils::anonymous("linker_reborn.db-wal"), "lin***wal");'),
        "SqliteUtilsTest.SqliteUtils_Test_0022": ("test/native/rdb/unittest/sqlite_utils_test.cpp", "anonymous masks grow wal filename", 'assert_eq!(SqliteUtils::anonymous("linker_grow.db-wal"), "lin***wal");'),
        "SqliteUtilsTest.SqliteUtils_Test_0023": ("test/native/rdb/unittest/sqlite_utils_test.cpp", "anonymous masks wal path", 'assert_eq!(SqliteUtils::anonymous("file /data/stage/el2/database/rdb/ddddddd/linker_reborn.db-wal"), "file /***/el2/***/lin***wal");'),
        "SqliteUtilsTest.Anonymous_001": ("test/native/rdb/unittest/sqlite_utils_test.cpp", "anonymous handles short and medium strings", 'assert_eq!(SqliteUtils::anonymous(""), ""); assert_eq!(SqliteUtils::anonymous("x"), "x**"); assert_eq!(SqliteUtils::anonymous("xxxxxxxxx"), "xxx***xxx");'),
        "SqliteUtilsTest.SqlAnonymous_001": ("test/native/rdb/unittest/sqlite_utils_test.cpp", "sql_anonymous masks SQL identifiers", 'assert_eq!(SqliteUtils::sql_anonymous("SELECT * FROM users WHERE id = 1"), "SELECT * FROM use*** WHERE i** = 1");'),
        "SqliteUtilsTest.SqlAnonymous_002": ("test/native/rdb/unittest/sqlite_utils_test.cpp", "sql_anonymous preserves non-SQL log text", 'assert_eq!(SqliteUtils::sql_anonymous("Fd 7 enable del monitor go wrong, errno = 13"), "Fd 7 enable del monitor go wrong, errno = 13");'),
        "SqliteUtilsTest.SqlAnonymous_003": ("test/native/rdb/unittest/sqlite_utils_test.cpp", "sql_anonymous masks long numeric tokens", 'assert_eq!(SqliteUtils::sql_anonymous("30005245854585524412855412 123edf4 30005 300052"), "***5412 ***edf4 30005 ***052");'),
        "SqliteUtilsTest.SqliteUtils_Test_0024": ("test/native/rdb/unittest/sqlite_utils_test.cpp", "delete_folder returns zero for nonexistent folder", 'assert_eq!(SqliteUtils::delete_folder("non_exist_folder/random123"), 0);'),
        "SqliteUtilsTest.SqliteUtils_Test_0025": ("test/native/rdb/unittest/sqlite_utils_test.cpp", "set_slave_restoring fails for nonexistent parent path", 'assert_ne!(SqliteUtils::set_slave_restoring("non_exist_folder/non_exist_file", true), 0);'),
        "RdbUtilsTest.RdbStore_SqliteUtils_001": ("test/native/rdb/unittest/rdb_utils_test.cpp", "is_special recognizes attach/detach statement types", "assert!(SqliteUtils::is_special(SqlStatementType::Attach)); assert!(SqliteUtils::is_special(SqlStatementType::Detach)); assert!(!SqliteUtils::is_special(SqlStatementType::Begin));"),
        "RdbUtilsTest.RdbStore_SqliteUtils_004": ("test/native/rdb/unittest/rdb_utils_test.cpp", "surround keeps empty string empty when delimiters are empty", 'assert_eq!(string_utils::surround("", "", ""), "");'),
        "RdbUtilsTest.RdbStore_SqliteUtils_005": ("test/native/rdb/unittest/rdb_utils_test.cpp", "surround quotes non-empty string", 'assert_eq!(string_utils::surround("AND", "\\"", "\\""), "\\"AND\\"");'),
        "RdbUtilsTest.RdbStore_SqliteUtils_006": ("test/native/rdb/unittest/rdb_utils_test.cpp", "get_file_size returns zero for empty path", 'assert_eq!(SqliteUtils::get_file_size(""), 0);'),
        "RdbUtilsTest.RdbStore_SqliteUtils_007": ("test/native/rdb/unittest/rdb_utils_test.cpp", "get_file_size returns zero for missing file", 'assert_eq!(SqliteUtils::get_file_size("act.txt"), 0);'),
        "RdbUtilsTest.GetSqlStatementType_001": ("test/native/rdb/unittest/rdb_utils_test.cpp", "get_sql_statement_type classifies common SQL statements", 'assert_eq!(SqliteUtils::get_sql_statement_type("select * from text"), SqlStatementType::Select); assert_eq!(SqliteUtils::get_sql_statement_type("update test set id = ?"), SqlStatementType::Update); assert_eq!(SqliteUtils::get_sql_statement_type("INSERT INTO test"), SqlStatementType::Insert); assert_eq!(SqliteUtils::get_sql_statement_type("PROCESS"), SqlStatementType::Other);'),
        "RdbUtilsTest.GetSqlStatementType_002": ("test/native/rdb/unittest/rdb_utils_test.cpp", "get_sql_statement_type skips leading whitespace", 'assert_eq!(SqliteUtils::get_sql_statement_type("   select * from text"), SqlStatementType::Select); assert_eq!(SqliteUtils::get_sql_statement_type("\\r\\nupdate test set id = ?"), SqlStatementType::Update); assert_eq!(SqliteUtils::get_sql_statement_type("~!@# attach database ? as ?"), SqlStatementType::Other);'),
        "RdbUtilsTest.GetAreaTest": ("test/native/rdb/unittest/rdb_utils_test.cpp", "get_area extracts el2 only from path segment", 'assert_eq!(SqliteUtils::get_area("data/app/el2/database"), "el2"); assert_eq!(SqliteUtils::get_area("data/app/database"), ""); assert_eq!(SqliteUtils::get_area("data/app/el2database"), "");'),
        "ValuesBucketTest.Values_Object_001": ("test/native/rdb/unittest/rdb_value_bucket_test.cpp", "ValueObject roundtrips primitive values", 'assert_eq!(ValueObject::from(1i32).as_int().unwrap(), 1); assert_eq!(ValueObject::from(1i64).as_int().unwrap(), 1); assert_eq!(ValueObject::from(1.0f64).as_double().unwrap(), 1.0); assert_eq!(ValueObject::from(true).as_bool().unwrap(), true); assert_eq!(ValueObject::from("test").as_str().unwrap(), "test"); assert_eq!(ValueObject::from(vec![1u8, 2u8]).as_blob().unwrap().len(), 2);'),
        "ValuesBucketTest.Values_Object_002": ("test/native/rdb/unittest/rdb_value_bucket_test.cpp", "ValueObject invalid getters return None", 'let value = ValueObject::Nil; assert!(value.as_int().is_none()); assert!(value.as_double().is_none()); assert!(value.as_bool().is_none()); assert!(value.as_str().is_none()); assert!(value.as_blob().is_none());'),
        "RdbStoreConfigTest.RdbStoreConfig_027": ("test/native/rdb/unittest/rdb_store_config_test.cpp", "RdbStoreConfig data_group_id setter/getter roundtrips", 'let mut config = RdbStoreConfig::simple("/tmp/config_test.db"); config.set_data_group_id("123456".to_string()); assert_eq!(config.get_data_group_id(), "123456");'),
        "RdbStoreConfigTest.RdbStoreConfig_028": ("test/native/rdb/unittest/rdb_store_config_test.cpp", "RdbStoreConfig auto_clean setter/getter roundtrips", 'let mut config = RdbStoreConfig::simple("/tmp/config_test.db"); config.set_auto_clean(false); assert_eq!(config.get_auto_clean(), false);'),
        "RdbStoreConfigTest.RdbStoreConfig_030": ("test/native/rdb/unittest/rdb_store_config_test.cpp", "RdbStoreConfig read_time clamps to 1..300", 'let mut config = RdbStoreConfig::simple("/tmp/config_test.db"); config.set_read_time(10); assert_eq!(config.get_read_time(), 10); config.set_read_time(0); assert_eq!(config.get_read_time(), 1); config.set_read_time(301); assert_eq!(config.get_read_time(), 300);'),
        "RdbStoreConfigTest.RdbStoreConfig_031": ("test/native/rdb/unittest/rdb_store_config_test.cpp", "RdbStoreConfig allow_rebuild setter/getter roundtrips", 'let mut config = RdbStoreConfig::simple("/tmp/config_test.db"); config.set_allow_rebuild(false); assert_eq!(config.get_allow_rebuild(), false); config.set_allow_rebuild(true); assert_eq!(config.get_allow_rebuild(), true);'),
        "RdbStoreConfigTest.RdbStoreConfig_032": ("test/native/rdb/unittest/rdb_store_config_test.cpp", "RdbStoreConfig write_time clamps to 1..300", 'let mut config = RdbStoreConfig::simple("/tmp/config_test.db"); config.set_write_time(10); assert_eq!(config.get_write_time(), 10); config.set_write_time(0); assert_eq!(config.get_write_time(), 1); config.set_write_time(301); assert_eq!(config.get_write_time(), 300);'),
        "RdbStoreConfigTest.RdbStoreConfig_039": ("test/native/rdb/unittest/rdb_store_config_test.cpp", "RdbStoreConfig enable_semantic_index defaults false", 'let config = RdbStoreConfig::simple("/tmp/config_test.db"); assert_eq!(config.get_enable_semantic_index(), false);'),
        "RdbStoreConfigTest.RdbStoreConfig_040": ("test/native/rdb/unittest/rdb_store_config_test.cpp", "RdbStoreConfig enable_semantic_index setter/getter roundtrips", 'let mut config = RdbStoreConfig::simple("/tmp/config_test.db"); config.set_enable_semantic_index(true); assert_eq!(config.get_enable_semantic_index(), true); config.set_enable_semantic_index(false); assert_eq!(config.get_enable_semantic_index(), false);'),
    }
    item = body_by_case.get(case_id)
    if item is None:
        return None
    source_file, assertion, body = item
    return ProbeCase(
        "relational_rdb",
        case_id,
        source_file,
        (assertion,),
        f"""
use {{{{crate}}}}::{{RdbStoreConfig, ValueObject}};
use {{{{crate}}}}::sqlite::utils::{{SqliteUtils, SqlStatementType}};
use {{{{crate}}}}::util::string_utils;

fn main() {{
    {body}
}}
""",
    )


def wmserver_probe_case(case_id: str) -> ProbeCase | None:
    """wmserver 的直接 Rust probe。"""
    if case_id == "WmsUtilsTest.IsFixedOrientation02":
        return missing_case(
            "wmserver",
            case_id,
            "translated crate does not expose Orientation::Sensor required by this source case",
        )
    body_by_case = {
        "WmsUtilsTest.IsFixedOrientation01": ("fixed horizontal fullscreen is fixed orientation", "assert!(WmsUtils::is_fixed_orientation(Orientation::Horizontal, WindowMode::Fullscreen, 0));"),
        "WmsUtilsTest.IsFixedOrientation03": ("unspecified fullscreen is not fixed orientation", "assert!(!WmsUtils::is_fixed_orientation(Orientation::Unspecified, WindowMode::Fullscreen, 0));"),
        "WmsUtilsTest.IsFixedOrientation04": ("NEED_AVOID flag prevents fixed orientation", "assert!(!WmsUtils::is_fixed_orientation(Orientation::Horizontal, WindowMode::Fullscreen, WindowFlag::NeedAvoid as u32));"),
        "WmsUtilsTest.IsFixedOrientation05": ("floating horizontal window is not fixed orientation", "assert!(!WmsUtils::is_fixed_orientation(Orientation::Horizontal, WindowMode::Floating, 0));"),
        "WmsUtilsTest.IsExpectedRotateLandscapeWindow01": ("vertical portrait does not rotate landscape", "assert!(!WmsUtils::is_expected_rotate_landscape_window(Orientation::Vertical, DisplayOrientation::Portrait, 0));"),
        "WmsUtilsTest.IsExpectedRotatableWindow01": ("NEED_AVOID flag prevents expected rotatable window", "assert!(!WmsUtils::is_expected_rotatable_window(Orientation::Vertical, DisplayOrientation::Portrait, WindowMode::Fullscreen, WindowFlag::NeedAvoid as u32, false));"),
        "WmsUtilsTest.IsExpectedRotatableWindow02": ("vertical portrait fullscreen is not rotatable", "assert!(!WmsUtils::is_expected_rotatable_window(Orientation::Vertical, DisplayOrientation::Portrait, WindowMode::Fullscreen, 0, false));"),
        "WmsUtilsTest.IsExpectedRotatableWindow03": ("vertical portrait fullscreen remains not rotatable", "assert!(!WmsUtils::is_expected_rotatable_window(Orientation::Vertical, DisplayOrientation::Portrait, WindowMode::Fullscreen, 0, false));"),
        "WmsUtilsTest.IsExpectedRotatableWindow04": ("restricted reverse vertical portrait is not rotatable", "assert!(!WmsUtils::is_expected_rotatable_window(Orientation::ReverseVertical, DisplayOrientation::Portrait, WindowMode::Fullscreen, 0, true));"),
        "WmsUtilsTest.IsExpectedRotatableWindow05": ("unrestricted reverse vertical portrait fullscreen is rotatable", "assert!(WmsUtils::is_expected_rotatable_window(Orientation::ReverseVertical, DisplayOrientation::Portrait, WindowMode::Fullscreen, 0, false));"),
        "WmsUtilsTest.IsExpectedRotatableWindow06": ("floating reverse vertical portrait is not rotatable", "assert!(!WmsUtils::is_expected_rotatable_window(Orientation::ReverseVertical, DisplayOrientation::Portrait, WindowMode::Floating, 0, false));"),
    }
    item = body_by_case.get(case_id)
    if item is None:
        return None
    assertion, body = item
    return ProbeCase(
        "wmserver",
        case_id,
        "test/unittest/wms_utils_test.cpp",
        (assertion,),
        f"""
use {{{{crate}}}}::{{DisplayOrientation, Orientation, WindowFlag, WindowMode}};
use {{{{crate}}}}::utils::WmsUtils;

fn main() {{
    {body}
}}
""",
    )


def build_probe_case(module: str, case_id: str) -> ProbeCase:
    """为单个 OHOS case 构造 probe；无法公平表达时返回 missing_probe。"""
    builders = {
        "audio_hdiadapter_new": audio_probe_case,
        "deviceprofile_core": deviceprofile_probe_case,
        "distributedhardwarefwkservice": distributedhardware_probe_case,
        "graphic_surface": graphic_surface_probe_case,
        "graphics_effect": graphics_probe_case,
        "ets_ecmascript_builtins": ets_probe_case,
        "ipc_native": ipc_native_probe_case,
        "notification_ans_service": notification_ans_probe_case,
        "relational_rdb": relational_rdb_probe_case,
        "wmserver": wmserver_probe_case,
    }
    builder = builders.get(module)
    if builder is not None:
        probe = builder(case_id)
        if probe is not None:
            return probe
    return missing_case(
        module,
        case_id,
        "no direct public Rust API probe is defined for this OHOS case without FFI/gtest forwarding",
    )


def module_cases(module: str) -> list[ProbeCase]:
    """生成模块 case 列表。"""
    return [build_probe_case(module, case_id) for case_id in OHOS_PROFILES.supported_cases_for_module(module)]


def manifest_payload(modules: list[str], claude_runs_root: Path, ohos_root: Path, stamp: str) -> dict[str, Any]:
    """生成实验 manifest。"""
    return {
        "suite": "claudecode_only_ohos_real_probe",
        "method": "claude_code",
        "modules": modules,
        "claude_runs_root": str(claude_runs_root),
        "claude_run_stamp": stamp,
        "ohos_root": str(ohos_root),
        "execution": "cargo run --quiet --offline over temporary Rust probe crates",
        "excluded_execution": ["OHOS gtest forwarding", "C++ FFI adapters", "staticlib injection"],
        "samples": {
            module: [
                {
                    "case_id": case.case_id,
                    "source_file": case.source_file,
                    "semantic_assertions": list(case.semantic_assertions),
                    "adapted": case.code is not None,
                    "missing_reason": case.missing_reason,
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
            "adapted": False,
            "status": "failed",
            "passed": False,
            "infrastructure_error": False,
            "failure_kind": "missing_translated_surface",
            "missing_reason": probe.missing_reason,
        }
    elif crate_dir is None:
        result = {
            "module": probe.module,
            "case_id": probe.case_id,
            "source_file": probe.source_file,
            "semantic_assertions": list(probe.semantic_assertions),
            "adapted": True,
            "status": "error",
            "passed": False,
            "infrastructure_error": True,
            "failure_kind": "infrastructure",
            "missing_reason": "ClaudeCode output crate not found",
        }
    else:
        result = run_rust_probe(probe, crate_dir, output_dir, timeout)
        result["adapted"] = True
        result["failure_kind"] = "none" if result["passed"] else ("infrastructure" if result["infrastructure_error"] else "probe_failed")
        result["missing_reason"] = ""
    write_json(output_dir / "cases" / probe.module / f"{sanitize(probe.case_id)}.json", result)
    return result


def summarize(results: list[dict[str, Any]], output_dir: Path, modules: list[str], crates: dict[str, str | None]) -> dict[str, Any]:
    """汇总结果。"""
    by_module: dict[str, dict[str, Any]] = {}
    for module in modules:
        items = [item for item in results if item["module"] == module]
        passed = sum(1 for item in items if item["passed"])
        adapted = sum(1 for item in items if item["adapted"])
        missing_surface = sum(1 for item in items if item.get("failure_kind") == "missing_translated_surface")
        infra = sum(1 for item in items if item["infrastructure_error"])
        failed = sum(1 for item in items if item["status"] == "failed")
        by_module[module] = {
            "cases": len(items),
            "adapted": adapted,
            "missing_probe": 0,
            "missing_translated_surface": missing_surface,
            "failed": failed,
            "infrastructure_errors": infra,
            "claude_code_passed": passed,
            "claude_code_pass_rate_on_total": passed / len(items) if items else 0.0,
            "claude_code_pass_rate_on_adapted": passed / adapted if adapted else 0.0,
            "crate_dir": crates.get(module),
        }
    total = len(results)
    adapted_total = sum(1 for item in results if item["adapted"])
    passed_total = sum(1 for item in results if item["passed"])
    summary = {
        "suite": "claudecode_only_ohos_real_probe",
        "method": "claude_code",
        "output_dir": str(output_dir),
        "modules": modules,
        "cases_per_method": total,
        "adapted_cases": adapted_total,
        "missing_probe_count": 0,
        "missing_translated_surface_count": sum(1 for item in results if item.get("failure_kind") == "missing_translated_surface"),
        "failed_count": sum(1 for item in results if item["status"] == "failed"),
        "infrastructure_error_count": sum(1 for item in results if item["infrastructure_error"]),
        "claude_code_passed": passed_total,
        "claude_code_pass_rate_on_total": passed_total / total if total else 0.0,
        "claude_code_pass_rate_on_adapted": passed_total / adapted_total if adapted_total else 0.0,
        "project_summaries": by_module,
        "case_results": results,
    }
    write_json(output_dir / "summary.json", summary)
    write_summary_md(output_dir / "summary.md", summary)
    return summary


def write_summary_md(path: Path, summary: dict[str, Any]) -> None:
    """写入 Markdown 汇总。"""
    lines = [
        "# ClaudeCode-only OHOS Real Probe",
        "",
        f"- total cases: {summary['cases_per_method']}",
        f"- adapted cases: {summary['adapted_cases']}",
        f"- missing_probe: {summary['missing_probe_count']}",
        f"- missing_translated_surface: {summary['missing_translated_surface_count']}",
        f"- failed: {summary['failed_count']}",
        f"- infrastructure_errors: {summary['infrastructure_error_count']}",
        f"- claude_code total-denominator: {summary['claude_code_passed']}/{summary['cases_per_method']} = {summary['claude_code_pass_rate_on_total'] * 100:.2f}%",
        f"- claude_code adapted-only: {summary['claude_code_passed']}/{summary['adapted_cases']} = {summary['claude_code_pass_rate_on_adapted'] * 100:.2f}%",
        "",
        "| module | cases | adapted | missing_surface | failed | infra | passed/total | passed/adapted |",
        "| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |",
    ]
    for module in summary["modules"]:
        item = summary["project_summaries"][module]
        adapted = item["adapted"]
        passed = item["claude_code_passed"]
        adapted_rate = passed / adapted if adapted else 0.0
        lines.append(
            f"| {module} | {item['cases']} | {adapted} | {item['missing_translated_surface']} | "
            f"{item['failed']} | {item['infrastructure_errors']} | {passed}/{item['cases']} | "
            f"{passed}/{adapted} ({adapted_rate * 100:.2f}%) |"
        )
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")


def parse_args() -> argparse.Namespace:
    """解析命令行参数。"""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output-dir", type=Path, default=DEFAULT_OUTPUT_DIR)
    parser.add_argument("--modules", default=",".join(DEFAULT_MODULES))
    parser.add_argument("--claude-runs-root", type=Path, default=DEFAULT_CLAUDE_RUNS_ROOT)
    parser.add_argument("--claude-run-stamp", default="")
    parser.add_argument("--ohos-root", type=Path, default=DEFAULT_OHOS_ROOT)
    parser.add_argument("--timeout", type=int, default=120)
    parser.add_argument("--manifest-only", action="store_true")
    return parser.parse_args()


def main() -> int:
    """入口。"""
    args = parse_args()
    modules = parse_modules(args.modules)
    output_dir = args.output_dir.resolve()
    claude_runs_root = args.claude_runs_root.resolve()
    ohos_root = args.ohos_root.resolve()
    output_dir.mkdir(parents=True, exist_ok=True)
    write_json(output_dir / "claudecode_ohos_real_probe_manifest.json", manifest_payload(
        modules,
        claude_runs_root,
        ohos_root,
        args.claude_run_stamp,
    ))
    if args.manifest_only:
        print(f"[claudecode-ohos-real-probe] manifest={output_dir / 'claudecode_ohos_real_probe_manifest.json'}")
        return 0

    crates = {
        module: resolve_claude_output_crate(claude_runs_root, module, args.claude_run_stamp)
        for module in modules
    }
    results: list[dict[str, Any]] = []
    for module in modules:
        crate_dir = crates[module]
        for probe in module_cases(module):
            results.append(run_case(probe, crate_dir, output_dir, args.timeout))
        module_results = [item for item in results if item["module"] == module]
        passed = sum(1 for item in module_results if item["passed"])
        adapted = sum(1 for item in module_results if item["adapted"])
        print(f"[claudecode-ohos-real-probe][{module}] passed={passed}/{len(module_results)} adapted={adapted}")
    summary = summarize(
        results,
        output_dir,
        modules,
        {module: str(path) if path is not None else None for module, path in crates.items()},
    )
    print(f"[claudecode-ohos-real-probe] summary={output_dir / 'summary.json'}")
    print(
        f"[claudecode-ohos-real-probe] claude_code={summary['claude_code_passed']}/"
        f"{summary['cases_per_method']} adapted={summary['adapted_cases']}"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
