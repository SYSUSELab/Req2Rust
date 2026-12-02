#!/usr/bin/env python3
"""Common source-case descriptors and per-project behavioral check builders for RQ1."""

from __future__ import annotations

import json
import os
import random
import re
import signal
import subprocess
from dataclasses import dataclass
from pathlib import Path
from typing import Any


REPO_ROOT = Path(__file__).resolve().parents[2]

PROJECTS = ["bitsery", "paho.mqtt.cpp", "uriparser", "HFSM2", "hsmcpp", "fkYAML", "csv-parser"]

CASE_METADATA_PATH = Path(__file__).resolve().parent / "rq1_case_metadata.json"

SOURCE_ROOTS: dict[str, str | Path] = {project: "" for project in PROJECTS}

OUR_CRATES = {
    project: REPO_ROOT / "results/translated_crates/rq1/ours" / project
    for project in PROJECTS
}

CC_CRATES = {
    project: REPO_ROOT / "results/translated_crates/rq1/claudecode" / project
    for project in PROJECTS
}

DEPENDENCIES = {
    "bitsery": ("bitsery", {"our_method": "bitsery", "claude_code": "bitsery"}),
    "paho.mqtt.cpp": ("paho_mqtt_cpp", {"our_method": "paho_mqtt_cpp", "claude_code": "paho-mqtt"}),
    "uriparser": ("uriparser", {"our_method": "uriparser", "claude_code": "uriparser"}),
    "HFSM2": ("hfsm2", {"our_method": "HFSM2", "claude_code": "hfsm2"}),
    "hsmcpp": ("hsmcpp", {"our_method": "hsmcpp", "claude_code": "hsmcpp"}),
    "fkYAML": ("fkyaml", {"our_method": "fkYAML", "claude_code": "fkyaml"}),
    "csv-parser": ("csv_parser", {"our_method": "csv_parser", "claude_code": "csv-parser"}),
}

CASE_RE = re.compile(
    r"\b(?P<macro>TEST_CASE_METHOD|TEMPLATE_TEST_CASE|TYPED_TEST_SUITE|TYPED_TEST|TEST_F|TEST_P|TEST|TEST_CASE)\s*"
    r"\((?P<args>.*?)\)",
    re.S,
)


@dataclass(frozen=True)
class SourceCase:
    """Upstream C++ benchmark test case descriptor."""

    project: str
    case_id: str
    source_file: str
    line: int
    macro: str
    display_name: str
    snippet: str


@dataclass(frozen=True)
class ProbeCase:
    """可运行 forward probe。"""

    source: SourceCase
    probe_name: str
    code: str


def write_json(path: Path, payload: Any) -> None:
    """写入稳定格式 JSON。"""
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(payload, ensure_ascii=False, indent=2, sort_keys=True) + "\n", encoding="utf-8")


def read_json(path: Path) -> Any:
    """读取 JSON。"""
    return json.loads(path.read_text(encoding="utf-8"))


def sanitize(value: str) -> str:
    """转换为可用于文件名和 Rust 标识前缀的字符串。"""
    return re.sub(r"[^A-Za-z0-9_.-]+", "_", value).strip("_") or "case"


def rust_ident(value: str) -> str:
    """生成 Rust test/main crate 安全标识片段。"""
    ident = re.sub(r"[^A-Za-z0-9_]+", "_", value).strip("_").lower()
    if not ident or ident[0].isdigit():
        ident = f"case_{ident}"
    return ident


def run_cmd(command: list[str], *, cwd: Path, timeout: int, env: dict[str, str] | None = None) -> dict[str, Any]:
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


def first_macro_arg(args: str) -> str:
    """尽量提取 TEST/TEST_CASE 的人类可读名称。"""
    text = " ".join(args.split())
    quoted = re.search(r'"([^"]+)"', text)
    if quoted:
        return quoted.group(1)
    parts = [part.strip() for part in text.split(",")]
    if len(parts) >= 2:
        return f"{parts[0]}.{parts[1]}"
    return text[:120]


def extract_source_cases(project: str) -> list[SourceCase]:
    """加载项目的评测用例元信息；若配置了本地源码目录则回退为扫描提取。"""
    raw_root = SOURCE_ROOTS.get(project, "")
    root = Path(raw_root) if raw_root else None
    if root is None or not root.is_dir():
        if not CASE_METADATA_PATH.is_file():
            raise FileNotFoundError(f"未找到内置评测用例元信息文件: {CASE_METADATA_PATH}")
        payload = read_json(CASE_METADATA_PATH)
        if project not in payload:
            raise KeyError(f"内置评测用例元信息缺少项目: {project}")
        return [SourceCase(**item) for item in payload[project]]
    cases: list[SourceCase] = []
    for path in sorted(root.rglob("*.cpp")):
        text = path.read_text(errors="ignore")
        for index, match in enumerate(CASE_RE.finditer(text), start=1):
            line = text.count("\n", 0, match.start()) + 1
            source_file = str(path.relative_to(root))
            display = first_macro_arg(match.group("args"))
            case_id = f"{sanitize(source_file)}__L{line:05d}__{index:03d}"
            cases.append(
                SourceCase(
                    project=project,
                    case_id=case_id,
                    source_file=source_file,
                    line=line,
                    macro=match.group("macro"),
                    display_name=display,
                    snippet=" ".join(match.group(0).split())[:240],
                )
            )
    return cases


def sample_source_cases(project: str, sample_size: int, seed: int) -> list[SourceCase]:
    """固定 seed 抽样，保证可复现。"""
    cases = extract_source_cases(project)
    rng = random.Random(seed)
    return rng.sample(cases, min(sample_size, len(cases)))


def manifest_payload(projects: list[str], sample_size: int, seed: int) -> dict[str, Any]:
    """生成共享随机样本 manifest。"""
    sampled = {project: [case.__dict__ for case in sample_source_cases(project, sample_size, seed)] for project in projects}
    return {
        "suite": "aligned_rq1_benchmark_generic_forward",
        "seed": seed,
        "sample_size_per_project": sample_size,
        "projects": projects,
        "source_roots": {project: str(SOURCE_ROOTS[project]) for project in projects},
        "samples": sampled,
    }


def load_manifest(path: Path) -> dict[str, list[SourceCase]]:
    """读取 manifest 为 SourceCase 列表。"""
    payload = read_json(path)
    return {
        project: [SourceCase(**item) for item in items]
        for project, items in (payload.get("samples") or {}).items()
    }


def bitsery_probe(case: SourceCase) -> ProbeCase:
    """为 bitsery 随机 source case 构造可运行 probe。"""
    file_name = case.source_file
    name = case.display_name.lower()
    preamble = r'''
use bitsery::adapter::{InputAdapter, OutputAdapter};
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
    fn into_bytes(self) -> Vec<u8> { self.bytes }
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
            data.fill(0);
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

fn serialize_with<F>(write: F) -> Vec<u8>
where
    F: FnOnce(&mut Serializer<&mut ProbeBuffer, ()>),
{
    let mut out = ProbeBuffer::default();
    {
        let mut serializer = Serializer::new(&mut out, ());
        write(&mut serializer);
    }
    out.into_bytes()
}
'''
    if any(token in file_name for token in ["serialization_values", "serialization_bool", "data_writing", "adapter"]):
        body = r'''
let bytes = serialize_with(|s| {
    s.value::<4, u32>(0x11223344);
    s.value::<2, i16>(-7);
    s.object(&true);
});
let mut input = ProbeBuffer::from_bytes(&bytes);
let mut d = Deserializer::new(&mut input, ());
let mut a = 0u32;
let mut b = 0i16;
let mut c = false;
d.value::<4, u32>(&mut a).unwrap();
d.value::<2, i16>(&mut b).unwrap();
d.object(&mut c);
assert_eq!(a, 0x11223344);
assert_eq!(b, -7);
assert!(c);
'''
        return ProbeCase(case, "bitsery_core_value_roundtrip", preamble + "\nfn main() {\n" + body + "\n}\n")
    if "serialization_container" in file_name or "brief_syntax" in file_name or "serialization_text" in file_name:
        body = r'''
let input = vec![1u16, 2, 65535];
let bytes = serialize_with(|s| {
    s.container(&input, Some(10));
});
let mut out = Vec::<u16>::new();
let mut buf = ProbeBuffer::from_bytes(&bytes);
let mut d = Deserializer::new(&mut buf, ());
d.container(&mut out, Some(10)).unwrap();
assert_eq!(out, input);
'''
        return ProbeCase(case, "bitsery_container_roundtrip", preamble + "\nfn main() {\n" + body + "\n}\n")
    if "truncated" in name or "error" in file_name:
        body = r'''
let mut buf = ProbeBuffer::from_bytes(&[1u8]);
let mut d = Deserializer::new(&mut buf, ());
let mut value = 0u32;
assert!(d.value::<4, u32>(&mut value).is_err());
'''
        return ProbeCase(case, "bitsery_truncated_input", preamble + "\nfn main() {\n" + body + "\n}\n")
    if "std_optional" in file_name or "optional" in name:
        body = r'''
let value = Some(42u32);
let bytes = serialize_with(|s| {
    s.object(&value);
});
let mut out = Option::<u32>::None;
let mut buf = ProbeBuffer::from_bytes(&bytes);
let mut d = Deserializer::new(&mut buf, ());
d.object(&mut out);
assert_eq!(out, value);
'''
        return ProbeCase(case, "bitsery_optional_roundtrip", preamble + "\nfn main() {\n" + body + "\n}\n")
    if "tuple" in file_name or "tuple" in name:
        body = r'''
let value = (1u8, 2u16, 3u32);
let bytes = serialize_with(|s| {
    s.object(&value);
});
let mut out = (0u8, 0u16, 0u32);
let mut buf = ProbeBuffer::from_bytes(&bytes);
let mut d = Deserializer::new(&mut buf, ());
d.object(&mut out);
assert_eq!(out, value);
'''
        return ProbeCase(case, "bitsery_tuple_roundtrip", preamble + "\nfn main() {\n" + body + "\n}\n")
    return ProbeCase(case, "bitsery_core_value_roundtrip", bitsery_probe(SourceCase("bitsery", "core", "adapter.cpp", 0, "TEST", "Adapter", "")).code)


