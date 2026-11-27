//! URI 相对化模块
//!
//! 尝试从绝对 URI 中移除基础 URI，生成相对引用。
//! 实现 RFC 3986 Section 5.2.2 的逆过程。

use crate::types::*;

/// 尝试从绝对 URI 中移除基础 URI，生成相对引用。
///
/// 如果 source 和 base 共享 scheme 和 authority，则结果是一个相对引用。
/// 否则，结果仍然是绝对 URI（必要时带 scheme）。
///
/// - `domain_root_mode`: 创建相对于域根的路径
pub fn remove_base_uri(
    source: &Uri,
    base: &Uri,
    domain_root_mode: bool,
) -> Result<Uri, UriError> {
    // base 必须是绝对 URI
    if base.scheme.is_none() {
        return Err(UriError::RemoveBaseRelBase);
    }

    // source 必须是绝对 URI
    if source.scheme.is_none() {
        return Err(UriError::RemoveBaseRelSource);
    }

    let mut result = Uri::default();

    // 如果 scheme 不同，直接复制 source
    if source.scheme != base.scheme {
        result.scheme = source.scheme.clone();
        result.user_info = source.user_info.clone();
        result.host_text = source.host_text.clone();
        result.host_data = source.host_data.clone();
        result.port_text = source.port_text.clone();
        result.path_segments = source.path_segments.clone();
        result.absolute_path = source.absolute_path;
    } else {
        // scheme 相同
        // 检查 authority 是否相同
        if !authority_equals(source, base) {
            // authority 不同 → 复制 source 的 authority 和 path
            result.user_info = source.user_info.clone();
            result.host_text = source.host_text.clone();
            result.host_data = source.host_data.clone();
            result.port_text = source.port_text.clone();
            result.path_segments = source.path_segments.clone();
            result.absolute_path = source.absolute_path;
        } else {
            // authority 相同
            if domain_root_mode {
                // 相对于域根
                result.path_segments = source.path_segments.clone();
                result.absolute_path = true;
                fix_ambiguity(&mut result);
            } else {
                // 尝试计算相对路径
                result.absolute_path = false;
                compute_relative_path(&mut result, source, base);
            }
        }
    }

    result.query = source.query.clone();
    result.fragment = source.fragment.clone();

    Ok(result)
}

/// 比较两个 URI 的 authority 部分是否相同
fn authority_equals(a: &Uri, b: &Uri) -> bool {
    match (&a.host_data, &b.host_data) {
        (HostData::Ip4(ip4a), HostData::Ip4(ip4b)) => {
            ip4a.data == ip4b.data
        }
        (HostData::Ip6(ip6a), HostData::Ip6(ip6b)) => {
            ip6a.data == ip6b.data
        }
        (HostData::IpFuture(ipfa), HostData::IpFuture(ipfb)) => {
            ipfa == ipfb
        }
        (HostData::RegName, HostData::RegName) => {
            a.host_text == b.host_text
        }
        _ => false,
    }
}

/// 计算相对路径
fn compute_relative_path(result: &mut Uri, source: &Uri, base: &Uri) {
    let source_segs = &source.path_segments;
    let base_segs = &base.path_segments;

    // 跳过共同前缀
    let mut si = 0;
    let mut bi = 0;
    while si < source_segs.len() && bi < base_segs.len()
        && source_segs[si] == base_segs[bi]
    {
        // 如果 source 的当前段为空且一个已结束而另一个未结束，则停止
        if source_segs[si].is_empty()
            && ((si + 1 == source_segs.len()) != (bi + 1 == base_segs.len()))
        {
            break;
        }
        si += 1;
        bi += 1;
    }

    let mut path_naked = true;

    // 对 base 中剩余的每个段添加 ".."
    while bi < base_segs.len() && bi + 1 < base_segs.len() {
        bi += 1;
        result.path_segments.push("..".to_string());
        path_naked = false;
    }

    // 追加 source 中剩余的段
    while si < source_segs.len() {
        if path_naked {
            // 检查第一个段是否包含 ":"
            if source_segs[si].contains(':') {
                result.path_segments.push(".".to_string());
            } else if source_segs[si].is_empty() {
                result.path_segments.push(".".to_string());
            }
        }

        result.path_segments.push(source_segs[si].clone());
        path_naked = false;
        si += 1;
    }
}

/// 修复歧义（如 "//" 的情况）
fn fix_ambiguity(uri: &mut Uri) {
    if uri.absolute_path && !uri.path_segments.is_empty()
        && uri.path_segments[0].is_empty()
    {
        // 在前面插入 "." 段
        uri.path_segments.insert(0, ".".to_string());
    }
}
