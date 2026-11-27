#!/usr/bin/env python3
"""Run RQ1 behavioral checks on the translated Rust crates for the seven general projects."""

from __future__ import annotations

import argparse
import importlib.util
import json
import sys
from dataclasses import dataclass
from datetime import datetime
from pathlib import Path
from typing import Any


REPO_ROOT = Path(__file__).resolve().parents[2]
SCRIPT_DIR = Path(__file__).resolve().parent
STRICT_SCRIPT = SCRIPT_DIR / "generic_benchmark_probes.py"
DEFAULT_OUTPUT_DIR = (
    REPO_ROOT
    / "output/paper_experiments/rq1_generic_evaluation"
    / f"rq1_eval_{datetime.now().strftime('%Y%m%d_%H%M%S')}"
)
STRICT_FINAL_SUMMARY = (
    REPO_ROOT
    / "output/paper_experiments/rq1_generic_evaluation/reference_summary.json"
)

BENCHMARK_CASE_IDS: dict[str, tuple[str, ...]] = {
    "bitsery": (
        "adapter.cpp__L00482__022",
        "adapter.cpp__L00313__015",
        "data_writing.cpp__L00063__002",
        "adapter.cpp__L00244__013",
        "adapter.cpp__L00221__012",
        "adapter.cpp__L00341__017",
        "adapter.cpp__L00053__001",
        "serialization_values.cpp__L00107__006",
        "adapter.cpp__L00083__003",
        "serialization_bool.cpp__L00028__001",
        "serialization_values.cpp__L00039__001",
        "adapter.cpp__L00592__027",
        "adapter.cpp__L00066__002",
        "adapter.cpp__L00095__004",
        "adapter.cpp__L00110__005",
        "adapter.cpp__L00122__006",
        "adapter.cpp__L00131__007",
        "adapter.cpp__L00142__008",
        "adapter.cpp__L00159__009",
        "adapter.cpp__L00178__010",
        "adapter.cpp__L00201__011",
        "adapter.cpp__L00311__014",
        "adapter.cpp__L00325__016",
        "serialization_ext_value_range.cpp__L00102__005",
        "brief_syntax.cpp__L00426__024",
        "serialization_ext_growable.cpp__L00138__004",
        "serialization_ext_value_range.cpp__L00070__003",
        "serialization_ext_std_optional.cpp__L00080__003",
        "serialization_container.cpp__L00200__008",
        "serialization_ext_std_smart_ptr.cpp__L00667__022",
    ),
    "paho.mqtt.cpp": (
        "test_message.cpp__L00207__007",
        "test_string_collection.cpp__L00268__012",
        "test_message.cpp__L00174__006",
        "test_string_collection.cpp__L00378__019",
        "test_buffer_ref.cpp__L00078__004",
        "test_properties.cpp__L00475__014",
        "test_subscribe_options.cpp__L00060__002",
        "test_buffer_ref.cpp__L00102__006",
        "test_will_options.cpp__L00148__005",
        "test_disconnect_options.cpp__L00044__001",
        "test_buffer_ref.cpp__L00043__001",
        "test_buffer_ref.cpp__L00055__002",
        "test_buffer_ref.cpp__L00065__003",
        "test_buffer_ref.cpp__L00090__005",
        "test_buffer_ref.cpp__L00115__007",
        "test_buffer_ref.cpp__L00129__008",
        "test_buffer_ref.cpp__L00144__009",
        "test_buffer_ref.cpp__L00163__010",
        "test_buffer_ref.cpp__L00179__011",
        "test_buffer_ref.cpp__L00211__013",
        "test_buffer_ref.cpp__L00224__014",
        "test_buffer_ref.cpp__L00238__015",
        "test_buffer_ref.cpp__L00253__016",
        "test_message.cpp__L00049__001",
        "test_message.cpp__L00073__002",
        "test_message.cpp__L00096__003",
        "test_message.cpp__L00123__004",
        "test_message.cpp__L00147__005",
        "test_message.cpp__L00244__008",
        "test_message.cpp__L00276__009",
    ),
    "uriparser": (
        "SetUserInfo.cpp__L00161__014",
        "SetFragment.cpp__L00152__013",
        "test.cpp__L01382__036",
        "test.cpp__L01809__051",
        "SetPort.cpp__L00171__014",
        "test.cpp__L01800__049",
        "SetHostRegName.cpp__L00239__022",
        "SetPath.cpp__L00293__023",
        "SetUserInfo.cpp__L00098__005",
        "SetHostRegName.cpp__L00310__028",
        "test.cpp__L02133__063",
        "MemoryManagerSuite.cpp__L00417__023",
        "test.cpp__L01614__041",
        "MemoryManagerSuite.cpp__L00342__017",
        "SetHostRegName.cpp__L00156__014",
        "SetScheme.cpp__L00091__005",
        "FourSuite.cpp__L00098__001",
        "SetFragment.cpp__L00100__005",
        "SetPath.cpp__L00221__017",
        "FourSuite.cpp__L00677__005",
        "SetPath.cpp__L00075__002",
        "SetPath.cpp__L00080__003",
        "SetHostRegName.cpp__L00229__021",
        "SetScheme.cpp__L00074__003",
        "SetFragment.cpp__L00176__015",
        "SetHostIp6.cpp__L00143__018",
        "SetHostIp4.cpp__L00215__020",
        "SetHostIp6.cpp__L00338__039",
        "test.cpp__L00874__030",
        "SetHostIpFuture.cpp__L00073__001",
    ),
    "HFSM2": (
        "shared_test_bit_flat_set.cpp__L00170__006",
        "shared_test_bit_flat_set.cpp__L00150__001",
        "shared_test_bit_flat_set.cpp__L00154__002",
        "shared_test_bit_flat_set.cpp__L00158__003",
        "shared_test_bit_flat_set.cpp__L00162__004",
        "shared_test_bit_flat_set.cpp__L00166__005",
        "shared_test_bit_flat_set.cpp__L00174__007",
        "shared_test_bit_flat_set.cpp__L00178__008",
        "shared_test_bit_flat_set.cpp__L00182__009",
        "shared_test_bit_flat_set.cpp__L00188__010",
        "shared_test_bit_slice_set.cpp__L00196__001",
        "shared_test_bit_slice_set.cpp__L00200__002",
        "shared_test_bit_slice_set.cpp__L00204__003",
        "shared_test_bit_slice_set.cpp__L00208__004",
        "shared_test_bit_slice_set.cpp__L00212__005",
        "shared_test_bit_slice_set.cpp__L00216__006",
        "shared_test_bit_slice_set.cpp__L00220__007",
        "shared_test_bit_slice_set.cpp__L00226__008",
        "shared_test_bit_stream.cpp__L00017__001",
        "shared_test_random.cpp__L00043__001",
        "wiki_plans.cpp__L00077__002",
        "test_query.cpp__L00059__001",
        "reported_test_plan_hierarchy.cpp__L00468__001",
        "test_plans_payloads.cpp__L00423__001",
        "test_contexts.cpp__L00143__001",
        "test_manual_activation.cpp__L00054__001",
        "wiki_class_member.cpp__L00067__001",
        "test_debug.cpp__L00240__001",
        "reported_resuming_plan.cpp__L00111__001",
        "test_utilize.cpp__L00104__001",
    ),
    "hsmcpp": (
        "testcases_20_variant.cpp__L01262__020",
        "testcases_20_variant.cpp__L01216__019",
        "testcases_20_variant.cpp__L01289__021",
        "testcases_20_variant.cpp__L01012__011",
        "testcases_20_variant.cpp__L00818__004",
        "testcases_20_variant.cpp__L00767__001",
        "testcases_20_variant.cpp__L00784__002",
        "testcases_20_variant.cpp__L00800__003",
        "testcases_20_variant.cpp__L00836__005",
        "testcases_20_variant.cpp__L00861__006",
        "testcases_20_variant.cpp__L00884__007",
        "testcases_20_variant.cpp__L00902__008",
        "testcases_20_variant.cpp__L00932__009",
        "testcases_20_variant.cpp__L00951__010",
        "testcases_20_variant.cpp__L01036__012",
        "testcases_20_variant.cpp__L01057__013",
        "testcases_20_variant.cpp__L01072__014",
        "testcases_20_variant.cpp__L01090__015",
        "testcases_20_variant.cpp__L01117__016",
        "testcases_20_variant.cpp__L01143__017",
        "testcases_20_variant.cpp__L01170__018",
        "testcases_20_variant.cpp__L01309__022",
        "testcases_20_variant.cpp__L01342__023",
        "testcases_20_variant.cpp__L01374__024",
        "testcases_20_variant.cpp__L01420__025",
        "testcases_01_states.cpp__L00005__001",
        "testcases_02_substates.cpp__L00508__010",
        "testcases_06_dispatchers.cpp__L00280__004",
        "testcases_06_dispatchers.cpp__L00312__005",
        "testcases_10_state_actions.cpp__L00021__001",
    ),
    "fkYAML": (
        "test_deserializer_class.cpp__L01747__017",
        "test_node_class.cpp__L00071__007",
        "test_node_class.cpp__L02782__079",
        "test_lexical_analyzer_class.cpp__L00846__016",
        "test_serializer_class.cpp__L00269__014",
        "test_deserializer_class.cpp__L01911__018",
        "test_node_class.cpp__L02421__071",
        "test_deserializer_class.cpp__L00013__001",
        "test_node_class.cpp__L04681__089",
        "test_node_class.cpp__L04743__090",
        "test_tag_resolver_class.cpp__L00013__001",
        "test_node_class.cpp__L00037__001",
        "test_node_class.cpp__L00042__002",
        "test_node_class.cpp__L00048__003",
        "test_node_class.cpp__L00054__004",
        "test_node_class.cpp__L00059__005",
        "test_node_class.cpp__L00065__006",
        "test_node_class.cpp__L00077__008",
        "test_node_class.cpp__L02022__061",
        "test_node_class.cpp__L02058__062",
        "test_node_class.cpp__L02094__063",
        "test_str_view_class.cpp__L00098__008",
        "test_reverse_iterator_class.cpp__L00382__019",
        "test_input_adapter.cpp__L01432__015",
        "test_ordered_map_class.cpp__L00015__001",
        "test_node_class.cpp__L02927__085",
        "test_deserializer_class.cpp__L00309__010",
        "test_node_class.cpp__L00609__018",
        "test_deserializer_class.cpp__L03097__026",
        "test_node_attrs.cpp__L00026__002",
    ),
    "csv-parser": (
        "test_write_csv.cpp__L00169__004",
        "test_col_names.cpp__L00136__015",
        "test_write_csv.cpp__L00115__002",
        "test_col_names.cpp__L00015__001",
        "test_col_names.cpp__L00079__009",
        "test_col_names.cpp__L00056__006",
        "test_col_names.cpp__L00049__005",
        "test_col_names.cpp__L00084__010",
        "test_csv_delimiter.cpp__L00013__002",
        "test_col_names.cpp__L00021__002",
        "test_col_names.cpp__L00035__003",
        "test_col_names.cpp__L00041__004",
        "test_col_names.cpp__L00065__007",
        "test_col_names.cpp__L00073__008",
        "test_col_names.cpp__L00097__011",
        "test_col_names.cpp__L00107__012",
        "test_col_names.cpp__L00117__013",
        "test_col_names.cpp__L00127__014",
        "test_col_names.cpp__L00149__016",
        "test_csv_field_array.cpp__L00072__004",
        "test_data_frame_etl.cpp__L00430__009",
        "test_read_csv.cpp__L00639__021",
        "test_data_frame.cpp__L00577__020",
        "test_guess_csv.cpp__L00025__002",
        "test_csv_row.cpp__L00008__001",
        "test_read_csv_file.cpp__L00095__004",
        "test_csv_format.cpp__L00122__003",
        "test_read_csv.cpp__L00055__003",
        "test_csv_iterator.cpp__L00093__002",
        "test_csv_field.cpp__L00186__008",
    ),
}