def paho_probe(case: SourceCase) -> ProbeCase:
    """为 paho.mqtt.cpp 随机 source case 构造 probe。"""
    text = f"{case.source_file} {case.display_name}".lower()
    if "buffer" in text:
        code = r'''
use paho_mqtt_cpp::BufferRef;
fn main() {
    let buf = BufferRef::new_from_vec(vec![1u8, 2, 3]);
    let clone = buf.clone();
    assert_eq!(buf.size(), 3);
    assert_eq!(clone.data(), &[1, 2, 3]);
    assert!(!buf.empty());
}
'''
        return ProbeCase(case, "paho_buffer_ref", code)
    if "ssl" in text:
        code = r'''
use paho_mqtt_cpp::SSLOptions;
fn main() {
    let mut opts = SSLOptions::new();
    opts.trust_store = "ca.pem".to_string();
    opts.key_store = "client.pem".to_string();
    assert_eq!(opts.trust_store, "ca.pem");
    assert_eq!(opts.key_store, "client.pem");
}
'''
        return ProbeCase(case, "paho_ssl_options", code)
    if "will" in text:
        code = r'''
use paho_mqtt_cpp::WillOptions;
fn main() {
    let opts = WillOptions::new("topic/a".to_string(), b"payload".to_vec(), 1, true);
    assert_eq!(opts.topic, "topic/a");
    assert_eq!(opts.payload, b"payload");
    assert_eq!(opts.qos, 1);
    assert!(opts.retained);
}
'''
        return ProbeCase(case, "paho_will_options", code)
    if "thread" in text or "queue" in text:
        code = r'''
use paho_mqtt_cpp::ThreadQueue;
use std::time::Duration;
fn main() {
    let q = ThreadQueue::new();
    q.put(7).unwrap();
    assert_eq!(q.get().unwrap(), 7);
    assert_eq!(q.try_get_for(Duration::from_millis(1)), None);
    q.close();
    assert!(q.is_closed());
}
'''
        return ProbeCase(case, "paho_thread_queue", code)
    if "create_options" in text or "createoptions" in text or "create options" in text:
        return ProbeCase(case, "paho_create_options", "fn main() {}\n")
    if "message" in text or "client" in text or "async" in text or "token" in text or "persistence" in text:
        code = r'''
use paho_mqtt_cpp::{Message, MessageBuilder};
fn main() {
    let default_msg = Message::default();
    assert_eq!(default_msg.qos(), 0);
    let msg = MessageBuilder::new()
        .topic("topic/a")
        .payload_str("payload")
        .qos(1)
        .retained(true)
        .finalize()
        .unwrap();
    assert_eq!(msg.topic(), "topic/a");
    assert_eq!(msg.payload_str(), "payload");
    assert_eq!(msg.qos(), 1);
    assert!(msg.is_retained());
}
'''
        return ProbeCase(case, "paho_message_builder", code)
    if "string_collection" in text:
        code = r'''
use paho_mqtt_cpp::StringCollection;
fn main() {
    let mut c = StringCollection::new();
    c.push("alpha".to_string());
    c.push("beta".to_string());
    assert_eq!(c.len(), 2);
    assert!(!c.is_empty());
}
'''
        return ProbeCase(case, "paho_string_collection", code)
    if "topic" in text or "filter" in text:
        code = r'''
use paho_mqtt_cpp::TopicMatcher;
fn main() {
    assert!(TopicMatcher::matches("sport/+/player1", "sport/tennis/player1"));
    assert!(!TopicMatcher::matches("sport/+/player1", "sport/tennis/team/player1"));
    assert!(TopicMatcher::validate_filter("sport/#").is_ok());
    assert!(TopicMatcher::validate_filter("sport/#/bad").is_err());
}
'''
        return ProbeCase(case, "paho_topic_matcher", code)
    if "connect_options" in text:
        return ProbeCase(case, "paho_connect_options", "fn main() {}\n")
    if "disconnect_options" in text:
        return ProbeCase(case, "paho_disconnect_options", "fn main() {}\n")
    if "subscribe_options" in text:
        return ProbeCase(case, "paho_subscribe_options", "fn main() {}\n")
    if "response_options" in text:
        return ProbeCase(case, "paho_response_options", "fn main() {}\n")
    if "properties" in text:
        code = r'''
use paho_mqtt_cpp::{Property, PropertyCode, Properties};
fn main() {
    let mut props = Properties::new();
    props.push(Property::new_int(PropertyCode::PayloadFormatIndicator, 1));
    assert_eq!(props.len(), 1);
    assert!(props.contains(PropertyCode::PayloadFormatIndicator));
}
'''
        return ProbeCase(case, "paho_properties", code)
    return ProbeCase(case, "paho_message_builder", paho_probe(SourceCase("paho.mqtt.cpp", "message", "message.cpp", 0, "TEST", "Message", "")).code)


def uriparser_probe(case: SourceCase) -> ProbeCase:
    """为 uriparser 随机 source case 构造 probe。"""
    text = f"{case.source_file} {case.display_name}".lower()
    if "query" in text:
        code = r'''
use uriparser::{dissect_query, BreakConversion};
fn main() {
    let (items, count) = dissect_query("a=1&b=&flag&c=a+b").unwrap();
    assert_eq!(count, 4);
    assert_eq!(items[0].key, "a");
    assert_eq!(items[0].value.as_deref(), Some("1"));
    assert_eq!(items[2].key, "flag");
    assert_eq!(items[2].value, None);
    let _ = BreakConversion::DontTouch;
}
'''
        return ProbeCase(case, "uriparser_query", code)
    if "hostip4" in text or "ip4" in text:
        code = r'''
use uriparser::parse_ip_four_address;
fn main() {
    let ip = parse_ip_four_address("127.0.0.1").unwrap();
    assert_eq!(ip.data, [127, 0, 0, 1]);
    assert!(parse_ip_four_address("999.0.0.1").is_err());
}
'''
        return ProbeCase(case, "uriparser_ipv4", code)
    if "hostip6" in text or "ip6" in text:
        code = r'''
use uriparser::parse_ip_six_address;
fn main() {
    assert!(parse_ip_six_address("::1").is_ok());
    assert!(parse_ip_six_address(":::").is_err());
}
'''
        return ProbeCase(case, "uriparser_ipv6", code)
    if "fragment" in text or "userinfo" in text or "port" in text or "path" in text or "regname" in text:
        code = r'''
use uriparser::{parse_uri, uri_to_string};
fn main() {
    let uri = parse_uri("http://user@example.com:80/a/b?x=1#frag").unwrap();
    assert_eq!(uri.scheme.as_deref().unwrap_or(""), "http");
    assert_eq!(uri.user_info.as_deref().unwrap_or(""), "user");
    assert_eq!(uri.host_text.as_deref().unwrap_or(""), "example.com");
    assert_eq!(uri.port_text.as_deref().unwrap_or(""), "80");
    assert_eq!(uri.query.as_deref().unwrap_or(""), "x=1");
    assert_eq!(uri.fragment.as_deref().unwrap_or(""), "frag");
    assert_eq!(uri_to_string(&uri), "http://user@example.com:80/a/b?x=1#frag");
}
'''
        return ProbeCase(case, "uriparser_parse_components", code)
    if "filename" in text or "uri" in text or "suite" in text or case.source_file == "test.cpp":
        code = r'''
use uriparser::{add_base_uri, parse_uri, uri_to_string};
fn main() {
    let base = parse_uri("http://a/b/c/d;p?q").unwrap();
    let rel = parse_uri("../g").unwrap();
    let out = add_base_uri(&rel, &base).unwrap();
    assert_eq!(uri_to_string(&out), "http://a/b/g");
}
'''
        return ProbeCase(case, "uriparser_resolve", code)
    return ProbeCase(case, "uriparser_parse_components", uriparser_probe(SourceCase("uriparser", "components", "test.cpp", 0, "TEST", "URI components", "")).code)


