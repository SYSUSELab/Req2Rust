#![allow(missing_docs, non_snake_case, non_camel_case_types, non_upper_case_globals, dead_code, unused_imports, unused_variables, unused_mut)]

// 库根模块，声明所有子模块并重新导出核心公共 API、类型、错误和内存管理器。


// unit_id: unit.rust.lib.modules
// description: 声明库的所有内部子模块。这些模块构成了库的功能组织，每个模块实现特定的 URI 处理职责：types 定义核心数据结构，error 定义错误类型，memory 提供内存管理接口，parse 实现解析，normalize 实现规范化，setter 实现组件设置，compare 实现格式检查和比较，compose 实现重组，query 实现查询解析和组合，escape 实现编码解码，ip 实现 IP 地址解析，file 实现文件路径转换，resolve 实现引用解析，version 提供版本信息。
// BEGIN GENERATED BODY unit.rust.lib.modules
pub mod types;
pub mod error;
pub mod memory;
pub mod parse;
pub mod normalize;
pub mod setter;
pub mod compare;
pub mod compose;
pub mod query;
pub mod escape;
pub mod ip;
pub mod file;
pub mod resolve;
pub mod version;
// END GENERATED BODY unit.rust.lib.modules

// unit_id: unit.rust.lib.re_exports
// description: 重新导出库的核心公共 API，使得下游用户可以直接从 crate 根访问主要类型、函数和枚举。导出的符号覆盖了 URI 数据结构（Uri, TextRange 等）、错误类型（UriError）、结果别名（UriResult）、内存管理器 trait（UriMemoryManager）、解析函数（parse_uri, parse_uri_ex）、规范化相关（NormalizationMask, normalize_mask_required, normalize_uri）、格式检查与比较（is_well_formed_scheme, equals_uri）、重组（uri_to_string 等）、查询（parse_query, compose_query）、编码解码（BreakConversion, encode_uri, decode_uri）、IP 解析（parse_ipv4, parse_ipv6）、文件路径转换（unix/windows 相关函数）、引用解析（ResolutionOptions, add_base_uri, remove_base_uri）和版本（runtime_version）。注意：setter 模块提供的 Uri 设置方法因是 impl Uri 的关联方法，无需显式重导出，会随 Uri 类型自动可见。
// requirements_refs: requirements://uriparser/files/include_uriparser_uri_h, requirements://uriparser/files/include_uriparser_uribase_h
// BEGIN GENERATED BODY unit.rust.lib.re_exports
pub use types::{Uri, TextRange, PathSegment, QueryList, HostData, Ownership, copy_uri_mm};
pub use error::{UriError, UriResult};
pub use memory::UriMemoryManager;
pub use parse::{parse_uri, parse_uri_ex};
pub use normalize::{NormalizationMask, normalize_mask_required, normalize_uri};
pub use compare::{is_well_formed_scheme, equals_uri};
pub use compose::{uri_to_string_chars_required, uri_to_string};
pub use query::{parse_query, compose_query};
pub use escape::{BreakConversion, encode_uri, decode_uri};
pub use ip::{parse_ipv4, parse_ipv6};
pub use file::{unix_filename_to_uri, uri_to_unix_filename, windows_filename_to_uri, uri_to_windows_filename};
pub use resolve::{ResolutionOptions, add_base_uri, remove_base_uri};
pub use version::runtime_version;
// END GENERATED BODY unit.rust.lib.re_exports