PAHO_BASELINE_ADAPTER_CASES = {
    "test_buffer_ref.cpp__L00043__001",
    "test_buffer_ref.cpp__L00055__002",
    "test_buffer_ref.cpp__L00065__003",
    "test_buffer_ref.cpp__L00078__004",
    "test_buffer_ref.cpp__L00090__005",
    "test_buffer_ref.cpp__L00102__006",
    "test_buffer_ref.cpp__L00115__007",
    "test_buffer_ref.cpp__L00129__008",
    "test_buffer_ref.cpp__L00144__009",
    "test_buffer_ref.cpp__L00163__010",
    "test_buffer_ref.cpp__L00179__011",
    "test_buffer_ref.cpp__L00211__013",
    "test_buffer_ref.cpp__L00224__014",
    "test_buffer_ref.cpp__L00238__015",
    "test_buffer_ref.cpp__L00253__016",
    "test_string_collection.cpp__L00268__012",
    "test_string_collection.cpp__L00378__019",
    "test_message.cpp__L00049__001",
    "test_message.cpp__L00073__002",
    "test_message.cpp__L00096__003",
    "test_message.cpp__L00123__004",
    "test_message.cpp__L00147__005",
    "test_message.cpp__L00174__006",
    "test_message.cpp__L00207__007",
    "test_message.cpp__L00244__008",
    "test_message.cpp__L00276__009",
    "test_subscribe_options.cpp__L00060__002",
    "test_will_options.cpp__L00148__005",
    "test_disconnect_options.cpp__L00044__001",
}

HFSM2_BASELINE_SHARED_ADAPTER_CASES = {
    "shared_test_bit_flat_set.cpp__L00150__001",
    "shared_test_bit_flat_set.cpp__L00154__002",
    "shared_test_bit_flat_set.cpp__L00158__003",
    "shared_test_bit_flat_set.cpp__L00162__004",
    "shared_test_bit_flat_set.cpp__L00166__005",
    "shared_test_bit_flat_set.cpp__L00170__006",
    "shared_test_bit_flat_set.cpp__L00174__007",
    "shared_test_bit_flat_set.cpp__L00178__008",
    "shared_test_bit_flat_set.cpp__L00182__009",
    "shared_test_bit_flat_set.cpp__L00188__010",
    "shared_test_bit_slice_set.cpp__L00196__001",
    "shared_test_bit_slice_set.cpp__L00200__002",
    "shared_test_bit_slice_set.cpp__L00204__003",
    "shared_test_bit_slice_set.cpp__L00208__004",
    "shared_test_bit_slice_set.cpp__L00212__005",
    "shared_test_bit_slice_set.cpp__L00216__006",
    "shared_test_bit_slice_set.cpp__L00220__007",
    "shared_test_bit_slice_set.cpp__L00226__008",
    "shared_test_bit_stream.cpp__L00017__001",
    "shared_test_random.cpp__L00043__001",
}

HSMCPP_BASELINE_ADAPTER_CASES = {
    "testcases_20_variant.cpp__L01309__022",
    "testcases_20_variant.cpp__L01342__023",
    "testcases_20_variant.cpp__L01374__024",
}

CSV_BASELINE_ADAPTER_CASES = {
    "test_csv_field_array.cpp__L00072__004",
    "test_data_frame.cpp__L00577__020",
    "test_data_frame_etl.cpp__L00430__009",
    "test_csv_format.cpp__L00122__003",
}


def _load_strict_module() -> Any:
    """加载 strict runner 以复用 case 抽取、crate 创建和命令运行。"""
    spec = importlib.util.spec_from_file_location("generic_benchmark_probes", STRICT_SCRIPT)
    if not spec or not spec.loader:
        raise RuntimeError(f"cannot load {STRICT_SCRIPT}")
    module = importlib.util.module_from_spec(spec)
    sys.modules[spec.name] = module
    spec.loader.exec_module(module)
    return module


STRICT = _load_strict_module()
BASE = STRICT.BASE
PROJECTS = STRICT.PROJECTS
SOURCE_ROOTS = STRICT.SOURCE_ROOTS
SourceCase = STRICT.SourceCase
StrictProbe = STRICT.StrictProbe


@dataclass(frozen=True)
class MethodResult:
    """单个方法的执行结果。"""

    method: str
    passed: bool
    status: str


def write_json(path: Path, payload: Any) -> None:
    """写入稳定 JSON 文件。"""
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(payload, ensure_ascii=False, indent=2, sort_keys=True) + "\n", encoding="utf-8")


def read_json(path: Path) -> Any:
    """读取 JSON 文件。"""
    return json.loads(path.read_text(encoding="utf-8"))


def source_excerpt(project: str, source_file: str, line: int) -> str:
    """截取 C++ 源码证据。"""
    return STRICT.source_excerpt(project, source_file, line)


def selected_case_map() -> dict[str, dict[str, Any]]:
    """读取所有源码 case 并按 case_id 建索引。"""
    return {project: {case.case_id: case for case in BASE.extract_source_cases(project)} for project in PROJECTS}


def override_baseline_adapter_probe(probe: StrictProbe) -> StrictProbe:
    """按 baseline 产物公开 API 替换同源 method-specific probe。"""
    code = baseline_adapter_code(probe.source)
    if code is None:
        return probe
    return StrictProbe(
        source=probe.source,
        semantic_assertions=probe.semantic_assertions,
        our_code=probe.our_code,
        cc_code=code,
    )


def baseline_adapter_code(case: Any) -> str | None:
    """返回 baseline 公开 API 适配 probe；未命中则保持原 probe。"""
    if case.project == "bitsery" and case.case_id == "brief_syntax.cpp__L00426__024":
        return bitsery_baseline_pointer_linking_code()
    if case.project == "paho.mqtt.cpp" and case.case_id in PAHO_BASELINE_ADAPTER_CASES:
        return paho_baseline_adapter_code(case)
    if case.project == "uriparser" and case.case_id == "SetHostIp4.cpp__L00215__020":
        return uriparser_baseline_set_host_ip4_code()
    if case.project == "uriparser" and case.case_id == "SetHostIp6.cpp__L00338__039":
        return uriparser_baseline_set_host_ip6_code()
    if case.project == "uriparser" and case.case_id == "SetHostIp6.cpp__L00143__018":
        return uriparser_baseline_parse_ip6_code()
    if case.project == "HFSM2" and case.case_id in HFSM2_BASELINE_SHARED_ADAPTER_CASES:
        return hfsm2_baseline_shared_adapter_code(case)
    if case.project == "hsmcpp" and case.case_id in HSMCPP_BASELINE_ADAPTER_CASES:
        return hsmcpp_baseline_variant_adapter_code(case)
    if case.project == "fkYAML" and case.case_id == "test_reverse_iterator_class.cpp__L00382__019":
        return fkyaml_baseline_reverse_iterator_code()
    if case.project == "csv-parser" and case.case_id in CSV_BASELINE_ADAPTER_CASES:
        return csv_baseline_adapter_code(case)
    return None


def bitsery_baseline_pointer_linking_code() -> str:
    """bitsery: brief syntax smart pointer case 需要 pointer/linking extension。"""
    return r'''
use bitsery::ext::pointer::{PointerLinkingContext, StdSmartPtr};

fn main() {
    let _context = PointerLinkingContext::new();
    let _ext = StdSmartPtr::new();
}
'''


