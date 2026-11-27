//! URI 归一化模块
//!
//! 实现 RFC 3986 Section 6 定义的 URI 归一化：
//! - 大小写归一化（scheme、host 转小写）
//! - 百分号编码归一化（大写字母、解码 unreserved 字符）
//! - 路径段归一化（移除 "." 和 ".." 段）
//! - 端口归一化（移除前导零）

use crate::types::*;

/// 判断字符是否属于 unreserved 集合
fn is_unreserved(code: u8) -> bool {
    matches!(code as char,
        'a'..='z' | 'A'..='Z' | '0'..='9' | '-' | '.' | '_' | '~'
    )
}

/// 检查字符串是否包含大写字母
fn contains_uppercase(s: &str) -> bool {
    s.chars().any(|c| c.is_ascii_uppercase())
}

/// 检查字符串是否包含需要归一化的百分号编码
fn contains_ugly_percent_encoding(s: &str) -> bool {
    let bytes = s.as_bytes();
    let mut i = 0;
    while i + 2 < bytes.len() {
        if bytes[i] == b'%' {
            // 检查小写十六进制字母
            if (bytes[i + 1].is_ascii_hexdigit() && bytes[i + 1].is_ascii_lowercase() && bytes[i + 1].is_ascii_alphabetic())
                || (bytes[i + 2].is_ascii_hexdigit() && bytes[i + 2].is_ascii_lowercase() && bytes[i + 2].is_ascii_alphabetic())
            {
                return true;
            }
            // 检查百分号编码的 unreserved 字符
            let left = hexdig_to_int(bytes[i + 1]);
            let right = hexdig_to_int(bytes[i + 2]);
            let code = 16 * left + right;
            if is_unreserved(code) {
                return true;
            }
        }
        i += 1;
    }
    false
}

fn hexdig_to_int(c: u8) -> u8 {
    match c {
        b'0'..=b'9' => c - b'0',
        b'a'..=b'f' => 10 + c - b'a',
        b'A'..=b'F' => 10 + c - b'A',
        _ => 0,
    }
}

fn hex_to_letter(value: u8, uppercase: bool) -> char {
    match value {
        0..=9 => (b'0' + value) as char,
        10 => if uppercase { 'A' } else { 'a' },
        11 => if uppercase { 'B' } else { 'b' },
        12 => if uppercase { 'C' } else { 'c' },
        13 => if uppercase { 'D' } else { 'd' },
        14 => if uppercase { 'E' } else { 'e' },
        _ => if uppercase { 'F' } else { 'f' },
    }
}

/// 修复百分号编码：大写化十六进制字母，解码 unreserved 字符
fn fix_percent_encoding(input: &str) -> String {
    let bytes = input.as_bytes();
    let len = bytes.len();
    let mut result = String::with_capacity(len);
    let mut i = 0;

    while i < len {
        if i + 2 < len && bytes[i] == b'%'
            && bytes[i + 1].is_ascii_hexdigit()
            && bytes[i + 2].is_ascii_hexdigit()
        {
            let left = hexdig_to_int(bytes[i + 1]);
            let right = hexdig_to_int(bytes[i + 2]);
            let code = 16 * left + right;
            if is_unreserved(code) {
                // 解码为实际字符
                result.push(code as char);
            } else {
                // 大写化
                result.push('%');
                result.push(hex_to_letter(left, true));
                result.push(hex_to_letter(right, true));
            }
            i += 3;
        } else {
            result.push(bytes[i] as char);
            i += 1;
        }
    }

    result
}

/// 将字符串转为小写
fn lowercase_str(s: &str) -> String {
    s.to_lowercase()
}

/// 将字符串转为小写，但保留百分号编码不变
fn lowercase_except_percent_encoding(s: &str) -> String {
    let bytes = s.as_bytes();
    let len = bytes.len();
    let mut result = String::with_capacity(len);
    let mut i = 0;

    while i < len {
        if bytes[i] == b'%' && i + 2 < len
            && bytes[i + 1].is_ascii_hexdigit()
            && bytes[i + 2].is_ascii_hexdigit()
        {
            result.push('%');
            result.push(bytes[i + 1] as char);
            result.push(bytes[i + 2] as char);
            i += 3;
        } else {
            let c = bytes[i] as char;
            if c.is_ascii_uppercase() {
                result.push(c.to_ascii_lowercase());
            } else {
                result.push(c);
            }
            i += 1;
        }
    }

    result
}

/// 移除端口号的前导零
fn strip_port_leading_zeros(port: &str) -> String {
    if port.is_empty() {
        return port.to_string();
    }
    // 找到第一个非零字符
    let trimmed = port.trim_start_matches('0');
    if trimmed.is_empty() {
        "0".to_string()
    } else {
        trimmed.to_string()
    }
}