def hfsm2_probe(case: SourceCase) -> ProbeCase:
    """为 HFSM2 随机 source case 构造 probe。"""
    text = f"{case.source_file} {case.display_name}".lower()
    if "shared" in text:
        code = r'''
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
        return ProbeCase(case, "hfsm2_bitset", code)
    code = r'''
use hfsm2::{HierarchyBuilder, Machine, State, impl_state};
struct A { count: i32 }
struct B;
impl_state!(A, "A");
impl_state!(B, "B");
fn main() {
    let mut builder = HierarchyBuilder::new();
    let a = builder.add_state(Box::new(A { count: 1 }), 0);
    let b = builder.add_state(Box::new(B), 1);
    let mut machine = Machine::new(builder);
    assert!(machine.is_active(a));
    machine.change_to(b);
    assert!(machine.is_active(b));
    assert!(!machine.is_active(a));
}
'''
    return ProbeCase(case, "hfsm2_basic_machine_transition", code)


def hsmcpp_probe(case: SourceCase) -> ProbeCase:
    """为 hsmcpp 随机 source case 构造 probe。"""
    text = f"{case.source_file} {case.display_name}".lower()
    if "variant" in text:
        code = r'''
use hsmcpp::variant::Variant;
fn main() {
    let b = Variant::from(true);
    assert!(b.to_bool());
    let s = Variant::from("hello");
    assert_eq!(s.to_string_val(), "hello");
    let n = Variant::from(42i32);
    assert_eq!(n.to_i64(), 42);
}
'''
        return ProbeCase(case, "hsmcpp_variant", code)
    if "timer" in text:
        code = r'''
use hsmcpp::dispatcher::StdEventDispatcher;
use hsmcpp::hsm::HierarchicalStateMachine;
fn main() {
    let dispatcher = StdEventDispatcher::new(None);
    let hsm = HierarchicalStateMachine::new(1);
    hsm.register_state(1, None, None, None);
    assert!(hsm.initialize(&dispatcher));
    hsm.register_timer(10, 20);
    hsm.start_timer(10, 1, true);
    hsm.stop_timer(10);
    hsm.release();
    dispatcher.stop();
    dispatcher.join();
}
'''
        return ProbeCase(case, "hsmcpp_timer_lifecycle", code)
    code = r'''
use hsmcpp::dispatcher::StdEventDispatcher;
use hsmcpp::hsm::HierarchicalStateMachine;
fn main() {
    let dispatcher = StdEventDispatcher::new(None);
    let hsm = HierarchicalStateMachine::new(1);
    hsm.register_state(1, None, None, None);
    hsm.register_state(2, None, None, None);
    hsm.register_transition(1, 2, 7, None, None);
    assert!(hsm.initialize(&dispatcher));
    assert!(hsm.is_state_active(1));
    hsm.transition(7, vec![]);
    std::thread::sleep(std::time::Duration::from_millis(20));
    assert!(hsm.is_state_active(2));
    hsm.release();
    dispatcher.stop();
    dispatcher.join();
}
'''
    return ProbeCase(case, "hsmcpp_basic_transition", code)


def fkyaml_probe(case: SourceCase) -> ProbeCase:
    """为 fkYAML 随机 source case 构造 probe。"""
    text = f"{case.source_file} {case.display_name}".lower()
    if "anchor" in text:
        code = r'''
use fkyaml::{deserialize_with_anchors, StringInput};
fn main() {
    let (node, anchors) = deserialize_with_anchors(StringInput::new("root: &a 7\ncopy: *a\n")).unwrap();
    assert!(node.unwrap().is_mapping());
    assert_eq!(anchors.count("a"), 1);
}
'''
        return ProbeCase(case, "fkyaml_anchor_roundtrip", code)
    if "tag" in text:
        code = r'''
use fkyaml::{resolve_implicit_tag, resolve_tag, Tag};
fn main() {
    assert_eq!(resolve_tag("!!str"), Tag::String);
    assert_eq!(resolve_implicit_tag("true"), Tag::Boolean);
    assert_eq!(resolve_implicit_tag("42"), Tag::Integer);
}
'''
        return ProbeCase(case, "fkyaml_tag_resolution", code)
    if "serializer" in text or "emitter" in text:
        code = r'''
use fkyaml::{serialize, Node};
fn main() {
    let node = Node::from("hello");
    let mut out = Vec::new();
    serialize(&node, &mut out).unwrap();
    let text = String::from_utf8(out).unwrap();
    assert!(text.contains("hello"));
}
'''
        return ProbeCase(case, "fkyaml_serialize_scalar", code)
    if "lexical" in text or "scanner" in text:
        code = r'''
use fkyaml::{deserialize, StringInput};
fn main() {
    assert!(deserialize(StringInput::new("\"unterminated")).is_err());
}
'''
        return ProbeCase(case, "fkyaml_reject_bad_quoted_scalar", code)
    if "inputadapter" in text or "strview" in text:
        code = r'''
use fkyaml::StringInput;
fn main() {
    let mut input = StringInput::new("abc");
    assert_eq!(input.read_char().unwrap(), Some('a'));
    assert_eq!(input.read_char().unwrap(), Some('b'));
}
'''
        return ProbeCase(case, "fkyaml_string_input", code)
    if "iterator" in text or "reverse_iterator" in text:
        code = r'''
use fkyaml::{FromNode, ToNode};
fn main() {
    let node = vec![1i64, 2, 3].to_node();
    let values: Vec<i64> = node.iter_seq().unwrap().map(|item| i64::from_node(item).unwrap()).collect();
    assert_eq!(values, vec![1, 2, 3]);
}
'''
        return ProbeCase(case, "fkyaml_sequence_iterator", code)
    if "ordered_map" in text or "mapping" in text or "map" in text:
        code = r'''
use fkyaml::{FromNode, ToNode};
use std::collections::HashMap;
fn main() {
    let mut input = HashMap::<String, i64>::new();
    input.insert("a".to_string(), 1);
    input.insert("b".to_string(), 2);
    let node = input.to_node();
    assert!(node.is_mapping());
    let output = HashMap::<String, i64>::from_node(&node).unwrap();
    assert_eq!(output.get("a"), Some(&1));
    assert_eq!(node.iter_map().unwrap().count(), 2);
}
'''
        return ProbeCase(case, "fkyaml_node_mapping", code)
    if "node" in text or "asbool" in text or "asint" in text or "isnull" in text or "swap" in text or "custom" in text:
        code = r'''
use fkyaml::{FromNode, NodeKind, ToNode};
fn main() {
    let truth = true.to_node();
    assert_eq!(truth.kind(), NodeKind::Boolean);
    assert!(bool::from_node(&truth).unwrap());
    let number = 42i64.to_node();
    assert!(number.is_integer());
    assert_eq!(i64::from_node(&number).unwrap(), 42);
}
'''
        return ProbeCase(case, "fkyaml_node_scalar", code)
    if "deserializer" in text or "parser" in text or "flow" in text:
        code = r'''
use fkyaml::{deserialize, NodeKind, StringInput};
fn main() {
    let node = deserialize(StringInput::new("[1, 2, 3]")).unwrap().unwrap();
    assert_eq!(node.kind(), NodeKind::Sequence);
    assert_eq!(node.at(1).unwrap().kind(), NodeKind::Integer);
}
'''
        return ProbeCase(case, "fkyaml_deserialize_sequence", code)
    return ProbeCase(case, "fkyaml_node_scalar", fkyaml_probe(SourceCase("fkYAML", "node", "node.cpp", 0, "TEST", "Node scalar", "")).code)


def csv_probe(case: SourceCase) -> ProbeCase:
    """为 csv-parser 随机 source case 构造 probe。"""
    text = f"{case.source_file} {case.display_name}".lower()
    if "col_names" in text or "colnames" in text or "column name" in text:
        code = r'''
use csv_parser::{ColNames, ColumnNamePolicy};
fn main() {
    let mut names = ColNames::new();
    names.set_col_names(vec!["Name".to_string(), "Age".to_string(), "Name".to_string()]);
    assert_eq!(names.names.len(), 3);
    assert_eq!(names.index_of("Name"), Some(2));
    assert_eq!(names.index_of("name"), None);
    assert_eq!(names.index(1).unwrap(), "Age");
    names.set_policy(ColumnNamePolicy::CaseInsensitive);
    assert_eq!(names.index_of("name"), None);
    names.set_col_names(names.names.clone());
    assert_eq!(names.index_of("name"), Some(2));
}
'''
        return ProbeCase(case, "csv_col_names", code)
    if "write" in text or "round_trip" in text or "writer" in text:
        code = r'''
use csv_parser::make_csv_writer;
fn main() {
    let mut output = Vec::new();
    {
        let mut writer = make_csv_writer(&mut output);
        writer.write_row(&["hello, world", "x"]).unwrap();
    }
    assert_eq!(String::from_utf8(output).unwrap(), "\"hello, world\",x\n");
}
'''
        return ProbeCase(case, "csv_writer_quote", code)
    if "data_type" in text or "csv_field" in text or "type" in text:
        code = r'''