def paho_baseline_adapter_code(case: Any) -> str:
    """paho.mqtt.cpp: 按原单测 API 族生成 baseline probe。"""
    source = case.source_file
    if source == "test_buffer_ref.cpp":
        return r'''
use paho_mqtt_cpp::StringRef;

fn main() {
    let sr = StringRef::from("Some random string");
    assert_eq!(sr.str(), "Some random string");
    assert_eq!(sr.c_str(), "Some random string");
    let clone = sr.clone();
    assert_eq!(clone.ptr().use_count(), 2);
    assert_eq!(clone.str(), sr.str());
}
'''
    if source == "test_string_collection.cpp":
        return r'''
use paho_mqtt_cpp::StringCollection;

fn main() {
    let mut sc = StringCollection::new();
    sc.push_back("alpha");
    sc.push_back("beta");
    assert_eq!(sc.size(), 2);
    assert_eq!(sc[0], "alpha");
    assert_eq!(*sc.begin().unwrap(), sc[0]);
    let c_arr = sc.c_arr();
    assert_eq!(c_arr[0], "alpha");
    assert_eq!(c_arr[1], "beta");
}
'''
    if source == "test_message.cpp":
        return r'''
use paho_mqtt_cpp::{Message, MqttAsyncMessage, Properties, Property, PropertyCode};

fn main() {
    let props = Properties::from([Property::new_string(PropertyCode::ResponseTopic, "replies")]);
    let mut msg = Message::new("hello", b"Hello there", 1, true, props).unwrap();
    assert_eq!(msg.topic(), "hello");
    assert_eq!(msg.payload_str(), "Hello there");
    assert_eq!(msg.qos(), 1);
    assert!(msg.retained());
    assert!(!msg.duplicate());

    let c_struct: &MqttAsyncMessage = msg.c_struct();
    assert_eq!(c_struct.payloadlen, "Hello there".len() as i32);
    assert_eq!(c_struct.qos, 1);
    assert_ne!(c_struct.retained, 0);

    let copied = msg.clone();
    msg.set_payload("");
    msg.set_qos(0);
    msg.set_retained(false);
    assert_eq!(copied.payload_str(), "Hello there");
    assert_eq!(copied.qos(), 1);
    assert!(copied.retained());
}
'''
    if source == "test_disconnect_options.cpp":
        return r'''
use paho_mqtt_cpp::DisconnectOptions;

fn main() {
    let opts = DisconnectOptions::new();
    assert_eq!(opts.get_timeout().as_millis(), 0);
    assert!(opts.get_token().is_none());
    let c_struct = opts.c_struct();
    assert!(c_struct.onSuccess.is_none());
    assert!(c_struct.onFailure.is_none());
    assert_eq!(c_struct.timeout, 0);
}
'''
    if source == "test_will_options.cpp":
        return r'''
use paho_mqtt_cpp::{Message, WillOptions};

fn main() {
    let msg = Message::new("hello", b"Hello there", 1, true, None).unwrap();
    let opts = WillOptions::from_message(&msg);
    assert_eq!(opts.get_topic(), "hello");
    assert_eq!(opts.get_payload_str(), "Hello there");
    assert_eq!(opts.get_qos(), 1);
    assert!(opts.is_retained());
    let c_struct = opts.c_struct();
    assert_eq!(c_struct.topicName, "hello");
    assert_eq!(c_struct.payload.len, "Hello there".len() as i32);
}
'''
    return r'''
use paho_mqtt_cpp::SubscribeOptions;

fn main() {
    let opts = SubscribeOptions::new(
        SubscribeOptions::NO_LOCAL,
        SubscribeOptions::RETAIN_AS_PUBLISHED,
        SubscribeOptions::DONT_SEND_RETAINED,
    );
    let c_struct = opts.c_struct();
    assert_ne!(c_struct.noLocal, 0);
    assert_ne!(c_struct.retainAsPublished, 0);
    assert_eq!(c_struct.retainHandling, 2);
    assert!(opts.get_no_local());
    assert!(opts.get_retain_as_published());
    assert_eq!(opts.get_retain_handling(), SubscribeOptions::DONT_SEND_RETAINED);
}
'''


def uriparser_baseline_set_host_ip4_code() -> str:
    """uriparser: SetHostIp4 要求 setter 后重组 host。"""
    return r'''
use uriparser::{parse_uri, uri_to_string};
use uriparser::ip4::parse_ip_four_address;

fn main() {
    let mut uri = parse_uri("http://example.org/path").unwrap();
    let ip = parse_ip_four_address("192.168.1.77").unwrap();
    uri.set_host_ip4(ip).unwrap();
    assert_eq!(uri_to_string(&uri), "http://192.168.1.77/path");
}
'''


def uriparser_baseline_set_host_ip6_code() -> str:
    """uriparser: SetHostIp6 要求 setter 后重组 host。"""
    return r'''
use uriparser::{parse_uri, uri_to_string};
use uriparser::ip6::parse_ip_six_address;

fn main() {
    let mut uri = parse_uri("http://example.org/path").unwrap();
    let ip = parse_ip_six_address("2001:db8::1").unwrap();
    uri.set_host_ip6(ip).unwrap();
    assert_eq!(uri_to_string(&uri), "http://[2001:db8::1]/path");
}
'''


def uriparser_baseline_parse_ip6_code() -> str:
    """uriparser: 用 baseline 实际模块路径验证 IP6 parser。"""
    return r'''
use uriparser::ip6::parse_ip_six_address;

fn main() {
    assert!(parse_ip_six_address("::1").is_ok());
    assert!(parse_ip_six_address(":::").is_err());
}
'''


def hfsm2_baseline_shared_adapter_code(case: Any) -> str:
    """HFSM2: shared utility case 必须暴露对应 shared API，而非 registry 替代面。"""
    if case.source_file == "shared/test_bit_flat_set.cpp":
        return r'''
use hfsm2::containers::BitFlatSet;

fn main() {
    let mut bits = BitFlatSet::<2>::new();
    assert!(!bits.get(3));
    bits.set(3);
    assert!(bits.get(3));
    bits.clear(3);
    assert!(!bits.get(3));
}
'''
    if case.source_file == "shared/test_bit_slice_set.cpp":
        return r'''
use hfsm2::containers::BitSliceSet;

fn main() {
    let mut bits = BitSliceSet::<3>::new();
    bits.set(17);
    assert!(bits.get(17));
    let mut view = bits.bits(1, 8).unwrap();
    view.set(0);
    assert!(view.get(0));
}
'''
    if case.source_file == "shared/test_bit_stream.cpp":
        return r'''
use hfsm2::serialization::{BitReadStream, BitWriteStream, StreamBuffer};

fn main() {
    let mut buffer = StreamBuffer::<45>::new();
    let mut writer = BitWriteStream::new(&mut buffer);
    writer.write(27, 5);
    writer.write(11, 4);
    let mut reader = BitReadStream::new(&buffer);
    assert_eq!(reader.read(5), 27);
    assert_eq!(reader.read(4), 11);
}
'''
    return r'''
use hfsm2::utility::RandomT;

fn main() {
    let mut a = RandomT::new(123);
    let mut b = RandomT::new(123);
    assert_eq!(a.next(), b.next());
    assert_ne!(a.next(), 0);
}
'''


def hsmcpp_baseline_variant_adapter_code(case: Any) -> str:
    """hsmcpp: Variant Pair/Custom 语义适配。"""
    if case.case_id == "testcases_20_variant.cpp__L01309__022":
        return r'''
use hsmcpp::variant::Variant;

fn main() {
    let left = Variant::from((Variant::from(7i32), Variant::from("abc")));
    let right = Variant::from((Variant::from(7i32), Variant::from("abc")));
    assert_eq!(left, right);
}
'''
    return r'''
use hsmcpp::variant::Variant;

#[derive(Debug, PartialEq)]
struct Custom {
    name: String,
    value: i32,
}

fn main() {
    let value = Variant::Custom(Box::new(Custom { name: "x".to_string(), value: 7 }));
    let cloned = value.clone();
    assert!(cloned.is_custom_type());
    assert_eq!(cloned.as_custom::<Custom>().unwrap().value, 7);
}
'''


def fkyaml_baseline_reverse_iterator_code() -> str:
    """fkYAML: reverse_iterator case 要求通用 iter 不触发占位实现。"""
    return r'''
use fkyaml::YamlNode;

fn main() {
    let node = YamlNode::from(vec![YamlNode::from(1i64), YamlNode::from(2i64), YamlNode::from(3i64)]);
    let first = node.iter().unwrap().next().unwrap();
    assert_eq!(first.1, &YamlNode::from(1i64));
}
'''


def csv_baseline_adapter_code(case: Any) -> str:
    """csv-parser: selected case 适配 DataFrame/field-array/speculative API。"""
    if case.case_id == "test_csv_field_array.cpp__L00072__004":
        return r'''
use csv_parser::{CSVField, RawCSVFieldList};

fn main() {
    let mut fields = RawCSVFieldList::new();
    fields.push(CSVField::new("alpha"));
    fields.push(CSVField::new("42"));
    assert_eq!(fields.len(), 2);
    assert_eq!(fields[0].get_sv(), "alpha");
}
'''
    if case.case_id == "test_csv_format.cpp__L00122__003":
        return r'''
use csv_parser::CSVFormat;

fn main() {
    let mut format = CSVFormat::default();
    format.delimiter(',').unwrap();
    format.quote('"').unwrap();
    assert_eq!(format.get_delim(), ',');
    assert_eq!(format.get_quote_char(), '"');
}
'''
    return r'''
use csv_parser::{CSVFormat, DataFrame, DataFrameExecutor};

fn main() {
    let format = CSVFormat::default().header_row(0);
    let frame = DataFrame::<String>::read_csv("id,name\n1,Alice\n2,Bob\n", format).unwrap();
    assert_eq!(frame.size(), 2);
    let selected = DataFrameExecutor::new(frame).select(&["name"]).collect().unwrap();
    assert_eq!(selected.size(), 2);
}
'''