/// 移除 "." 和 ".." 路径段
fn remove_dot_segments(path: &mut Vec<String>, relative: bool, has_host: bool) {
    let mut i = 0;
    while i < path.len() {
        let seg = &path[i];
        match seg.as_str() {
            "." => {
                if path.len() == 1 {
                    if has_host {
                        // 保留空段表示尾部斜杠
                        path[i] = String::new();
                    } else {
                        path.remove(i);
                    }
                } else if i == 0 && path.len() > 1 && path[1].is_empty() && !has_host {
                    // 不能移除 "./" 如果后面跟着空段且没有 host
                    i += 1;
                } else if relative && i == 0 && path.len() > 1 {
                    // 检查第一个段是否包含冒号
                    let next = &path[1];
                    if next.contains(':') {
                        i += 1; // 不能移除，会改变语义
                    } else {
                        path.remove(i);
                    }
                } else {
                    path.remove(i);
                }
            }
            ".." => {
                if relative {
                    if i == 0 {
                        // 不能移除相对路径中的前导 ".."
                        i += 1;
                        continue;
                    }
                    if i > 0 && path[i - 1] == ".." {
                        // 不能简化 "../.."
                        i += 1;
                        continue;
                    }
                }

                if i > 0 {
                    // 移除当前和前一个段
                    path.remove(i);
                    path.remove(i - 1);
                    i = i.saturating_sub(1);
                } else {
                    // 第一个段是 ".."
                    if path.len() > 1 {
                        path.remove(0);
                    } else if has_host {
                        path[0] = String::new();
                        i += 1;
                    } else {
                        path.remove(0);
                    }
                }
            }
            _ => {
                i += 1;
            }
        }
    }
}

/// 修复空尾部段
fn fix_empty_trail_segment(uri: &mut Uri) {
    if !uri.absolute_path && !uri.has_host()
        && uri.path_segments.len() == 1
        && uri.path_segments[0].is_empty()
    {
        uri.path_segments.clear();
    }
}

/// 确定需要归一化的组件掩码。
///
/// 检查 URI 中哪些组件需要归一化处理。
pub fn normalize_syntax_mask_required(uri: &Uri) -> u32 {
    let mut mask = 0u32;

    // Scheme
    if let Some(ref scheme) = uri.scheme {
        if contains_uppercase(scheme) {
            mask |= NormalizationMask::SCHEME;
        }
    }

    // Host
    if let Some(ref host) = uri.host_text {
        if contains_uppercase(host) {
            mask |= NormalizationMask::HOST;
        } else if contains_ugly_percent_encoding(host) {
            mask |= NormalizationMask::HOST;
        }
    }

    // Port
    if let Some(ref port) = uri.port_text {
        if port.len() > 1 && port.starts_with('0') {
            mask |= NormalizationMask::PORT;
        }
    }

    // User info
    if let Some(ref user_info) = uri.user_info {
        if contains_ugly_percent_encoding(user_info) {
            mask |= NormalizationMask::USER_INFO;
        }
    }

    // Path
    for seg in &uri.path_segments {
        if !seg.is_empty()
            && (seg == "." || seg == ".." || contains_ugly_percent_encoding(seg)) {
                mask |= NormalizationMask::PATH;
                break;
            }
    }

    // Query
    if let Some(ref query) = uri.query {
        if contains_ugly_percent_encoding(query) {
            mask |= NormalizationMask::QUERY;
        }
    }

    // Fragment
    if let Some(ref fragment) = uri.fragment {
        if contains_ugly_percent_encoding(fragment) {
            mask |= NormalizationMask::FRAGMENT;
        }
    }

    mask
}

/// 归一化 URI 所有组件。
pub fn normalize_syntax(uri: &mut Uri) -> Result<(), UriError> {
    normalize_syntax_ex(uri, !0u32)
}

/// 按给定掩码归一化 URI 指定组件。
pub fn normalize_syntax_ex(uri: &mut Uri, mask: u32) -> Result<(), UriError> {
    if mask == NormalizationMask::NORMALIZED {
        return Ok(());
    }

    // Scheme
    if mask & NormalizationMask::SCHEME != 0 {
        if let Some(ref scheme) = uri.scheme {
            uri.scheme = Some(lowercase_str(scheme));
        }
    }

    // Host
    if mask & NormalizationMask::HOST != 0 {
        if let HostData::IpFuture(ref ipf) = uri.host_data {
            let fixed = lowercase_str(ipf);
            uri.host_text = Some(fixed.clone());
            uri.host_data = HostData::IpFuture(fixed);
        } else if let Some(ref host) = uri.host_text {
            if !matches!(uri.host_data, HostData::Ip4(_) | HostData::Ip6(_)) {
                let fixed = fix_percent_encoding(host);
                let lowered = lowercase_except_percent_encoding(&fixed);
                uri.host_text = Some(lowered);
            }
        }
    }

    // Port
    if mask & NormalizationMask::PORT != 0 {
        if let Some(ref port) = uri.port_text {
            uri.port_text = Some(strip_port_leading_zeros(port));
        }
    }

    // User info
    if mask & NormalizationMask::USER_INFO != 0 {
        if let Some(ref ui) = uri.user_info {
            uri.user_info = Some(fix_percent_encoding(ui));
        }
    }

    // Path
    if mask & NormalizationMask::PATH != 0 {
        // 修复每个段的百分号编码
        for seg in &mut uri.path_segments {
            if !seg.is_empty() {
                *seg = fix_percent_encoding(seg);
            }
        }
        // 移除 "." 和 ".." 段
        let relative = uri.scheme.is_none() && !uri.absolute_path;
        let has_host = uri.has_host();
        remove_dot_segments(&mut uri.path_segments, relative, has_host);
        fix_empty_trail_segment(uri);
    }

    // Query
    if mask & NormalizationMask::QUERY != 0 {
        if let Some(ref query) = uri.query {
            uri.query = Some(fix_percent_encoding(query));
        }
    }

    // Fragment
    if mask & NormalizationMask::FRAGMENT != 0 {
        if let Some(ref fragment) = uri.fragment {
            uri.fragment = Some(fix_percent_encoding(fragment));
        }
    }

    Ok(())
}