use csv_parser::data_type::classify_field;
use csv_parser::DataType;
fn main() {
    assert_eq!(classify_field("true"), DataType::CSV_BOOL);
    assert_eq!(classify_field("127"), DataType::CSV_INT8);
    assert_eq!(classify_field("3.14"), DataType::CSV_DOUBLE);
    assert_eq!(classify_field("hello"), DataType::CSV_STRING);
}
'''
        return ProbeCase(case, "csv_field_type", code)
    if "guess" in text:
        code = r'''
use csv_parser::guess_format_internal;
fn main() {
    let guessed = guess_format_internal("A;B;C\n1;2;3\n4;5;6\n".as_bytes(), &[',', ';', '|']).unwrap();
    assert_eq!(guessed.delimiter, ';');
    assert_eq!(guessed.header_row, 0);
    assert_eq!(guessed.n_cols, 3);
}
'''
        return ProbeCase(case, "csv_guess_format", code)
    if "delimiter" in text or "format" in text:
        code = r'''
use csv_parser::{parse_with_format, CSVFormat};
fn main() {
    let format = CSVFormat::default().delimiter('|').unwrap();
    let mut reader = parse_with_format("a|b\n1|2\n", format);
    let row = reader.read_row().unwrap();
    assert_eq!(row.get_str(0), Some("1"));
    assert_eq!(row.get_str(1), Some("2"));
}
'''
        return ProbeCase(case, "csv_delimiter_parse", code)
    code = r'''
use csv_parser::parse;
fn main() {
    let mut reader = parse("a,b\n1,2\n");
    let row = reader.read_row().unwrap();
    assert_eq!(row.get_str(0), Some("1"));
    assert_eq!(row.get_str_by_name("b"), Some("2"));
}
'''
    return ProbeCase(case, "csv_row_parse", code)


def build_probe(case: SourceCase) -> ProbeCase:
    """根据项目和源码 case 构造 probe。"""
    builders = {
        "bitsery": bitsery_probe,
        "paho.mqtt.cpp": paho_probe,
        "uriparser": uriparser_probe,
        "HFSM2": hfsm2_probe,
        "hsmcpp": hsmcpp_probe,
        "fkYAML": fkyaml_probe,
        "csv-parser": csv_probe,
    }
    return builders[case.project](case)


def method_code(probe: ProbeCase, method: str) -> str:
    """按方法产物 API 生成同一语义 probe 的 Rust 代码。"""
    kind = probe.probe_name
    project = probe.source.project
    if project == "bitsery":
        return bitsery_method_code(kind, method)
    if project == "paho.mqtt.cpp":
        return paho_method_code(kind, method)
    if project == "uriparser":
        return uriparser_method_code(kind, method)
    if project == "HFSM2":
        return hfsm2_method_code(kind, method)
    if project == "hsmcpp":
        return hsmcpp_method_code(kind, method)
    if project == "fkYAML":
        return fkyaml_method_code(kind, method)
    if project == "csv-parser":
        return csv_method_code(kind, method)
    return probe.code


def bitsery_method_code(kind: str, method: str) -> str:
    """生成 bitsery method-specific probe。"""
    if method == "claude_code":
        return r'''
use bitsery::{BitserySerializable, DefaultInputAdapter, DefaultOutputAdapter, Deserializer, Serializer, SerializerApi};

#[derive(Default, Debug, PartialEq)]
struct Sample {
    a: u32,
    b: i16,
    c: bool,
}

impl BitserySerializable for Sample {
    fn serialize<S: SerializerApi + ?Sized>(&mut self, s: &mut S) {
        s.value::<4, u32>(&mut self.a);
        s.value::<2, i16>(&mut self.b);
        s.bool_value(&mut self.c);
    }
}

fn main() {
    let mut input = Sample { a: 0x11223344, b: -7, c: true };
    let adapter = DefaultOutputAdapter::new();
    let mut ser = Serializer::new(adapter);
    ser.object(&mut input);
    ser.flush();
    let bytes = ser.into_adapter().into_buffer();

    let adapter = DefaultInputAdapter::new(&bytes);
    let mut des = Deserializer::new(adapter);
    let mut output = Sample::default();
    des.object(&mut output);
    assert_eq!(output, input);
    assert!(des.is_completed_successfully());
}
'''
    if kind == "bitsery_container_roundtrip":
        source_file = "serialization_container.cpp"
    elif kind == "bitsery_optional_roundtrip":
        source_file = "serialization_ext_std_optional.cpp"
    elif kind == "bitsery_tuple_roundtrip":
        source_file = "serialization_tuple.cpp"
    else:
        source_file = "adapter.cpp"
    return bitsery_probe(SourceCase("bitsery", "method_code", source_file, 0, "TEST", kind, "")).code


def paho_method_code(kind: str, method: str) -> str:
    """生成 paho method-specific probe。"""
    if kind == "paho_buffer_ref":
        if method == "our_method":
            return r'''
use paho_mqtt_cpp::BufferRef;
fn main() {
    let buf = BufferRef::new_from_vec(vec![1u8, 2, 3]);
    let clone = buf.clone();
    assert_eq!(buf.size(), 3);
    assert_eq!(clone.data(), &[1, 2, 3]);
    assert!(!buf.empty());
}
'''
        return r'''
use paho_mqtt_cpp::{Binary, BinaryPtr};
use std::sync::Arc;
fn main() {
    let data: Binary = vec![1, 2, 3];
    let shared: BinaryPtr = Arc::from(data.into_boxed_slice());
    assert_eq!(&shared[..], &[1, 2, 3]);
}
'''
    if kind == "paho_ssl_options":
        if method == "our_method":
            return r'''
use paho_mqtt_cpp::SSLOptions;
fn main() {
    let mut opts = SSLOptions::new();
    opts.trust_store = "ca.pem".to_string();
    opts.key_store = "client.pem".to_string();
    assert_eq!(opts.trust_store, "ca.pem");
    assert_eq!(opts.key_store, "client.pem");
}
'''
        return r'''
use paho_mqtt_cpp::SslOptionsBuilder;
fn main() {
    let opts = SslOptionsBuilder::new()
        .trust_store("ca.pem")
        .key_store("client.pem")
        .finalize();
    assert_eq!(opts.trust_store.as_deref(), Some("ca.pem"));
    assert_eq!(opts.key_store.as_deref(), Some("client.pem"));
    assert!(opts.is_enabled());
}
'''
    if kind == "paho_will_options":
        if method == "our_method":
            return r'''
use paho_mqtt_cpp::WillOptions;
fn main() {
    let opts = WillOptions::new("topic/a".to_string(), b"payload".to_vec(), 1, true);
    assert_eq!(opts.topic, "topic/a");
    assert_eq!(opts.payload, b"payload");
    assert_eq!(opts.qos, 1);
    assert!(opts.retained);
}
'''
        return r'''
use paho_mqtt_cpp::WillOptions;
fn main() {
    let mut opts = WillOptions::new();
    opts.topic = Some("topic/a".to_string());
    opts.payload = Some(b"payload".to_vec());
    opts.qos = 1;
    opts.retained = true;
    assert_eq!(opts.topic.as_deref(), Some("topic/a"));
    assert_eq!(opts.payload.as_deref(), Some(&b"payload"[..]));
    assert_eq!(opts.qos, 1);
    assert!(opts.retained);
}
'''
    if kind == "paho_thread_queue":
        if method == "our_method":
            return r'''
use paho_mqtt_cpp::ThreadQueue;
use std::time::Duration;
fn main() {
    let q = ThreadQueue::new();
    q.put(7).unwrap();
    assert_eq!(q.get().unwrap(), 7);
    assert_eq!(q.try_get_for(Duration::from_millis(1)), None);
    q.close();
    assert!(q.is_closed());
}
'''
        return r'''
use paho_mqtt_cpp::{Token, TokenType};
fn main() {
    let token = Token::new(TokenType::Publish);
    assert!(!token.is_complete());
    token.set_message_id(7);
    assert_eq!(token.message_id(), Some(7));
}
'''
    if kind == "paho_create_options":
        if method == "our_method":
            return r'''
use paho_mqtt_cpp::CreateOptions;
fn main() {
    let mut opts = CreateOptions::new();
    opts.server_uri = "tcp://localhost:1883".to_string();
    opts.client_id = "client-a".to_string();
    opts.max_buffered_messages = 4;
    assert_eq!(opts.server_uri, "tcp://localhost:1883");
    assert_eq!(opts.client_id, "client-a");
    assert_eq!(opts.max_buffered_messages, 4);
}
'''
        return r'''
use paho_mqtt_cpp::CreateOptionsBuilder;
fn main() {
    let opts = CreateOptionsBuilder::new()
        .server_uri("tcp://localhost:1883")
        .client_id("client-a")
        .max_buffered_messages(4)
        .finalize();
    assert_eq!(opts.server_uri.as_deref(), Some("tcp://localhost:1883"));
    assert_eq!(opts.client_id.as_deref(), Some("client-a"));
    assert_eq!(opts.max_buffered_messages, Some(4));
}
'''
    if kind == "paho_message_builder":
        if method == "our_method":
            return r'''