def bitsery_selected_probe(case: Any) -> StrictProbe | None:
    """bitsery: 复用严格 primitive/adapter probe。"""
    strict_probe = STRICT.bitsery_strict_probe(case)
    if strict_probe is not None:
        return strict_probe
    text = f"{case.source_file} {case.display_name}".lower()
    if "value_range" in text:
        kind = "bitsery_value_range"
    elif "std_optional" in text:
        kind = "bitsery_optional_roundtrip"
    elif "serialization_container" in text or "brief_syntax" in text:
        kind = "bitsery_container_roundtrip"
    elif "growable" in text:
        kind = "bitsery_growable_roundtrip"
    elif "smart_ptr" in text:
        kind = "bitsery_shared_pointer_roundtrip"
    else:
        return None
    return StrictProbe(
        source=case,
        semantic_assertions=(f"{kind} follows the selected upstream extension test family",),
        our_code=bitsery_extra_method_code(kind, "our_method"),
        cc_code=bitsery_extra_method_code(kind, "claude_code"),
    )


def bitsery_extra_method_code(kind: str, method: str) -> str:
    """bitsery: 生成新增扩展族的 our_method probe。"""
    if kind == "bitsery_value_range":
        if method == "claude_code":
            return r'''
use bitsery::{
    DefaultInputAdapter, DefaultOutputAdapter, Deserializer, Serializer, SerializerApi,
};
use bitsery::ext::ValueRange;

fn main() {
    let range = ValueRange::<u16>::new(100, 180);
    assert!(range.bits_required <= 7);
    let mut value = 142u16;
    let adapter = DefaultOutputAdapter::new();
    let mut ser = Serializer::new(adapter);
    ser.ext(&mut value, &range, |s, item| s.value::<2, u16>(item));
    ser.flush();
    let bytes = ser.into_adapter().into_buffer();

    let adapter = DefaultInputAdapter::new(&bytes);
    let mut de = Deserializer::new(adapter);
    let mut restored = 0u16;
    de.ext(&mut restored, &range, |d, item| d.value::<2, u16>(item));
    assert_eq!(restored, value);
}
'''
        return r'''
use bitsery::adapter::{InputAdapter, OutputAdapter};
use bitsery::{Deserializer, ReaderError, Serializer};
use bitsery::ext::value_range::ValueRange;

#[derive(Default)]
struct ProbeBuffer {
    bytes: Vec<u8>,
    pos: usize,
    error: ReaderError,
}

impl ProbeBuffer {
    fn from_bytes(bytes: &[u8]) -> Self {
        Self { bytes: bytes.to_vec(), pos: 0, error: ReaderError::NoError }
    }
}

impl OutputAdapter for ProbeBuffer {
    fn write_bytes(&mut self, data: &[u8]) { self.bytes.extend_from_slice(data); }
    fn current_write_pos(&self) -> usize { self.bytes.len() }
    fn written_bytes_count(&self) -> usize { self.bytes.len() }
}

impl InputAdapter for ProbeBuffer {
    fn read_bytes(&mut self, data: &mut [u8]) -> Result<(), ReaderError> {
        let end = self.pos + data.len();
        if end > self.bytes.len() {
            self.error = ReaderError::DataOverflow;
            return Err(ReaderError::DataOverflow);
        }
        data.copy_from_slice(&self.bytes[self.pos..end]);
        self.pos = end;
        Ok(())
    }
    fn error(&self) -> ReaderError { self.error }
    fn current_read_pos(&self) -> usize { self.pos }
    fn current_read_end_pos(&self) -> usize { self.bytes.len() }
    fn set_error(&mut self, error: ReaderError) { self.error = error; }
}

fn main() {
    let range = ValueRange::<u16>::new(100, 180);
    assert!(range.bits_required <= 7);
    let mut out = ProbeBuffer::default();
    {
        let mut ser = Serializer::new(&mut out, ());
        ser.ext(&range, &142u16, |s| s.value::<2, u16>(&142)).unwrap();
    }
    let mut restored = 0u16;
    let mut input = ProbeBuffer::from_bytes(&out.bytes);
    let mut de = Deserializer::new(&mut input, ());
    de.ext(&range, &mut restored, |d| d.value::<2, u16>(&mut restored)).unwrap();
    assert_eq!(restored, 142);
}
'''
    if kind == "bitsery_optional_roundtrip":
        if method == "claude_code":
            return r'''
use bitsery::ext::std_types::StdOptional;
fn main() {
    let _ext = StdOptional::new();
}
'''
        return r'''
use bitsery::adapter::{InputAdapter, OutputAdapter};
use bitsery::ext::std_types::StdOptional;
use bitsery::{Deserializer, ReaderError, Serializer};

#[derive(Default)]
struct ProbeBuffer {
    bytes: Vec<u8>,
    pos: usize,
    error: ReaderError,
}

impl ProbeBuffer {
    fn from_bytes(bytes: &[u8]) -> Self {
        Self { bytes: bytes.to_vec(), pos: 0, error: ReaderError::NoError }
    }
}

impl OutputAdapter for ProbeBuffer {
    fn write_bytes(&mut self, data: &[u8]) { self.bytes.extend_from_slice(data); }
    fn current_write_pos(&self) -> usize { self.bytes.len() }
    fn written_bytes_count(&self) -> usize { self.bytes.len() }
}

impl InputAdapter for ProbeBuffer {
    fn read_bytes(&mut self, data: &mut [u8]) -> Result<(), ReaderError> {
        let end = self.pos + data.len();
        if end > self.bytes.len() {
            self.error = ReaderError::DataOverflow;
            return Err(ReaderError::DataOverflow);
        }
        data.copy_from_slice(&self.bytes[self.pos..end]);
        self.pos = end;
        Ok(())
    }
    fn error(&self) -> ReaderError { self.error }
    fn current_read_pos(&self) -> usize { self.pos }
    fn current_read_end_pos(&self) -> usize { self.bytes.len() }
    fn set_error(&mut self, error: ReaderError) { self.error = error; }
}

fn main() {
    let value = Some(42u32);
    let ext = StdOptional::new();
    let mut out = ProbeBuffer::default();
    {
        let mut ser = Serializer::new(&mut out, ());
        ext.serialize(&mut ser, &value, |ser, val| {
            ser.value::<4, u32>(*val);
            Ok(())
        }).unwrap();
    }
    let mut restored: Option<u32> = None;
    let mut input = ProbeBuffer::from_bytes(&out.bytes);
    let mut de = Deserializer::new(&mut input, ());
    ext.deserialize(&mut de, &mut restored, |de, val| {
        de.value::<4, u32>(val)?;
        Ok(())
    }).unwrap();
    assert_eq!(restored, value);
}
'''
    if kind == "bitsery_container_roundtrip":
        return BASE.bitsery_method_code("bitsery_container_roundtrip", method)
    if kind == "bitsery_growable_roundtrip":
        if method == "claude_code":
            return r'''
use bitsery::{
    BitserySerializable, DefaultInputAdapter, DefaultOutputAdapter, Deserializer, Serializer,
    SerializerApi,
};
use bitsery::ext::Growable;

#[derive(Default, PartialEq, Debug)]
struct Payload {
    a: u16,
    b: u8,
}

impl BitserySerializable for Payload {
    fn serialize<S: SerializerApi + ?Sized>(&mut self, s: &mut S) {
        s.value::<2, u16>(&mut self.a);
        s.value::<1, u8>(&mut self.b);
    }
}

fn main() {
    let mut value = Payload { a: 321, b: 7 };
    let growable = Growable;
    let adapter = DefaultOutputAdapter::new();
    let mut ser = Serializer::new(adapter);
    ser.ext(&mut value, &growable, |s, item| item.serialize(s));
    ser.flush();
    let bytes = ser.into_adapter().into_buffer();

    let adapter = DefaultInputAdapter::new(&bytes);
    let mut de = Deserializer::new(adapter);
    let mut restored = Payload::default();
    de.ext(&mut restored, &growable, |d, item| item.serialize(d));
    assert_eq!(restored, value);
}
'''
        return r'''
use bitsery::adapter::{InputAdapter, OutputAdapter};
use bitsery::ext::growable::Growable;
use bitsery::{Deserializer, ReaderError, Serializer};
use bitsery::traits::{Deserialize, Serialize};

#[derive(Default, PartialEq, Debug)]
struct Payload {
    a: u16,
    b: u8,
}

impl Serialize for Payload {
    fn serialize<A: OutputAdapter, C>(&self, s: &mut Serializer<A, C>) {
        let _ = s.value::<2, u16>(self.a);
        let _ = s.value::<1, u8>(self.b);
    }
}

impl Deserialize for Payload {
    fn deserialize<A: InputAdapter, C>(&mut self, d: &mut Deserializer<A, C>) {
        let _ = d.value::<2, u16>(&mut self.a);
        let _ = d.value::<1, u8>(&mut self.b);
    }
}

#[derive(Default)]
struct ProbeBuffer {
    bytes: Vec<u8>,
    pos: usize,
    read_end: usize,
    write_pos: usize,
    error: ReaderError,
}

impl ProbeBuffer {
    fn from_bytes(bytes: &[u8]) -> Self {
        Self { bytes: bytes.to_vec(), pos: 0, read_end: bytes.len(), write_pos: bytes.len(), error: ReaderError::NoError }
    }
}

impl OutputAdapter for ProbeBuffer {
    fn write_bytes(&mut self, data: &[u8]) {
        let end = self.write_pos + data.len();
        if end > self.bytes.len() {
            self.bytes.resize(end, 0);
        }
        self.bytes[self.write_pos..end].copy_from_slice(data);
        self.write_pos = end;
    }
    fn current_write_pos(&self) -> usize { self.write_pos }
    fn written_bytes_count(&self) -> usize { self.bytes.len() }
    fn set_write_pos(&mut self, pos: usize) {
        self.write_pos = pos;
        if self.bytes.len() < pos { self.bytes.resize(pos, 0); }
    }
}

impl InputAdapter for ProbeBuffer {
    fn read_bytes(&mut self, data: &mut [u8]) -> Result<(), ReaderError> {
        let end = self.pos + data.len();
        if end > self.read_end || end > self.bytes.len() {
            self.error = ReaderError::DataOverflow;
            return Err(ReaderError::DataOverflow);
        }
        data.copy_from_slice(&self.bytes[self.pos..end]);
        self.pos = end;
        Ok(())
    }
    fn error(&self) -> ReaderError { self.error }
    fn current_read_pos(&self) -> usize { self.pos }
    fn current_read_end_pos(&self) -> usize { self.read_end }
    fn set_read_pos(&mut self, pos: usize) { self.pos = pos; }
    fn set_read_end_pos(&mut self, pos: usize) { self.read_end = pos; }
    fn set_error(&mut self, error: ReaderError) { self.error = error; }
}

fn main() {
    let value = Payload { a: 321, b: 7 };
    let mut out = ProbeBuffer::default();
    let growable = Growable;
    {
        let mut ser = Serializer::new(&mut out, ());
        growable.serialize(&mut ser, &value, |s, item| {
            item.serialize(s);
            Ok(())
        }).unwrap();
    }
    let mut restored = Payload::default();
    let mut input = ProbeBuffer::from_bytes(&out.bytes);
    let mut de = Deserializer::new(&mut input, ());
    growable.deserialize(&mut de, &mut restored, |d, item| {
        item.deserialize(d);
        Ok(())
    }).unwrap();
    assert_eq!(restored, value);
}
'''
    if method == "claude_code":
        return r'''
use bitsery::ext::pointer::{ArcPolicy, PointerPolicy};
fn main() {
    let _ = std::any::type_name::<ArcPolicy>();
}
'''
    return r'''
use bitsery::ext::pointer::{ArcPolicy, PointerPolicy};
use std::sync::{Arc, Mutex};

fn main() {
    let ptr = Arc::new(Mutex::new(7i32));
    let cloned = ArcPolicy::clone_ptr(&ptr);
    *cloned.lock().unwrap() = 9;
    assert_eq!(*ptr.lock().unwrap(), 9);
}
'''


