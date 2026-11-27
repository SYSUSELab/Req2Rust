//! # uriparser — RFC 3986 URI 解析库
//!
//! 该库实现了 RFC 3986 定义的 URI 解析、归一化、引用解析、
//! 百分号编解码、查询字符串处理等功能。
//!
//! 本 crate 是 C 语言 [uriparser](https://uriparser.github.io/) 库的 Rust 移植版。
//!
//! ## 基本用法
//!
//! ```rust
//! use uriparser::{Uri, parse_uri};
//!
//! let uri = parse_uri("http://user:pass@example.com:80/path?query#frag").unwrap();
//! assert_eq!(uri.scheme.as_deref(), Some("http"));
//! assert_eq!(uri.host_text.as_deref(), Some("example.com"));
//! assert_eq!(uri.port_text.as_deref(), Some("80"));
//! assert_eq!(uri.to_string(), "http://user:pass@example.com:80/path?query#frag");
//! ```

pub mod types;
pub mod ip4;
pub mod ip6;
pub mod parse;
pub mod escape;
pub mod normalize;
pub mod resolve;
pub mod compare;
pub mod recompose;
pub mod query;
pub mod file;
pub mod shorten;

#[cfg(test)]
mod tests;

pub use types::*;

use std::fmt;

impl fmt::Display for Uri {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = recompose::uri_to_string(self);
        write!(f, "{}", s)
    }
}

/// 解析 URI 字符串并返回 URI 结构。
///
/// 相当于 C 库的 `uriParseSingleUriA`。
pub fn parse_uri(text: &str) -> Result<Uri, UriError> {
    parse::parse_uri_single(text)
}

/// 解析 URI 字符串（使用显式边界）并返回 URI 结构。
///
/// 相当于 C 库的 `uriParseSingleUriExA`。
pub fn parse_uri_ex(text: &str) -> Result<Uri, UriError> {
    parse::parse_uri_single_ex(text)
}

/// 将 URI 转换为字符串表示。
///
/// 相当于 C 库的 `uriToStringA`。
pub fn uri_to_string(uri: &Uri) -> String {
    recompose::uri_to_string(uri)
}

/// 计算 URI 字符串表示所需的字符数（不含终止符）。
pub fn uri_chars_required(uri: &Uri) -> usize {
    recompose::chars_required(uri)
}

/// 对字符串进行百分号编码。
///
/// 相当于 C 库的 `uriEscapeA`。
pub fn escape(input: &str, space_to_plus: bool, normalize_breaks: bool) -> String {
    escape::escape(input, space_to_plus, normalize_breaks)
}

/// 原地进行百分号解码。
///
/// 相当于 C 库的 `uriUnescapeInPlaceA`。
pub fn unescape(input: &str) -> String {
    escape::unescape_in_place(input)
}

/// 对字符串进行百分号解码（带额外选项）。
pub fn unescape_ex(input: &str, plus_to_space: bool, break_conversion: BreakConversion) -> String {
    escape::unescape_in_place_ex(input, plus_to_space, break_conversion)
}

/// 比较两个 URI 是否相等。
///
/// 相当于 C 库的 `uriEqualsUriA`。
pub fn equals_uri(a: &Uri, b: &Uri) -> bool {
    compare::uri_equals(a, b)
}

/// 归一化 URI 所有组件。
///
/// 相当于 C 库的 `uriNormalizeSyntaxA`。
pub fn normalize_uri(uri: &mut Uri) -> Result<(), UriError> {
    normalize::normalize_syntax(uri)
}

/// 按给定掩码归一化 URI。
///
/// 相当于 C 库的 `uriNormalizeSyntaxExA`。
pub fn normalize_uri_ex(uri: &mut Uri, mask: u32) -> Result<(), UriError> {
    normalize::normalize_syntax_ex(uri, mask)
}

/// 确定需要归一化的组件掩码。
///
/// 相当于 C 库的 `uriNormalizeSyntaxMaskRequiredExA`。
pub fn normalize_mask_required(uri: &Uri) -> u32 {
    normalize::normalize_syntax_mask_required(uri)
}

/// 执行引用解析（将相对引用解析为绝对 URI）。
///
/// 相当于 C 库的 `uriAddBaseUriA`。
pub fn add_base_uri(
    relative: &Uri,
    base: &Uri,
) -> Result<Uri, UriError> {
    resolve::add_base_uri(relative, base, ResolutionOptions::default())
}

/// 执行引用解析（带选项）。
///
/// 相当于 C 库的 `uriAddBaseUriExA`。
pub fn add_base_uri_ex(
    relative: &Uri,
    base: &Uri,
    options: ResolutionOptions,
) -> Result<Uri, UriError> {
    resolve::add_base_uri(relative, base, options)
}

/// 尝试从绝对 URI 中移除基础 URI，生成相对引用。
///
/// 相当于 C 库的 `uriRemoveBaseUriA`。
pub fn remove_base_uri(
    source: &Uri,
    base: &Uri,
    domain_root_mode: bool,
) -> Result<Uri, UriError> {
    shorten::remove_base_uri(source, base, domain_root_mode)
}

/// 将查询列表序列化为查询字符串。
///
/// 相当于 C 库的 `uriComposeQueryA`。
pub fn compose_query(items: &[QueryItem]) -> String {
    query::compose_query(items, true, true)
}

/// 将查询列表序列化为查询字符串（带选项）。
///
/// 相当于 C 库的 `uriComposeQueryExA`。
pub fn compose_query_ex(
    items: &[QueryItem],
    space_to_plus: bool,
    normalize_breaks: bool,
) -> String {
    query::compose_query(items, space_to_plus, normalize_breaks)
}

/// 解析查询字符串为键值对列表。
///
/// 相当于 C 库的 `uriDissectQueryMallocA`。
pub fn dissect_query(query_str: &str) -> Result<(Vec<QueryItem>, usize), UriError> {
    query::dissect_query(query_str, true, BreakConversion::DontTouch)
}

/// 解析查询字符串为键值对列表（带选项）。
///
/// 相当于 C 库的 `uriDissectQueryMallocExA`。
pub fn dissect_query_ex(
    query_str: &str,
    plus_to_space: bool,
    break_conversion: BreakConversion,
) -> Result<(Vec<QueryItem>, usize), UriError> {
    query::dissect_query(query_str, plus_to_space, break_conversion)
}

/// 将 Unix 文件名转换为 file:// URI 字符串。
///
/// 相当于 C 库的 `uriUnixFilenameToUriStringA`。
pub fn unix_filename_to_uri(filename: &str) -> Result<String, UriError> {
    file::filename_to_uri_string(filename, true)
}

/// 将 Windows 文件名转换为 file:// URI 字符串。
///
/// 相当于 C 库的 `uriWindowsFilenameToUriStringA`。
pub fn windows_filename_to_uri(filename: &str) -> Result<String, UriError> {
    file::filename_to_uri_string(filename, false)
}

/// 从 file:// URI 提取 Unix 文件名。
///
/// 相当于 C 库的 `uriUriStringToUnixFilenameA`。
pub fn uri_to_unix_filename(uri_str: &str) -> Result<String, UriError> {
    file::uri_string_to_filename(uri_str, true)
}

/// 从 file:// URI 提取 Windows 文件名。
///
/// 相当于 C 库的 `uriUriStringToWindowsFilenameA`。
pub fn uri_to_windows_filename(uri_str: &str) -> Result<String, UriError> {
    file::uri_string_to_filename(uri_str, false)
}