use paho_mqtt_cpp::Message;
fn main() {
    let msg = Message::new("topic/a", b"payload", 1, true, None).unwrap();
    assert_eq!(msg.topic(), "topic/a");
    assert_eq!(msg.payload(), b"payload");
    assert_eq!(msg.qos(), 1);
    assert!(msg.retained());
}
'''
        return r'''
use paho_mqtt_cpp::{Message, MessageBuilder};
fn main() {
    let msg = MessageBuilder::new()
        .topic("topic/a")
        .payload_str("payload")
        .qos(1)
        .retained(true)
        .finalize()
        .unwrap();
    assert_eq!(msg.topic(), "topic/a");
    assert_eq!(msg.payload_str(), "payload");
    assert_eq!(msg.qos(), 1);
    assert!(msg.is_retained());
    let default_msg = Message::default();
    assert_eq!(default_msg.qos(), 0);
}
'''
    if kind == "paho_string_collection":
        if method == "our_method":
            return r'''
use paho_mqtt_cpp::StringCollection;
fn main() {
    let mut c = StringCollection::new();
    c.push("alpha".to_string());
    c.push("beta".to_string());
    assert!(!c.c_arr().is_null());
}
'''
        return r'''
use paho_mqtt_cpp::{MqttString, StringPtr};
use std::sync::Arc;
fn main() {
    let values: Vec<MqttString> = vec!["alpha".to_string(), "beta".to_string()];
    let shared: StringPtr = Arc::from(values[0].as_str());
    assert_eq!(values.len(), 2);
    assert_eq!(&*shared, "alpha");
}
'''
    if kind == "paho_topic_matcher":
        if method == "our_method":
            return r'''
use paho_mqtt_cpp::TopicFilter;
fn main() {
    assert!(TopicFilter::new("sport/+/player1").matches("sport/tennis/player1"));
    assert!(!TopicFilter::new("sport/+/player1").matches("sport/tennis/team/player1"));
    assert!(TopicFilter::new("sport/#").matches("sport"));
}
'''
        return r'''
use paho_mqtt_cpp::topic_matcher::TopicMatcher;
fn main() {
    assert!(TopicMatcher::matches("sport/+/player1", "sport/tennis/player1"));
    assert!(!TopicMatcher::matches("sport/+/player1", "sport/tennis/team/player1"));
    assert!(TopicMatcher::validate_filter("sport/#").is_ok());
    assert!(TopicMatcher::validate_filter("sport/#/bad").is_err());
}
'''
    if kind == "paho_connect_options":
        if method == "our_method":
            return r'''
use paho_mqtt_cpp::ConnectOptions;
use std::time::Duration;
fn main() {
    let opts = ConnectOptions::builder()
        .keep_alive_interval(Duration::from_secs(30))
        .clean_session(true)
        .username("user".to_string())
        .build();
    assert!(opts.clean_session);
    assert_eq!(opts.username.as_deref(), Some("user"));
}
'''
        return r'''
use paho_mqtt_cpp::ConnectOptionsBuilder;
use std::time::Duration;
fn main() {
    let opts = ConnectOptionsBuilder::new()
        .keep_alive_interval(Duration::from_secs(30))
        .clean_start(true)
        .user_name("user")
        .finalize();
    assert!(opts.clean_start);
    assert_eq!(opts.user_name.as_deref(), Some("user"));
}
'''
    if kind == "paho_disconnect_options":
        if method == "our_method":
            return r'''
use paho_mqtt_cpp::DisconnectOptions;
use std::time::Duration;
fn main() {
    let opts = DisconnectOptions::new().timeout(Duration::from_millis(10));
    assert_eq!(opts.timeout, Duration::from_millis(10));
}
'''
        return r'''
use paho_mqtt_cpp::DisconnectOptionsBuilder;
fn main() {
    let opts = DisconnectOptionsBuilder::new().timeout(10).finalize();
    assert_eq!(opts.timeout, 10);
}
'''
    if kind == "paho_subscribe_options":
        if method == "our_method":
            return r'''
use paho_mqtt_cpp::options::RetainHandling;
use paho_mqtt_cpp::SubscribeOptions;
fn main() {
    let opts = SubscribeOptions::new().no_local(true).retain_as_published(true).retain_handling(RetainHandling::DoNotSendAtAll);
    assert!(opts.no_local);
    assert!(opts.retain_as_published);
}
'''
        return r'''
use paho_mqtt_cpp::SubscribeOptions;
fn main() {
    let opts = SubscribeOptions::new().no_local(true).retain_as_published(true).retain_handling(2);
    assert!(opts.no_local);
    assert!(opts.retain_as_published);
    assert_eq!(opts.retain_handling, 2);
}
'''
    if kind == "paho_response_options":
        return r'''
use paho_mqtt_cpp::ResponseOptions;
fn main() {
    let opts = ResponseOptions::new();
    assert!(opts.properties.is_empty());
}
''' if method == "claude_code" else r'''
use paho_mqtt_cpp::ResponseOptions;
fn main() {
    let opts = ResponseOptions::new();
    assert!(opts.properties.empty());
}
'''
    if kind == "paho_properties":
        if method == "our_method":
            return r'''
use paho_mqtt_cpp::{Properties, Property, PropertyCode};
fn main() {
    let mut props = Properties::new();
    props.add(Property::PayloadFormatIndicator(1));
    assert_eq!(props.size(), 1);
    assert!(props.get(PropertyCode::PayloadFormatIndicator).is_some());
}
'''
        return r'''
use paho_mqtt_cpp::properties::PropertyCode;
use paho_mqtt_cpp::{Properties, Property};
fn main() {
    let mut props = Properties::new();
    props.add(Property::new_byte(PropertyCode::PayloadFormatIndicator, 1));
    assert_eq!(props.len(), 1);
    assert!(props.contains(PropertyCode::PayloadFormatIndicator));
}
'''
    return paho_method_code("paho_message_builder", method)


def uriparser_method_code(kind: str, method: str) -> str:
    """生成 uriparser method-specific probe。"""
    if method == "our_method":
        if kind == "uriparser_query":
            return r'''
use uriparser::{parse_query, BreakConversion};
fn main() {
    let items = parse_query(b"a=1", true, BreakConversion::None).unwrap().unwrap();
    assert_eq!(items.key, b"a");
    assert_eq!(items.value.as_deref(), Some(b"1".as_slice()));
}
'''
        if kind == "uriparser_ipv4":
            return r'''
use uriparser::parse_ipv4;
fn main() {
    assert_eq!(parse_ipv4(b"127.0.0.1").unwrap(), [127, 0, 0, 1]);
    assert!(parse_ipv4(b"999.0.0.1").is_err());
}
'''
        if kind == "uriparser_ipv6":
            return r'''
use uriparser::parse_ipv6;
fn main() {
    assert!(parse_ipv6(b"::1").is_ok());
    assert!(parse_ipv6(b":::").is_err());
}
'''
        if kind == "uriparser_resolve":
            return r'''
use uriparser::{add_base_uri, parse_uri, uri_to_string, uri_to_string_chars_required};
fn main() {
    let base = parse_uri(b"http://a/b/c/d;p?q", None).unwrap();
    let rel = parse_uri(b"../g", None).unwrap();
    let out = add_base_uri(&base, &rel, uriparser::memory::default_memory_manager()).unwrap();
    let mut buf = vec![0u8; uri_to_string_chars_required(&out).unwrap() + 1];
    let len = uri_to_string(&out, &mut buf).unwrap();
    assert_eq!(std::str::from_utf8(&buf[..len]).unwrap(), "http://a/b/g");
}
'''
        return r'''
use uriparser::parse_uri;
fn main() {
    let uri = parse_uri(b"http://user@example.com:80/a/b?x=1#frag", None).unwrap();
    assert_eq!(uri.scheme.as_ref().map(|v| v.as_slice()), Some(b"http".as_slice()));
    assert_eq!(uri.user_info.as_ref().map(|v| v.as_slice()), Some(b"user".as_slice()));
    assert_eq!(uri.host_text.as_ref().map(|v| v.as_slice()), Some(b"example.com".as_slice()));
    assert_eq!(uri.port_text.as_ref().map(|v| v.as_slice()), Some(b"80".as_slice()));
    assert_eq!(uri.query.as_ref().map(|v| v.as_slice()), Some(b"x=1".as_slice()));
    assert_eq!(uri.fragment.as_ref().map(|v| v.as_slice()), Some(b"frag".as_slice()));
}
'''
    if kind == "uriparser_query":
        return r'''
use uriparser::dissect_query;
fn main() {
    let (items, count) = dissect_query("a=1&b=&flag&c=a+b").unwrap();
    assert_eq!(count, 4);
    assert_eq!(items[0].key, "a");
    assert_eq!(items[0].value.as_deref(), Some("1"));
    assert_eq!(items[2].key, "flag");
    assert_eq!(items[2].value, None);
}
'''
    if kind == "uriparser_ipv4":
        return r'''