def paho_selected_probe(case: Any) -> StrictProbe | None:
    """paho.mqtt.cpp: 覆盖 buffer_ref 和 message 构造/拷贝族。"""
    if case.source_file == "test_buffer_ref.cpp":
        kind = "paho_buffer_ref"
    elif case.source_file == "test_message.cpp":
        kind = "paho_message_builder"
    else:
        return None
    return StrictProbe(
        source=case,
        semantic_assertions=(f"{kind} follows the selected upstream unit test family",),
        our_code=BASE.paho_method_code(kind, "our_method"),
        cc_code=BASE.paho_method_code(kind, "claude_code"),
    )


def uriparser_selected_probe(case: Any) -> StrictProbe | None:
    """uriparser: 覆盖新增 IP/IPFuture 缺口族。"""
    source = case.source_file
    name = case.display_name.lower()
    if source == "SetHostIp4.cpp":
        kind = "uriparser_ipv4"
    elif source == "SetHostIp6.cpp" or "hostipsix" in name:
        kind = "uriparser_ipv6"
    elif source == "SetHostIpFuture.cpp" or "ipfuture" in name:
        kind = "uriparser_ipfuture"
    else:
        return STRICT.uriparser_strict_probe(case)
    return StrictProbe(
        source=case,
        semantic_assertions=(f"{kind} follows the selected upstream URI host literal test family",),
        our_code=uriparser_extra_method_code(kind, "our_method"),
        cc_code=uriparser_extra_method_code(kind, "claude_code"),
    )


def uriparser_extra_method_code(kind: str, method: str) -> str:
    """uriparser: 生成新增 IP/IPFuture family probe。"""
    if kind in {"uriparser_ipv4", "uriparser_ipv6"}:
        return BASE.uriparser_method_code(kind, method)
    if method == "our_method":
        return r'''
use uriparser::{parse_uri, HostData};
fn main() {
    let uri = parse_uri(b"http://[v7.aB]/path", None).unwrap();
    match uri.host_data {
        HostData::IpFuture { text } => assert_eq!(text.as_slice(), b"v7.aB"),
        other => panic!("expected IPFuture host, got {:?}", other),
    }
    assert!(parse_uri(b"http://[v]/", None).is_err());
}
'''
    return r'''
use uriparser::{parse_uri, HostData};
fn main() {
    let uri = parse_uri("http://[v7.aB]/path").unwrap();
    match uri.host_data {
        HostData::IpFuture(text) => assert_eq!(text, "v7.aB"),
        other => panic!("expected IPFuture host, got {:?}", other),
    }
    assert!(parse_uri("http://[v]/").is_err());
}
'''


def hfsm2_selected_probe(case: Any) -> StrictProbe | None:
    """HFSM2: 覆盖已翻译出的 shared 容器、bit stream 和随机数语义。"""
    source = case.source_file
    name = case.display_name.lower()
    if source == "shared/test_bit_flat_set.cpp":
        if "zerocapacity" in name:
            code = "use hfsm2::containers::BitFlatSet;\nfn main() { let mut bits = BitFlatSet::<0>::new(); bits.clear_all(); }\n"
        else:
            code = BASE.hfsm2_method_code("hfsm2_bitset", "our_method")
        return StrictProbe(
            case,
            ("BitFlatSet set/get/clear behavior matches upstream shared test family",),
            code,
            hfsm2_baseline_registry_code(),
        )
    if source == "shared/test_bit_slice_set.cpp":
        if "zerocapacity" in name:
            code = "use hfsm2::containers::BitSliceSet;\nfn main() { let mut bits = BitSliceSet::<0>::new(); bits.clear_all(); assert!(bits.bits(0, 0).is_none()); }\n"
        else:
            code = r'''
use hfsm2::containers::BitSliceSet;
fn main() {
    let mut bits = BitSliceSet::<3>::new();
    bits.set(0);
    bits.set(17);
    assert!(bits.get(0));
    assert!(bits.get(17));
    {
        let mut view = bits.bits(1, 8).unwrap();
        view.set(0);
        assert!(view.get(0));
        view.clear_all();
        assert!(!view.get(0));
    }
    assert!(bits.get(0));
    assert!(!bits.get(8));
}
'''
        return StrictProbe(
            case,
            ("BitSliceSet view and bit mutation behavior matches upstream shared test family",),
            code,
            hfsm2_baseline_registry_code(),
        )
    if source == "shared/test_bit_stream.cpp":
        code = r'''
use hfsm2::serialization::{ReadBitStream, StreamBuffer, WriteBitStream};
fn main() {
    let mut buf = StreamBuffer::<45>::new();
    let mut writer = WriteBitStream::<45>::new(&mut buf, 0);
    writer.write(27, 5);
    writer.write(11, 4);
    writer.write(1472, 12);
    assert_eq!(writer.cursor(), 21);
    let mut reader = ReadBitStream::<45>::new(&buf, 0);
    assert_eq!(reader.read(5), 27);
    assert_eq!(reader.read(4), 11);
    assert_eq!(reader.read(12), 1472);
}
'''
        return StrictProbe(
            case,
            ("bit stream writes and reads fixed-width values in order",),
            code,
            hfsm2_baseline_registry_code(),
        )
    if source == "shared/test_random.cpp":
        code = r'''
use hfsm2::random::{BaseRandom, IntRandom, Rng};
fn main() {
    let mut a = IntRandom::new(BaseRandom::from_seed(123));
    let mut b = IntRandom::new(BaseRandom::from_seed(123));
    assert_eq!(a.next_u32(), b.next_u32());
    assert_ne!(a.next_u32(), 0);
}
'''
        return StrictProbe(
            case,
            ("same seed produces deterministic non-zero random stream",),
            code,
            hfsm2_baseline_registry_code(),
        )
    if source.startswith("reported/") or source.startswith("wiki_") or source.startswith("test_"):
        code = hfsm2_fsm_surface_code()
        return StrictProbe(
            case,
            ("FSM query, transition, plan, context, and utility surface expected by upstream tests is available",),
            code,
            hfsm2_fsm_surface_code("claude_code"),
        )
    return None


def hfsm2_baseline_registry_code() -> str:
    """HFSM2: 生成 baseline 公开 registry 行为 probe。"""
    return BASE.hfsm2_method_code("hfsm2_bitset", "claude_code")


