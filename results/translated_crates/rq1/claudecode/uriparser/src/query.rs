//! 查询字符串处理模块
//!
//! 将查询字符串解析为键值对列表，以及将键值对列表序列化为查询字符串。

use crate::types::*;
use crate::escape;

/// 将查询列表序列化为查询字符串。
///
/// 输出不包含前导的 '?'。
/// - `space_to_plus`: 将空格转为 '+'
/// - `normalize_breaks`: 将换行归一化为 "%0D%0A"
pub fn compose_query(items: &[QueryItem], space_to_plus: bool, normalize_breaks: bool) -> String {
    let mut result = String::new();

    for (i, item) in items.iter().enumerate() {
        if i > 0 {
            result.push('&');
        }
        // 编码 key
        result.push_str(&escape::escape(&item.key, space_to_plus, normalize_breaks));

        // 编码 value
        if let Some(ref value) = item.value {
            result.push('=');
            result.push_str(&escape::escape(value, space_to_plus, normalize_breaks));
        }
    }

    result
}

/// 解析查询字符串为键值对列表。
///
/// 输入不应包含前导的 '?'。
/// - `plus_to_space`: 将 '+' 转为 ' '
/// - `break_conversion`: 换行转换模式
pub fn dissect_query(
    query_str: &str,
    plus_to_space: bool,
    break_conversion: BreakConversion,
) -> Result<(Vec<QueryItem>, usize), UriError> {
    let mut items = Vec::new();

    // 按 '&' 分割
    for pair in query_str.split('&') {
        if pair.is_empty() {
            continue;
        }

        // 按第一个 '=' 分割
        if let Some(eq_pos) = pair.find('=') {
            let key = &pair[..eq_pos];
            let value = &pair[eq_pos + 1..];
            let key_decoded = escape::unescape_in_place_ex(key, plus_to_space, break_conversion);
            let value_decoded = escape::unescape_in_place_ex(value, plus_to_space, break_conversion);
            items.push(QueryItem {
                key: key_decoded,
                value: Some(value_decoded),
            });
        } else {
            let key_decoded = escape::unescape_in_place_ex(pair, plus_to_space, break_conversion);
            items.push(QueryItem {
                key: key_decoded,
                value: None,
            });
        }
    }

    let count = items.len();
    Ok((items, count))
}