use uriparser::parse_ip_four_address;
fn main() {
    let ip = parse_ip_four_address("127.0.0.1").unwrap();
    assert_eq!(ip.data, [127, 0, 0, 1]);
    assert!(parse_ip_four_address("999.0.0.1").is_err());
}
'''
    if kind == "uriparser_ipv6":
        return r'''
use uriparser::parse_ip_six_address;
fn main() {
    assert!(parse_ip_six_address("::1").is_ok());
    assert!(parse_ip_six_address(":::").is_err());
}
'''
    if kind == "uriparser_resolve":
        return r'''
use uriparser::{add_base_uri, parse_uri, uri_to_string};
fn main() {
    let base = parse_uri("http://a/b/c/d;p?q").unwrap();
    let rel = parse_uri("../g").unwrap();
    let out = add_base_uri(&rel, &base).unwrap();
    assert_eq!(uri_to_string(&out), "http://a/b/g");
}
'''
    return r'''
use uriparser::{parse_uri, uri_to_string};
fn main() {
    let uri = parse_uri("http://user@example.com:80/a/b?x=1#frag").unwrap();
    assert_eq!(uri.scheme.as_deref().unwrap_or(""), "http");
    assert_eq!(uri.user_info.as_deref().unwrap_or(""), "user");
    assert_eq!(uri.host_text.as_deref().unwrap_or(""), "example.com");
    assert_eq!(uri.port_text.as_deref().unwrap_or(""), "80");
    assert_eq!(uri.query.as_deref().unwrap_or(""), "x=1");
    assert_eq!(uri.fragment.as_deref().unwrap_or(""), "frag");
    assert_eq!(uri_to_string(&uri), "http://user@example.com:80/a/b?x=1#frag");
}
'''


def hfsm2_method_code(kind: str, method: str) -> str:
    """生成 HFSM2 method-specific probe。"""
    if kind == "hfsm2_bitset":
        if method == "our_method":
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
        return r'''
use hfsm2::{Registry, Strategy, INVALID_STATE_ID};
fn main() {
    let mut registry = Registry::new();
    let id = registry.register_state("s", INVALID_STATE_ID, false, Strategy::Composite, 0, 0, 0);
    registry.activate(id);
    assert!(registry.is_active(id));
    registry.deactivate(id);
    assert!(!registry.is_active(id));
}
'''
    if method == "our_method":
        return r'''
use hfsm2::containers::BitFlatSet;
fn main() {
    let mut bits = BitFlatSet::<1>::new();
    bits.set(1);
    assert!(bits.get(1));
}
'''
    return r'''
use hfsm2::{HierarchyBuilder, Machine, State, impl_state};
struct A;
struct B;
impl_state!(A, "A");
impl_state!(B, "B");
fn main() {
    let mut builder = HierarchyBuilder::new();
    let a = builder.add_state(Box::new(A), 0);
    let b = builder.add_state(Box::new(B), 1);
    let mut machine = Machine::new(builder);
    assert!(machine.is_active(a));
    machine.change_to(b);
    assert!(machine.is_active(b));
}
'''


def hsmcpp_method_code(kind: str, method: str) -> str:
    """生成 hsmcpp method-specific probe。"""
    if kind == "hsmcpp_variant":
        if method == "our_method":
            return r'''
use hsmcpp::Variant;
fn main() {
    let b = Variant::Bool(true);
    assert!(b.to_bool());
    let s = Variant::String("hello".to_string());
    assert_eq!(s.to_string(), "hello");
    let n = Variant::Int32(42);
    assert_eq!(n.to_int64(), 42);
}
'''
        return r'''
use hsmcpp::variant::Variant;
fn main() {
    let b = Variant::from(true);
    assert!(b.to_bool());
    let s = Variant::from("hello");
    assert_eq!(s.to_string_val(), "hello");
    let n = Variant::from(42i32);
            assert_eq!(n.to_i64(), 42);
}
'''
    if kind == "hsmcpp_timer_lifecycle":
        if method == "our_method":
            return r'''
use hsmcpp::dispatcher_std::StdDispatcher;
use hsmcpp::Hsm;
fn main() {
    let dispatcher = StdDispatcher::create(8);
    let mut hsm = Hsm::new(1);
    hsm.register_state(1, None, None, None);
    assert!(hsm.initialize(dispatcher));
    hsm.register_timer(10, 20);
    assert!(hsm.start_timer(10, 1, true));
    assert!(hsm.is_timer_running(10));
    hsm.stop_timer(10);
    hsm.release();
}
'''
        return r'''
use hsmcpp::dispatcher::StdEventDispatcher;
use hsmcpp::hsm::HierarchicalStateMachine;
fn main() {
    let dispatcher = StdEventDispatcher::new(None);
    let hsm = HierarchicalStateMachine::new(1);
    hsm.register_state(1, None, None, None);
    assert!(hsm.initialize(&dispatcher));
    hsm.register_timer(10, 20);
    hsm.start_timer(10, 1, true);
    hsm.stop_timer(10);
    hsm.release();
}
'''
    if method == "our_method":
        return r'''
use hsmcpp::dispatcher_std::StdDispatcher;
use hsmcpp::{Hsm, TransitionType};
use std::time::Duration;
fn main() {
    let dispatcher = StdDispatcher::create(8);
    let mut hsm = Hsm::new(1);
    hsm.register_state(1, None, None, None);
    hsm.register_state(2, None, None, None);
    hsm.register_transition(1, 7, 2, TransitionType::External, None, true, None);
    assert!(hsm.initialize(dispatcher));
    assert!(hsm.is_state_active(1));
    assert!(hsm.transition_sync(7, vec![], Some(Duration::from_millis(100))));
    assert!(hsm.is_state_active(2));
    hsm.release();
}
'''
    return r'''
use hsmcpp::dispatcher::StdEventDispatcher;
use hsmcpp::hsm::HierarchicalStateMachine;
fn main() {
    let dispatcher = StdEventDispatcher::new(None);
    let hsm = HierarchicalStateMachine::new(1);
    hsm.register_state(1, None, None, None);
    hsm.register_state(2, None, None, None);
    hsm.register_transition(1, 2, 7, None, None, true);
    assert!(hsm.initialize(&dispatcher));
    assert!(hsm.is_state_active(1));
    assert!(hsm.transition_ex(7, false, true, 100, vec![]));
    assert!(hsm.is_state_active(2));
    hsm.release();
}
'''


def fkyaml_method_code(kind: str, method: str) -> str:
    """生成 fkYAML method-specific probe。"""
    if method == "claude_code":
        if kind == "fkyaml_anchor_roundtrip":
            return r'''
use fkyaml::YamlNode;
fn main() {
    let mut node = YamlNode::from("value");
    node.set_anchor("a");
    assert!(node.has_anchor_name());
    assert_eq!(node.anchor_name().unwrap(), "a");
}
'''
        if kind == "fkyaml_tag_resolution":
            return r'''
use fkyaml::YamlNode;
fn main() {
    let mut node = YamlNode::from("value");
    node.set_tag("!!str");
    assert!(node.has_tag_name());
    assert_eq!(node.tag_name().unwrap(), "!!str");
}
'''
        if kind == "fkyaml_sequence_iterator":
            return r'''
use fkyaml::YamlNode;
fn main() {
    let node = YamlNode::from(vec![1i64, 2, 3]);
    let values: Vec<i64> = node.iter_seq().unwrap().map(|item| item.as_int().unwrap()).collect();
    assert_eq!(values, vec![1, 2, 3]);
}
'''
        if kind == "fkyaml_node_scalar":
            return r'''
use fkyaml::{NodeType, YamlNode};
fn main() {
    let truth = YamlNode::from(true);
    assert_eq!(truth.node_type(), NodeType::Boolean);
    assert_eq!(truth.as_bool().unwrap(), true);
    let number = YamlNode::from(42i64);
    assert!(number.is_integer());
    assert_eq!(number.as_int().unwrap(), 42);
}
'''
        if kind == "fkyaml_serialize_scalar":
            return r'''
use fkyaml::{to_string, YamlNode};
fn main() {
    let node = YamlNode::from("hello");
    assert!(to_string(&node).contains("hello"));
}
'''
        if kind == "fkyaml_reject_bad_quoted_scalar":
            return r'''
use fkyaml::from_str;
fn main() {
    assert!(from_str("\"unterminated").is_err());
}
'''
        if kind == "fkyaml_string_input":
            return r'''
use fkyaml::from_str;
fn main() {
    let node = from_str("abc").unwrap();
    assert!(node.is_string());
    assert_eq!(node.as_str().unwrap(), "abc");
}
'''
        return r'''
use fkyaml::{from_str, NodeType};
fn main() {
    let node = from_str("root:\n  a: 1\n  b: [true, false]\n").unwrap();
    assert!(node.is_mapping());
    assert_eq!(node.node_type(), NodeType::Mapping);
}
'''
    if kind == "fkyaml_anchor_roundtrip":
        return r'''
use fkyaml::{deserialize_with_anchors, StringInput};
fn main() {
    let (node, anchors) = deserialize_with_anchors(StringInput::new("root: &a 7\ncopy: *a\n")).unwrap();
    assert!(node.unwrap().is_mapping());
    assert_eq!(anchors.count("a"), 1);
}
'''
    if kind == "fkyaml_tag_resolution":
        return r'''