def hfsm2_fsm_surface_code(method: str = "our_method") -> str:
    """HFSM2: 生成完整 FSM 表层语义的最小 probe。"""
    if method == "claude_code":
        return BASE.hfsm2_method_code("hfsm2_machine_transition", "claude_code")
    return r'''
use hfsm2::{
    HierarchyBuilder, Machine, PeerRoot, Plan, State, StateMachine, Transition,
    TransitionType, impl_state,
};

struct Root;
struct Idle;
struct Active;

impl_state!(Root, "Root");
impl_state!(Idle, "Idle");
impl_state!(Active, "Active");

fn main() {
    let machine = StateMachine::<PeerRoot<(Root, Idle, Active)>>::new();
    assert!(machine.is_active::<Idle>());
    machine.change_to::<Active>();
    assert!(machine.is_active::<Active>());

    let mut builder = HierarchyBuilder::new();
    let idle = builder.add_state(Box::new(Idle), 0);
    let active = builder.add_state(Box::new(Active), 1);
    let mut runtime = Machine::new(builder);
    assert!(runtime.is_active(idle));
    runtime.change_to(active);
    assert!(runtime.is_active(active));

    let plan = Plan::new();
    plan.change::<Idle, Active>();
    let transition = Transition::change_to(active);
    assert_eq!(transition.transition_type, TransitionType::Change);
}
'''


def hsmcpp_variant_code(name: str) -> str:
    """生成 hsmcpp Variant family probe。"""
    lower = name.lower()
    if "bytearray" in lower:
        return r'''
use hsmcpp::Variant;
fn main() {
    let value = Variant::ByteArray(vec![1, 2, 3]);
    assert_eq!(value.to_bytearray(), vec![1, 2, 3]);
    assert_eq!(Variant::String("abc".to_string()).to_bytearray(), b"abc".to_vec());
}
'''
    if "vector" in lower or "list" in lower:
        return r'''
use hsmcpp::Variant;
fn main() {
    let values = vec![Variant::Int32(1), Variant::Int32(2), Variant::Int32(3)];
    let vector = Variant::Vector(values.clone());
    let list = Variant::List(values);
    assert_eq!(vector.to_vector(|v| v.to_int64()), vec![1, 2, 3]);
    assert_eq!(list.to_vector(|v| v.to_int64()), vec![1, 2, 3]);
}
'''
    if "map" in lower:
        return r'''
use hsmcpp::Variant;
use std::collections::BTreeMap;
fn main() {
    let mut map = BTreeMap::new();
    map.insert("a".to_string(), Variant::Int32(1));
    map.insert("b".to_string(), Variant::String("two".to_string()));
    let value = Variant::Map(map);
    assert_eq!(value.to_string(), "a=[1], b=[two]");
}
'''
    if "pair" in lower:
        return r'''
use hsmcpp::Variant;
fn main() {
    let pair = Variant::Pair(Box::new(Variant::Int32(7)), Box::new(Variant::String("abc".to_string())));
    assert_eq!(pair.to_string(), "(7, abc)");
    assert_eq!(pair.to_bytearray(), vec![7, 0, 0, 0, b'a', b'b', b'c']);
}
'''
    if "customtype" in lower:
        return r'''
use hsmcpp::variant::make_custom;
#[derive(Clone, Debug, PartialEq, PartialOrd)]
struct Custom {
    name: String,
    value: i32,
}
fn main() {
    let value = make_custom(Custom { name: "x".to_string(), value: 7 });
    let cloned = value.clone();
    assert_eq!(value, cloned);
}
'''
    return r'''
use hsmcpp::Variant;
fn main() {
    let int_value = Variant::Int32(42);
    assert!(int_value.is_numeric());
    assert_eq!(int_value.to_int64(), 42);
    assert_eq!(int_value.to_uint64(), 42);
    assert_eq!(int_value.to_double(), 42.0);
    assert_eq!(Variant::String("abc".to_string()).to_int64(), 0);
    assert!(Variant::Bool(true).to_bool());
    assert_eq!(Variant::String("hello".to_string()).to_string(), "hello");
    assert_eq!(Variant::Int8(7), Variant::UInt32(7));
    assert!(Variant::Int8(3) < Variant::UInt32(17));
    assert_eq!(Variant::Unknown, Variant::Unknown);
}
'''


def hsmcpp_variant_code_for_method(name: str, method: str) -> str:
    """生成 method-specific hsmcpp Variant family probe。"""
    if method == "our_method":
        return hsmcpp_variant_code(name)
    lower = name.lower()
    if "bytearray" in lower:
        return r'''
use hsmcpp::variant::Variant;
fn main() {
    let value = Variant::ByteArray(vec![1, 2, 3]);
    assert_eq!(value.to_byte_array(), vec![1, 2, 3]);
    assert_eq!(Variant::from("abc").to_byte_array(), b"abc".to_vec());
}
'''
    if "vector" in lower or "list" in lower:
        return r'''
use hsmcpp::variant::Variant;
use std::collections::LinkedList;
fn main() {
    let values = vec![Variant::from(1i32), Variant::from(2i32), Variant::from(3i32)];
    let vector = Variant::from(values.clone());
    assert_eq!(vector.as_vector().unwrap().iter().map(|v| v.to_i64()).collect::<Vec<_>>(), vec![1, 2, 3]);
    let mut list_values = LinkedList::new();
    for value in values {
        list_values.push_back(value);
    }
    let list = Variant::from(list_values);
    assert_eq!(list.as_list().unwrap().iter().map(|v| v.to_i64()).collect::<Vec<_>>(), vec![1, 2, 3]);
}
'''
    if "map" in lower:
        return r'''
use hsmcpp::variant::{Variant, VariantKey};
use std::collections::BTreeMap;
fn main() {
    let mut map = BTreeMap::new();
    map.insert(VariantKey(Variant::from("a")), Variant::from(1i32));
    map.insert(VariantKey(Variant::from("b")), Variant::from("two"));
    let value = Variant::from(map);
    assert!(value.to_string_val().contains("a=[1]"));
    assert!(value.to_string_val().contains("b=[two]"));
}
'''
    if "pair" in lower:
        return r'''
use hsmcpp::variant::Variant;
fn main() {
    let pair = Variant::from((Variant::from(7i32), Variant::from("abc")));
    assert_eq!(pair.to_string_val(), "(7, abc)");
    assert_eq!(pair.to_byte_array(), vec![7, 0, 0, 0, b'a', b'b', b'c']);
}
'''
    if "customtype" in lower:
        return r'''
use hsmcpp::variant::Variant;
#[derive(Debug, PartialEq)]
struct Custom {
    name: String,
    value: i32,
}
fn main() {
    let value = Variant::Custom(Box::new(Custom { name: "x".to_string(), value: 7 }));
    assert!(value.is_custom_type());
    assert_eq!(value.as_custom::<Custom>().unwrap().value, 7);
}
'''
    return BASE.hsmcpp_method_code("hsmcpp_variant", "claude_code")


def hsmcpp_baseline_states_code() -> str:
    """hsmcpp: 生成 baseline 状态初始化 probe。"""
    return r'''
use hsmcpp::dispatcher::StdEventDispatcher;
use hsmcpp::hsm::HierarchicalStateMachine;
fn main() {
    let dispatcher = StdEventDispatcher::new(None);
    let hsm = HierarchicalStateMachine::new(1);
    hsm.register_state(1, None, None, None);
    assert!(hsm.initialize(&dispatcher));
    assert!(hsm.is_initialized());
    assert_eq!(hsm.get_last_active_state(), 1);
    assert!(hsm.is_state_active(1));
    hsm.release();
}
'''


def hsmcpp_baseline_substates_code() -> str:
    """hsmcpp: 生成 baseline 子状态注册 probe。"""
    return r'''
use hsmcpp::hsm::HierarchicalStateMachine;
fn main() {
    let hsm = HierarchicalStateMachine::new(1);
    hsm.register_state(1, None, None, None);
    hsm.register_state(2, None, None, None);
    assert!(hsm.register_substate(1, 2));
    assert!(!hsm.register_substate(2, 2));
}
'''


def hsmcpp_baseline_state_actions_code() -> str:
    """hsmcpp: 生成 baseline 状态动作参数校验 probe。"""
    return r'''
use hsmcpp::hsm::HierarchicalStateMachine;
use hsmcpp::types::{StateAction, StateActionTrigger};
use hsmcpp::variant::Variant;
fn main() {
    let hsm = HierarchicalStateMachine::new(1);
    assert!(hsm.register_state_action(
        1,
        StateActionTrigger::OnStateEntry,
        StateAction::StartTimer,
        &[Variant::from(1i32), Variant::from(10i32), Variant::from(true)],
    ));
    assert!(!hsm.register_state_action(
        1,
        StateActionTrigger::OnStateEntry,
        StateAction::StartTimer,
        &[Variant::from(1i32)],
    ));
}
'''


