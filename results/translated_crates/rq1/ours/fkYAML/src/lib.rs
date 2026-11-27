#![allow(missing_docs, non_snake_case, non_camel_case_types, non_upper_case_globals, dead_code, unused_imports, unused_variables, unused_mut)]

// 声明 fkYAML crate 公共接口，组织模块结构，重新导出核心类型并定义编译时特性及版本信息。


pub mod node;
pub mod error;
pub mod parse;
pub mod serialize;
pub mod convert;
pub mod io;
pub mod tag;
pub mod anchor;
pub mod encoding;

pub use node::{Node, NodeKind, NodeValue};
pub use error::Error;
pub use parse::{deserialize, deserialize_with_anchors, Lexer, Parser, Token};
pub use serialize::{serialize, Serializer};
pub use convert::{FromNode, ToNode};
pub use io::{Input, FileInput, StringInput, StreamInput};
pub use tag::{Tag, TagResolver, resolve_tag, resolve_implicit_tag};
pub use anchor::AnchorTable;
pub use encoding::YamlEscaper;
pub use encoding::utf::{encode_utf8, decode_utf8};

pub mod config {
    pub const VERSION: &str = env!("CARGO_PKG_VERSION");
    pub const MAJOR_VERSION: &str = env!("CARGO_PKG_VERSION_MAJOR");
    pub const MINOR_VERSION: &str = env!("CARGO_PKG_VERSION_MINOR");
    pub const PATCH_VERSION: &str = env!("CARGO_PKG_VERSION_PATCH");

    pub const HAS_STD_MAP: bool = false;
    pub const HAS_CXX_17: bool = false;
    pub const FK_YAML_ASSERT_ENABLED: bool = cfg!(debug_assertions);
}