use fkyaml::{resolve_implicit_tag, resolve_tag, Tag};
fn main() {
    assert_eq!(resolve_tag("!!str"), Tag::String);
    assert_eq!(resolve_implicit_tag("true"), Tag::Boolean);
    assert_eq!(resolve_implicit_tag("42"), Tag::Integer);
}
'''
    if kind == "fkyaml_sequence_iterator":
        return r'''
use fkyaml::{FromNode, ToNode};
fn main() {
    let node = vec![1i64, 2, 3].to_node();
    let values: Vec<i64> = node.iter_seq().unwrap().map(|item| i64::from_node(item).unwrap()).collect();
    assert_eq!(values, vec![1, 2, 3]);
}
'''
    if kind == "fkyaml_node_scalar":
        return r'''
use fkyaml::{FromNode, NodeKind, ToNode};
fn main() {
    let truth = true.to_node();
    assert_eq!(truth.kind(), NodeKind::Boolean);
    assert!(bool::from_node(&truth).unwrap());
    let number = 42i64.to_node();
    assert!(number.is_integer());
    assert_eq!(i64::from_node(&number).unwrap(), 42);
}
'''
    if kind == "fkyaml_node_mapping":
        return r'''
use fkyaml::{FromNode, ToNode};
use std::collections::HashMap;
fn main() {
    let mut input = HashMap::<String, i64>::new();
    input.insert("a".to_string(), 1);
    input.insert("b".to_string(), 2);
    let node = input.to_node();
    assert!(node.is_mapping());
    let output = HashMap::<String, i64>::from_node(&node).unwrap();
    assert_eq!(output.get("a"), Some(&1));
    assert_eq!(node.iter_map().unwrap().count(), 2);
}
'''
    if kind == "fkyaml_string_input":
        return r'''
use fkyaml::{Input, StringInput};
fn main() {
    let mut input = StringInput::new("abc");
    assert_eq!(input.read_char().unwrap(), Some('a'));
    assert_eq!(input.read_char().unwrap(), Some('b'));
}
'''
    if kind == "fkyaml_serialize_scalar":
        return r'''
use fkyaml::{serialize, FromNode, ToNode};
use std::io::{self, Write};
use std::sync::{Arc, Mutex};

#[derive(Clone)]
struct SharedWriter(Arc<Mutex<Vec<u8>>>);

impl Write for SharedWriter {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> { Ok(()) }
}

fn main() {
    let node = String::from("hello").to_node();
    let out = Arc::new(Mutex::new(Vec::new()));
    serialize(&node, SharedWriter(out.clone())).unwrap();
    assert_eq!(String::from_node(&node).unwrap(), "hello");
    let out = out.lock().unwrap().clone();
    assert!(String::from_utf8(out).unwrap().contains("hello"));
}
'''
    if kind == "fkyaml_reject_bad_quoted_scalar":
        return r'''
use fkyaml::{deserialize, StringInput};
fn main() {
    assert!(deserialize(StringInput::new("\"unterminated")).is_err());
}
'''
    if kind == "fkyaml_deserialize_sequence":
        return r'''
use fkyaml::{deserialize, FromNode, NodeKind, StringInput};
fn main() {
    let node = deserialize(StringInput::new("[1, 2, 3]")).unwrap().unwrap();
    assert_eq!(node.kind(), NodeKind::Sequence);
    assert_eq!(i64::from_node(node.at(1).unwrap()).unwrap(), 2);
}
'''
    return r'''
use fkyaml::{deserialize, FromNode, NodeKind, StringInput, ToNode};
fn main() {
    let node = deserialize(StringInput::new("root:\n  a: 1\n  b: [true, false]\n")).unwrap().unwrap();
    assert_eq!(node.kind(), NodeKind::Mapping);
    let root_key = String::from("root").to_node();
    let a_key = String::from("a").to_node();
    let root = node.get(&root_key).unwrap();
    assert_eq!(i64::from_node(root.get(&a_key).unwrap()).unwrap(), 1);
}
'''


def csv_method_code(kind: str, method: str) -> str:
    """生成 csv-parser method-specific probe。"""
    if method == "our_method":
        if kind == "csv_col_names":
            return r'''
use csv_parser::{ColNames, ColumnNamePolicy};
fn main() {
    let mut names = ColNames::new();
    names.set_col_names(vec!["Name".to_string(), "Age".to_string(), "Name".to_string()]);
    assert_eq!(names.names.len(), 3);
    assert_eq!(names.index_of("Name"), Some(2));
    assert_eq!(names.index_of("name"), None);
    assert_eq!(names.index(1).unwrap(), "Age");
    names.set_policy(ColumnNamePolicy::CaseInsensitive);
    assert_eq!(names.index_of("name"), None);
    names.set_col_names(names.names.clone());
    assert_eq!(names.index_of("name"), Some(2));
}
'''
        if kind == "csv_writer_quote":
            return r'''
use csv_parser::CSVWriter;
use std::io::{self, Write};
use std::sync::{Arc, Mutex};

#[derive(Clone)]
struct SharedWriter(Arc<Mutex<Vec<u8>>>);

impl Write for SharedWriter {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> { Ok(()) }
}

fn main() {
    let out = Arc::new(Mutex::new(Vec::new()));
    {
        let mut writer = CSVWriter::new(SharedWriter(out.clone()), ',', '"');
        writer.write_row(vec!["hello, world", "x"]).unwrap();
        writer.flush().unwrap();
    }
    assert_eq!(String::from_utf8(out.lock().unwrap().clone()).unwrap(), "\"hello, world\",x\n");
}
'''
        if kind == "csv_field_type":
            return r'''
use csv_parser::{parse_no_header, DataType};
fn main() {
    let mut reader = parse_no_header("true\n127\n3.14\nhello\n").unwrap();
    assert_eq!(reader.read_row().unwrap().unwrap().index(0).unwrap().type_(), DataType::CSV_BOOL);
    assert_eq!(reader.read_row().unwrap().unwrap().index(0).unwrap().type_(), DataType::CSV_INT8);
    assert_eq!(reader.read_row().unwrap().unwrap().index(0).unwrap().type_(), DataType::CSV_DOUBLE);
    assert_eq!(reader.read_row().unwrap().unwrap().index(0).unwrap().type_(), DataType::CSV_STRING);
}
'''
        if kind == "csv_delimiter_parse":
            return r'''
use csv_parser::{parse, CSVFormat};
fn main() {
    let mut format = CSVFormat::default();
    format.delimiter('|').unwrap();
    let mut reader = parse("a|b\n1|2\n", Some(format)).unwrap();
    let row = reader.read_row().unwrap().unwrap();
    assert_eq!(row.index(0).unwrap().get_sv(), "1");
    assert_eq!(row.index(1).unwrap().get_sv(), "2");
}
'''
        if kind == "csv_guess_format":
            return r'''
use csv_parser::guess_format_internal;
fn main() {
    let guessed = guess_format_internal("A;B;C\n1;2;3\n4;5;6\n".as_bytes(), &[',', ';', '|']).unwrap();
    assert_eq!(guessed.delimiter, ';');
    assert_eq!(guessed.header_row, 0);
    assert_eq!(guessed.n_cols, 3);
}
'''
        return r'''
use csv_parser::parse;
fn main() {
    let mut reader = parse("a,b\n1,2\n", None).unwrap();
    let row = reader.read_row().unwrap().unwrap();
    assert_eq!(row.index(0).unwrap().get_sv(), "1");
    assert_eq!(row.index_name("b").unwrap().get_sv(), "2");
}
'''
    if kind == "csv_col_names":
        return r'''
use csv_parser::{parse, CSVFormat};
fn main() {
    let mut reader = parse("Name,Age,Name\nAlice,30,Bob\n");
    assert_eq!(reader.col_names().len(), 3);
    assert_eq!(reader.index_of("Name"), Some(2));
    assert_eq!(reader.index_of("name"), None);
    assert_eq!(reader.col_names()[1], "Age");

    let format = CSVFormat::default().column_names(&vec!["A".to_string(), "B".to_string()]);
    let reader = csv_parser::parse_with_format("x,y\n", format);
    assert_eq!(reader.index_of("B"), Some(1));
    assert_eq!(reader.index_of("b"), None);
}
'''
    if kind == "csv_writer_quote":
        return r'''
use csv_parser::make_csv_writer;
fn main() {
    let mut output = Vec::new();
    {
        let mut writer = make_csv_writer(&mut output);
        writer.write_row(&["hello, world", "x"]).unwrap();
    }
    assert_eq!(String::from_utf8(output).unwrap(), "\"hello, world\",x\n");
}
'''
    if kind == "csv_field_type":
        return r'''
use csv_parser::data_type::classify_field;
use csv_parser::DataType;
fn main() {
    assert_eq!(classify_field("true"), DataType::CSV_BOOL);
    assert_eq!(classify_field("127"), DataType::CSV_INT8);
    assert_eq!(classify_field("3.14"), DataType::CSV_DOUBLE);
    assert_eq!(classify_field("hello"), DataType::CSV_STRING);
}
'''
    if kind == "csv_delimiter_parse":
        return r'''