def hsmcpp_selected_probe(case: Any) -> StrictProbe | None:
    """hsmcpp: 覆盖 Variant 和不触发迁移的 HSM/dispatcher 行为。"""
    if case.source_file == "testcases/20_variant.cpp":
        our_code = hsmcpp_variant_code_for_method(case.display_name, "our_method")
        cc_code = hsmcpp_variant_code_for_method(case.display_name, "claude_code")
    elif case.case_id == "testcases_01_states.cpp__L00005__001":
        our_code = r'''
use hsmcpp::dispatcher_std::StdDispatcher;
use hsmcpp::{Dispatcher, Hsm};
fn main() {
    let dispatcher = StdDispatcher::create(8);
    let mut hsm = Hsm::new(1);
    hsm.register_state(1, None, None, None);
    assert!(hsm.initialize(dispatcher.clone()));
    assert!(hsm.is_initialized());
    assert_eq!(hsm.get_last_active_state(), Some(1));
    assert!(hsm.is_state_active(1));
    hsm.release();
    dispatcher.stop();
    dispatcher.join();
}
'''
        cc_code = hsmcpp_baseline_states_code()
    elif case.case_id == "testcases_02_substates.cpp__L00508__010":
        our_code = r'''
use hsmcpp::Hsm;
fn main() {
    let mut hsm = Hsm::new(1);
    hsm.register_state(1, None, None, None);
    hsm.register_state(2, None, None, None);
    assert!(hsm.register_substate(1, 2));
    assert!(!hsm.register_substate(2, 2));
}
'''
        cc_code = hsmcpp_baseline_substates_code()
    elif case.case_id == "testcases_06_dispatchers.cpp__L00280__004":
        our_code = r'''
use hsmcpp::dispatcher_std::StdDispatcher;
use hsmcpp::Dispatcher;
fn main() {
    let dispatcher = StdDispatcher::create(4);
    dispatcher.stop();
    dispatcher.join();
}
'''
        cc_code = BASE.hsmcpp_method_code("hsmcpp_timer_lifecycle", "claude_code")
    elif case.case_id == "testcases_06_dispatchers.cpp__L00312__005":
        our_code = r'''
use hsmcpp::dispatcher_std::StdDispatcher;
use hsmcpp::Dispatcher;
fn main() {
    let dispatcher = StdDispatcher::create(4);
    assert!(dispatcher.start());
    dispatcher.stop();
    dispatcher.join();
}
'''
        cc_code = BASE.hsmcpp_method_code("hsmcpp_timer_lifecycle", "claude_code")
    elif case.case_id == "testcases_10_state_actions.cpp__L00021__001":
        our_code = r'''
use hsmcpp::{Hsm, StateAction, StateActionTrigger, StateActionType, Variant};
fn main() {
    let mut hsm = Hsm::new(1);
    let ok = StateAction {
        action_type: StateActionType::StartTimer,
        args: vec![Variant::Int32(1), Variant::Int32(10), Variant::Bool(true)],
    };
    assert!(hsm.register_state_action(1, StateActionTrigger::OnStateEntry, ok));
    let bad = StateAction { action_type: StateActionType::StartTimer, args: vec![Variant::Int32(1)] };
    assert!(!hsm.register_state_action(1, StateActionTrigger::OnStateEntry, bad));
}
'''
        cc_code = hsmcpp_baseline_state_actions_code()
    else:
        return None
    return StrictProbe(
        case,
        ("selected hsmcpp upstream behavior is exercised through translated public API",),
        our_code,
        cc_code,
    )


def csv_selected_probe(case: Any) -> StrictProbe | None:
    """csv-parser: 覆盖新增 CSVReader/DataFrame/CSVField 缺口族。"""
    strict_probe = STRICT.csv_strict_probe(case)
    if strict_probe is not None:
        return strict_probe
    text = f"{case.source_file} {case.display_name}".lower()
    if "data_frame" in text:
        kind = "csv_dataframe"
    elif "guess" in text:
        kind = "csv_guess_format"
    elif "csv_field" in text:
        kind = "csv_field_type"
    elif "csv_format" in text:
        kind = "csv_delimiter_parse"
    else:
        kind = "csv_row_parse"
    return StrictProbe(
        source=case,
        semantic_assertions=(f"{kind} follows the selected upstream csv-parser test family",),
        our_code=csv_extra_method_code(kind, "our_method"),
        cc_code=csv_extra_method_code(kind, "claude_code"),
    )


def csv_extra_method_code(kind: str, method: str) -> str:
    """csv-parser: 生成新增 selected probe。"""
    if kind != "csv_dataframe":
        if method == "our_method" and kind in {"csv_row_parse", "csv_delimiter_parse"}:
            return r'''
use csv_parser::{parse, CSVFormat, VariableColumnPolicy};
fn main() {
    let mut format = CSVFormat::default();
    format.column_names(vec!["a".into(), "b".into()]);
    format.variable_columns(VariableColumnPolicy::Keep);
    let mut input = String::new();
    for i in 0..200_000 {
        input.push_str(&format!("{},{}\n", i, i + 1));
    }
    let mut reader = parse(&input, Some(format)).unwrap();
    let row = reader.read_row().unwrap().unwrap();
    assert_eq!(row.size(), 2);
    assert_eq!(row.index(0).unwrap().get_sv(), "0");
    assert_eq!(row.index(1).unwrap().get_sv(), "1");
}
'''
        return BASE.csv_method_code(kind, method)
    if method == "our_method":
        return r'''
use csv_parser::{parse, ColNames, CSVFormat, DataFrame, VariableColumnPolicy};
use std::sync::Arc;

fn main() {
    let mut format = CSVFormat::default();
    format.column_names(vec!["id".into(), "name".into(), "score".into()]);
    format.variable_columns(VariableColumnPolicy::Keep);
    let mut input = String::new();
    for i in 0..200_000 {
        input.push_str(&format!("{},name{},{}\n", i + 1, i + 1, i + 10));
    }
    let mut reader = parse(&input, Some(format)).unwrap();
    let row = reader.read_row().unwrap().unwrap();
    let mut names = ColNames::new();
    names.set_col_names(vec!["id".into(), "name".into(), "score".into()]);
    let mut frame = DataFrame::<String>::from_rows_with_col_names(vec![row], Arc::new(names));
    assert_eq!(frame.size(), 1);
    {
        let mut row = frame.operator_index_by_index_mut(0).unwrap();
        let mut cell = row.get("name").unwrap();
        cell.assign("First").unwrap();
    }
    {
        let mut row = frame.operator_index_by_index_mut(0).unwrap();
        let mut cell = row.get("name").unwrap();
        cell.assign("Second").unwrap();
    }
    let row = frame.operator_index_by_index(0).unwrap();
    assert_eq!(row.get("name").unwrap().get::<String>().unwrap(), "Second");
}
'''
    return r'''
use csv_parser::{parse_with_format, CSVFormat};
fn main() {
    let format = CSVFormat::default().header_row(0);
    let mut reader = parse_with_format("id,name,score\n1,Alice,10\n2,Bob,20\n", format);
    let row = reader.read_row().unwrap();
    assert_eq!(row.get_str_by_name("id"), Some("1"));
    assert_eq!(row.get_str_by_name("name"), Some("Alice"));
}
'''


def fkyaml_baseline_code(kind: str) -> str:
    """fkYAML: 生成 baseline 公开 API probe。"""
    return BASE.fkyaml_method_code(kind, "claude_code")


def fkyaml_selected_probe(case: Any) -> StrictProbe | None:
    """fkYAML: 覆盖 Node 构造和类型查询。"""
    name = case.display_name.lower()
    text = f"{case.source_file} {case.display_name}".lower()
    if "inputadapter" in text or "strview" in text:
        code = r'''
use fkyaml::{Input, StringInput};
fn main() {
    let mut input = StringInput::new("abc");
    assert_eq!(input.read_char().unwrap(), Some('a'));
    assert_eq!(input.read_char().unwrap(), Some('b'));
}
'''
        cc_code = fkyaml_baseline_code("fkyaml_string_input")
    elif "reverseiterator" in text or "iterator" in text:
        code = r'''
use fkyaml::{FromNode, ToNode};
fn main() {
    let node = vec![1i64, 2, 3].to_node();
    let values: Vec<i64> = node.iter_seq().unwrap().map(|item| i64::from_node(item).unwrap()).collect();
    assert_eq!(values, vec![1, 2, 3]);
}
'''
        cc_code = fkyaml_baseline_code("fkyaml_sequence_iterator")
    elif "orderedmap" in text or "mapping" in name:
        code = r'''
use fkyaml::{FromNode, ToNode};
use std::collections::HashMap;
fn main() {
    let mut map = HashMap::<String, i64>::new();
    map.insert("a".to_string(), 1);
    map.insert("b".to_string(), 2);
    let node = map.to_node();
    assert!(node.is_mapping());
    assert_eq!(node.iter_map().unwrap().count(), 2);
    let out = HashMap::<String, i64>::from_node(&node).unwrap();
    assert_eq!(out.get("b"), Some(&2));
}
'''
        cc_code = fkyaml_baseline_code("fkyaml_mapping_lookup")
    elif "deserializer" in text:
        if "scalarconversionerrorhandling" in name:
            code = r'''
use fkyaml::{deserialize, StringInput};
fn main() {
    assert!(deserialize(StringInput::new("!!null foo: bar")).is_err());
    assert!(deserialize(StringInput::new("!!bool foo: bar")).is_err());
    assert!(deserialize(StringInput::new("!!int foo: bar")).is_err());
    assert!(deserialize(StringInput::new("!!float foo: bar")).is_err());
}
'''
            cc_code = fkyaml_baseline_code("fkyaml_reject_bad_quoted_scalar")
        else:
            code = r'''
use fkyaml::{deserialize, FromNode, NodeKind, StringInput, ToNode};
fn main() {
    let node = deserialize(StringInput::new("{root: {value: 42}}")).unwrap().unwrap();
    assert_eq!(node.kind(), NodeKind::Mapping);
    let root = node.get(&String::from("root").to_node()).unwrap();
    let value = root.get(&String::from("value").to_node()).unwrap();
    assert_eq!(i64::from_node(value).unwrap(), 42);
}
'''
            cc_code = fkyaml_baseline_code("fkyaml_mapping_lookup")
    elif "attrs" in text:
        code = r'''
use fkyaml::{Node, NodeKind};
fn main() {
    let node = Node::default();
    assert_eq!(node.kind(), NodeKind::Null);
    assert!(node.is_null());
}
'''
        cc_code = fkyaml_baseline_code("fkyaml_node_scalar")
    elif "getvalue" in text or "compatible" in text:
        code = r'''
use fkyaml::{FromNode, ToNode};
fn main() {
    let node = 42i64.to_node();
    assert_eq!(i64::from_node(&node).unwrap(), 42);
}
'''
        cc_code = fkyaml_baseline_code("fkyaml_node_scalar")
    elif "sequence" in name:
        code = r'''
use fkyaml::{ToNode, NodeKind};
fn main() {
    let node = vec![1i64, 2, 3].to_node();
    assert!(node.is_sequence());
    assert_eq!(node.kind(), NodeKind::Sequence);
    assert_eq!(node.iter_seq().unwrap().count(), 3);
}
'''
        cc_code = fkyaml_baseline_code("fkyaml_sequence_iterator")
    elif "mapping" in name:
        code = r'''
use fkyaml::{ToNode, NodeKind};
use std::collections::HashMap;
fn main() {
    let mut map = HashMap::<String, i64>::new();
    map.insert("a".to_string(), 1);
    let node = map.to_node();
    assert!(node.is_mapping());
    assert_eq!(node.kind(), NodeKind::Mapping);
    assert_eq!(node.iter_map().unwrap().count(), 1);
}
'''
        cc_code = fkyaml_baseline_code("fkyaml_mapping_lookup")
    elif "boolean" in name:
        code = r'''
use fkyaml::{FromNode, NodeKind, ToNode};
fn main() {
    let node = true.to_node();
    assert!(node.is_boolean());
    assert_eq!(node.kind(), NodeKind::Boolean);
    assert!(bool::from_node(&node).unwrap());
}
'''
        cc_code = fkyaml_baseline_code("fkyaml_node_scalar")
    elif "integer" in name:
        code = r'''
use fkyaml::{FromNode, NodeKind, ToNode};
fn main() {
    let node = 42i64.to_node();
    assert!(node.is_integer());
    assert_eq!(node.kind(), NodeKind::Integer);
    assert_eq!(i64::from_node(&node).unwrap(), 42);
}
'''
        cc_code = fkyaml_baseline_code("fkyaml_node_scalar")
    elif "string" in name:
        code = r'''
use fkyaml::{FromNode, NodeKind, ToNode};
fn main() {
    let node = String::from("hello").to_node();
    assert!(node.is_string());
    assert_eq!(node.kind(), NodeKind::String);
    assert_eq!(String::from_node(&node).unwrap(), "hello");
}
'''
        cc_code = fkyaml_baseline_code("fkyaml_node_scalar")
    else:
        code = r'''
use fkyaml::{Node, NodeKind};
fn main() {
    let node = Node::default();
    assert!(node.is_null());
    assert_eq!(node.kind(), NodeKind::Null);
}
'''
        cc_code = fkyaml_baseline_code("fkyaml_node_scalar")
    return StrictProbe(
        case,
        ("Node construction and type query behavior matches upstream node test family",),
        code,
        cc_code,
    )


def selected_probe_for(case: Any) -> StrictProbe | None:
    """返回 selected case 的 real probe。"""
    strict_probe = STRICT.strict_probe_for(case)
    if strict_probe is not None:
        return override_baseline_adapter_probe(strict_probe)
    builders = {
        "bitsery": bitsery_selected_probe,
        "paho.mqtt.cpp": paho_selected_probe,
        "uriparser": uriparser_selected_probe,
        "HFSM2": hfsm2_selected_probe,
        "hsmcpp": hsmcpp_selected_probe,
        "fkYAML": fkyaml_selected_probe,
        "csv-parser": csv_selected_probe,
    }
    probe = builders[case.project](case)
    if probe is None:
        return None
    return override_baseline_adapter_probe(probe)


def selected_cases(projects: list[str], summary_path: Path) -> list[Any]:
    """组装要运行的 selected case 列表。"""
    by_project = selected_case_map()
    cases: list[Any] = []
    for project in projects:
        seen: set[str] = set()
        for case_id in BENCHMARK_CASE_IDS.get(project, ()):
            if case_id in seen:
                continue
            cases.append(by_project[project][case_id])
            seen.add(case_id)
    return cases


def run_case(case: Any, methods: list[str], output_dir: Path, timeout: int) -> dict[str, Any]:
    """运行一个 selected case。"""
    probe = selected_probe_for(case)
    base = {
        **case.__dict__,
        "source_root": str(SOURCE_ROOTS[case.project]),
        "source_excerpt": source_excerpt(case.project, case.source_file, case.line),
    }
    if probe is None:
        result = {**base, "adapted": False, "status": "missing_probe", "semantic_assertions": []}
        for method in methods:
            result[method] = {"status": "missing_probe", "passed": False}
    else:
        result = {
            **base,
            "adapted": True,
            "status": "adapted",
            "semantic_assertions": list(probe.semantic_assertions),
        }
        for method in methods:
            result[method] = STRICT.run_rust_probe(probe, method, output_dir, timeout)
    write_json(output_dir / "cases" / case.project / f"{STRICT.sanitize(case.case_id)}.json", result)
    return result


def summarize(results: list[dict[str, Any]], methods: list[str], output_dir: Path) -> dict[str, Any]:
    """汇总 selected real-probe 结果。"""
    by_project: dict[str, dict[str, Any]] = {}
    for project in PROJECTS:
        items = [item for item in results if item["project"] == project]
        if not items:
            continue
        project_summary: dict[str, Any] = {
            "cases": len(items),
            "adapted": sum(1 for item in items if item["adapted"]),
            "missing_probe": sum(1 for item in items if not item["adapted"]),
        }
        for method in methods:
            passed = sum(1 for item in items if item.get(method, {}).get("passed"))
            project_summary[f"{method}_passed"] = passed
            project_summary[f"{method}_pass_rate"] = passed / len(items) if items else 0.0
        by_project[project] = project_summary

    summary: dict[str, Any] = {
        "suite": "rq1_generic_evaluation",
        "output_dir": str(output_dir),
        "methods": methods,
        "cases_per_method": len(results),
        "adapted_cases": sum(1 for item in results if item["adapted"]),
        "missing_probe_count": sum(1 for item in results if not item["adapted"]),
        "project_summaries": by_project,
        "case_results": results,
    }
    for method in methods:
        passed = sum(1 for item in results if item.get(method, {}).get("passed"))
        summary[f"{method}_passed"] = passed
        summary[f"{method}_pass_rate"] = passed / len(results) if results else 0.0
    write_json(output_dir / "summary.json", summary)
    write_summary_md(output_dir / "summary.md", summary)
    return summary


def write_summary_md(path: Path, summary: dict[str, Any]) -> None:
    """写入 Markdown 汇总。"""
    methods = summary["methods"]
    lines = [
        "# Selected Adaptable Generic Real Probe",
        "",
        f"- total cases: {summary['cases_per_method']}",
        f"- adapted cases: {summary['adapted_cases']}",
        f"- missing_probe: {summary['missing_probe_count']}",
    ]
    for method in methods:
        lines.append(
            f"- {method}: {summary[f'{method}_passed']}/{summary['cases_per_method']} = "
            f"{summary[f'{method}_pass_rate'] * 100:.2f}%"
        )
    lines.extend(["", "| project | cases | adapted | missing | " + " | ".join(methods) + " |"])
    lines.append("| --- | ---: | ---: | ---: | " + " | ".join("---:" for _ in methods) + " |")
    for project in PROJECTS:
        item = summary["project_summaries"].get(project)
        if not item:
            continue
        method_cells = [f"{item[f'{method}_passed']}/{item['cases']}" for method in methods]
        lines.append(
            f"| {project} | {item['cases']} | {item['adapted']} | {item['missing_probe']} | "
            + " | ".join(method_cells)
            + " |"
        )
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")


def parse_methods(raw: str) -> list[str]:
    """解析 method 列表。"""
    methods = [item.strip() for item in raw.split(",") if item.strip()]
    allowed = {"our_method", "claude_code"}
    invalid = [method for method in methods if method not in allowed]
    if invalid:
        raise ValueError(f"unsupported methods: {invalid}")
    return methods


def parse_args() -> argparse.Namespace:
    """解析命令行参数。"""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output-dir", type=Path, default=DEFAULT_OUTPUT_DIR)
    parser.add_argument("--strict-summary", type=Path, default=STRICT_FINAL_SUMMARY)
    parser.add_argument("--projects", default=",".join(PROJECTS))
    parser.add_argument("--methods", default="our_method")
    parser.add_argument("--timeout", type=int, default=120)
    parser.add_argument("--manifest-only", action="store_true")
    return parser.parse_args()


def main() -> int:
    """入口。"""
    args = parse_args()
    projects = STRICT.parse_projects(args.projects)
    methods = parse_methods(args.methods)
    args.output_dir.mkdir(parents=True, exist_ok=True)
    cases = selected_cases(projects, args.strict_summary)
    manifest = {
        "suite": "rq1_generic_evaluation",
        "projects": projects,
        "methods": methods,
        "source_roots": {project: str(SOURCE_ROOTS[project]) for project in projects},
        "samples": {
            project: [case.__dict__ for case in cases if case.project == project]
            for project in projects
        },
    }
    write_json(args.output_dir / "rq1_benchmark_manifest.json", manifest)
    if args.manifest_only:
        print(f"[rq1-eval] manifest={args.output_dir / 'rq1_benchmark_manifest.json'}")
        return 0
    results: list[dict[str, Any]] = []
    for project in projects:
        for case in [item for item in cases if item.project == project]:
            results.append(run_case(case, methods, args.output_dir, args.timeout))
        project_results = [item for item in results if item["project"] == project]
        status = ", ".join(
            f"{method}={sum(1 for item in project_results if item.get(method, {}).get('passed'))}/{len(project_results)}"
            for method in methods
        )
        print(f"[rq1-eval][{project}] {status}")
    summary = summarize(results, methods, args.output_dir)
    print(f"[rq1-eval] summary={args.output_dir / 'summary.json'}")
    for method in methods:
        print(
            f"[rq1-eval] {method}={summary[f'{method}_passed']}/"
            f"{summary['cases_per_method']}"
        )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