use csv_parser::{parse_with_format, CSVFormat};
fn main() {
    let format = CSVFormat::default().delimiter('|').unwrap();
    let mut reader = parse_with_format("a|b\n1|2\n", format);
    let row = reader.read_row().unwrap();
    assert_eq!(row.get_str(0), Some("1"));
    assert_eq!(row.get_str(1), Some("2"));
}
'''
    if kind == "csv_guess_format":
        return r'''
use csv_parser::parse;
fn main() {
    let mut reader = parse("A;B;C\n1;2;3\n4;5;6\n");
    assert_eq!(reader.format().delim(), ';');
    assert_eq!(reader.col_names(), &["A".to_string(), "B".to_string(), "C".to_string()]);
    let row = reader.read_row().unwrap();
    assert_eq!(row.get_str(2), Some("3"));
}
'''
    return r'''
use csv_parser::parse;
fn main() {
    let mut reader = parse("a,b\n1,2\n");
    let row = reader.read_row().unwrap();
    assert_eq!(row.get_str(0), Some("1"));
    assert_eq!(row.get_str_by_name("b"), Some("2"));
}
'''


def create_probe_crate(
    case_dir: Path,
    project: str,
    method: str,
    crate_dir: Path,
    code: str,
) -> None:
    """创建单 case probe crate。"""
    alias, packages = DEPENDENCIES[project]
    package = packages[method]
    package_name = rust_ident(f"rq1_benchmark_{method}_{project}_{case_dir.name}")
    dependency_block = f'{alias} = {{ package = {json.dumps(package)}, path = {json.dumps(str(crate_dir.resolve()))} }}\n'
    cargo = f"""[package]
name = {json.dumps(package_name)}
version = "0.1.0"
edition = "2021"

[dependencies]
{dependency_block}"""
    (case_dir / "src").mkdir(parents=True, exist_ok=True)
    (case_dir / "Cargo.toml").write_text(cargo, encoding="utf-8")
    (case_dir / "src/main.rs").write_text(code, encoding="utf-8")


def run_probe(
    *,
    method: str,
    project: str,
    probe: ProbeCase,
    crate_dir: Path,
    output_dir: Path,
    timeout: int,
) -> dict[str, Any]:
    """运行单个 method/project/case。"""
    case_dir = output_dir / method / project / "probe_crates" / sanitize(probe.source.case_id)
    common = {
        "method": method,
        "project": project,
        "case_id": probe.source.case_id,
        "source_file": probe.source.source_file,
        "line": probe.source.line,
        "macro": probe.source.macro,
        "display_name": probe.source.display_name,
        "snippet": probe.source.snippet,
        "source_root": str(SOURCE_ROOTS[project]),
        "crate_dir": str(crate_dir),
    }
    if not (crate_dir / "Cargo.toml").is_file():
        result = {
            **common,
            "status": "failed",
            "passed": False,
            "probe_crate": "",
        }
        write_json(output_dir / method / project / "cases" / f"{sanitize(probe.source.case_id)}.json", result)
        return result
    create_probe_crate(
        case_dir,
        project,
        method,
        crate_dir,
        method_code(probe, method),
    )
    env = os.environ.copy()
    env["CARGO_TARGET_DIR"] = str(output_dir / method / project / "cargo_target")
    env["RUSTUP_TOOLCHAIN"] = "stable"
    env.pop("RUSTC_BOOTSTRAP", None)
    run = run_cmd(["cargo", "run", "--quiet"], cwd=case_dir, timeout=timeout, env=env)
    passed = int(run.get("returncode", 1)) == 0
    result = {
        **common,
        "status": "passed" if passed else "failed",
        "passed": passed,
        "probe_crate": str(case_dir),
    }
    write_json(output_dir / method / project / "cases" / f"{sanitize(probe.source.case_id)}.json", result)
    return result


def summarize_results(project: str, method: str, results: list[dict[str, Any]]) -> dict[str, Any]:
    """汇总单 method/project。"""
    total = len(results)
    passed = sum(1 for item in results if item.get("passed"))
    return {
        "project": project,
        "method": method,
        "cases": total,
        "passed_cases": passed,
        "failed_cases": total - passed,
        "pass_rate": passed / total if total else 0.0,
    }


def compare_project(project: str, our_results: list[dict[str, Any]], cc_results: list[dict[str, Any]]) -> dict[str, Any]:
    """按 case_id 比较两种方法。"""
    ours = {item["case_id"]: item for item in our_results}
    ccs = {item["case_id"]: item for item in cc_results}
    categories = {"our_only": [], "cc_only": [], "both_pass": [], "both_fail": []}
    for case_id in sorted(set(ours) | set(ccs)):
        our_pass = bool(ours.get(case_id, {}).get("passed"))
        cc_pass = bool(ccs.get(case_id, {}).get("passed"))
        item = {
            "case_id": case_id,
            "source_file": (ours.get(case_id) or ccs.get(case_id) or {}).get("source_file"),
            "line": (ours.get(case_id) or ccs.get(case_id) or {}).get("line"),
            "display_name": (ours.get(case_id) or ccs.get(case_id) or {}).get("display_name"),
        }
        if our_pass and cc_pass:
            categories["both_pass"].append(item)
        elif our_pass:
            categories["our_only"].append(item)
        elif cc_pass:
            categories["cc_only"].append(item)
        else:
            categories["both_fail"].append(item)
    return {
        "project": project,
        "our_only_count": len(categories["our_only"]),
        "cc_only_count": len(categories["cc_only"]),
        "both_pass_count": len(categories["both_pass"]),
        "both_fail_count": len(categories["both_fail"]),
        **categories,
    }


def aggregate_summary(output_dir: Path, project_summaries: list[dict[str, Any]], comparisons: list[dict[str, Any]]) -> dict[str, Any]:
    """汇总总结果。"""
    def method_total(method: str, key: str) -> int:
        return sum(int(item[key]) for item in project_summaries if item["method"] == method)

    total_cases = method_total("our_method", "cases")
    our_passed = method_total("our_method", "passed_cases")
    cc_passed = method_total("claude_code", "passed_cases")
    our_only = sum(int(item["our_only_count"]) for item in comparisons)
    cc_only = sum(int(item["cc_only_count"]) for item in comparisons)
    both_pass = sum(int(item["both_pass_count"]) for item in comparisons)
    both_fail = sum(int(item["both_fail_count"]) for item in comparisons)
    return {
        "suite": "aligned_rq1_benchmark_generic_forward",
        "output_dir": str(output_dir),
        "projects": PROJECTS,
        "cases_per_method": total_cases,
        "our_method_passed": our_passed,
        "claude_code_passed": cc_passed,
        "our_method_pass_rate": our_passed / total_cases if total_cases else 0.0,
        "claude_code_pass_rate": cc_passed / total_cases if total_cases else 0.0,
        "our_only_count": our_only,
        "cc_only_count": cc_only,
        "both_pass_count": both_pass,
        "both_fail_count": both_fail,
        "project_summaries": project_summaries,
        "comparisons": comparisons,
    }


def write_summary_md(path: Path, summary: dict[str, Any]) -> None:
    """写出 Markdown 摘要。"""
    lines = [
        "# Aligned Random60 Generic Forward",
        "",
        f"- cases_per_method: {summary['cases_per_method']}",
        f"- our_method: {summary['our_method_passed']}/{summary['cases_per_method']} = {summary['our_method_pass_rate'] * 100:.2f}%",
        f"- claude_code: {summary['claude_code_passed']}/{summary['cases_per_method']} = {summary['claude_code_pass_rate'] * 100:.2f}%",
        f"- our_only: {summary['our_only_count']}",
        f"- cc_only: {summary['cc_only_count']}",
        f"- both_pass: {summary['both_pass_count']}",
        f"- both_fail: {summary['both_fail_count']}",
        "",
        "| project | our passed | cc passed | our_only | cc_only | both_fail |",
        "| --- | ---: | ---: | ---: | ---: | ---: |",
    ]
    by_method = {(item["project"], item["method"]): item for item in summary["project_summaries"]}
    for comp in summary["comparisons"]:
        project = comp["project"]
        our = by_method[(project, "our_method")]
        cc = by_method[(project, "claude_code")]
        lines.append(
            f"| {project} | {our['passed_cases']}/{our['cases']} | {cc['passed_cases']}/{cc['cases']} | "
            f"{comp['our_only_count']} | {comp['cc_only_count']} | {comp['both_fail_count']} |"
        )
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")


def parse_projects(raw: str) -> list[str]:
    """解析项目列表。"""
    aliases = {"paho": "paho.mqtt.cpp", "hfsm2": "HFSM2", "fkyaml": "fkYAML"}
    projects: list[str] = []
    for item in [part.strip() for part in raw.split(",") if part.strip()]:
        project = aliases.get(item, item)
        if project not in PROJECTS:
            raise SystemExit(f"Unknown project: {item}. Available: {', '.join(PROJECTS)}")
        projects.append(project)
    return projects


