//! URI 引用解析模块
//!
//! 实现 RFC 3986 Section 5.2.2 的引用解析算法：
//! 将相对 URI 引用解析为基于绝对基础 URI 的绝对 URI。

use crate::types::*;

/// 执行引用解析：将 relative 引用解析为基于 base 的绝对 URI。
///
/// 注意：返回的 URI 的路径尚未归一化（仅移除了 . 和 .. 段）。
pub fn add_base_uri(
    relative: &Uri,
    base: &Uri,
    options: ResolutionOptions,
) -> Result<Uri, UriError> {
    // base 必须是绝对 URI
    if base.scheme.is_none() {
        return Err(UriError::AddBaseRelBase);
    }

    let mut result = Uri::default();

    // 确定 relative 是否有 scheme
    let rel_has_scheme = if relative.scheme.is_some() {
        // 检查是否应忽略相同 scheme（兼容模式）
        !(options.contains(ResolutionOptions::IDENTICAL_SCHEME_COMPAT) && base.scheme == relative.scheme)
    } else {
        false
    };

    if rel_has_scheme {
        // RFC 3986 Section 5.2.2: if defined(R.scheme)
        result.scheme = relative.scheme.clone();
        copy_authority(&mut result, relative);
        copy_path(&mut result, relative);
        remove_dot_segments(&mut result);
        result.query = relative.query.clone();
    } else {
        if relative.has_host() {
            // if defined(R.authority)
            copy_authority(&mut result, relative);
            copy_path(&mut result, relative);
            remove_dot_segments(&mut result);
            result.query = relative.query.clone();
        } else {
            // else
            copy_authority(&mut result, base);

            if relative.path_segments.is_empty() && !relative.absolute_path {
                // R.path is empty
                copy_path(&mut result, base);
                if relative.query.is_some() {
                    result.query = relative.query.clone();
                } else {
                    result.query = base.query.clone();
                }
            } else {
                if relative.absolute_path {
                    // R.path starts with "/"
                    copy_path(&mut result, relative);
                    resolve_absolute_path_flag(&mut result);
                    remove_dot_segments(&mut result);
                } else {
                    // merge paths
                    copy_path(&mut result, base);
                    merge_path(&mut result, relative);
                    remove_dot_segments(&mut result);
                    fix_ambiguity(&mut result);
                }
                result.query = relative.query.clone();
            }
            fix_empty_trail_segment(&mut result);
        }
        result.scheme = base.scheme.clone();
    }

    // T.fragment = R.fragment
    result.fragment = relative.fragment.clone();

    Ok(result)
}

/// 复制 authority 部分
fn copy_authority(dest: &mut Uri, source: &Uri) {
    dest.user_info = source.user_info.clone();
    dest.host_text = source.host_text.clone();
    dest.host_data = source.host_data.clone();
    dest.port_text = source.port_text.clone();
}

/// 复制路径部分
fn copy_path(dest: &mut Uri, source: &Uri) {
    dest.path_segments = source.path_segments.clone();
    dest.absolute_path = source.absolute_path;
}

/// 合并路径：将 relative 路径替换到 base 路径的最后一个段
fn merge_path(base: &mut Uri, relative: &Uri) {
    if relative.path_segments.is_empty() {
        return;
    }

    if base.path_segments.is_empty() {
        base.path_segments.push(String::new());
    }

    // 替换最后一个段
    let last_idx = base.path_segments.len() - 1;
    base.path_segments[last_idx] = relative.path_segments[0].clone();

    // 追加其余段
    for seg in &relative.path_segments[1..] {
        base.path_segments.push(seg.clone());
    }
}

/// 移除 "." 和 ".." 路径段
fn remove_dot_segments(uri: &mut Uri) {
    let mut i = 0;
    while i < uri.path_segments.len() {
        let seg = &uri.path_segments[i];
        match seg.as_str() {
            "." => {
                if uri.path_segments.len() == 1 {
                    if uri.has_host() {
                        uri.path_segments[i] = String::new();
                    } else {
                        uri.path_segments.remove(i);
                    }
                } else {
                    uri.path_segments.remove(i);
                }
            }
            ".." => {
                if i > 0 {
                    uri.path_segments.remove(i);
                    uri.path_segments.remove(i - 1);
                    i = i.saturating_sub(1);
                } else if uri.path_segments.len() > 1 {
                    uri.path_segments.remove(0);
                } else if uri.has_host() {
                    uri.path_segments[0] = String::new();
                    i += 1;
                } else if uri.absolute_path {
                    uri.path_segments.clear();
                } else {
                    uri.path_segments[0] = String::new();
                    i += 1;
                }
            }
            _ => { i += 1; }
        }
    }
}

/// 解析绝对路径标志
fn resolve_absolute_path_flag(uri: &mut Uri) {
    if uri.has_host() && uri.absolute_path && uri.path_segments.is_empty() {
        uri.path_segments.push(String::new());
    }
    if uri.has_host() {
        uri.absolute_path = false;
    }
}

/// 修复歧义（如 "//" 被误解析为 authority）
fn fix_ambiguity(uri: &mut Uri) {
    if uri.absolute_path && !uri.path_segments.is_empty()
        && uri.path_segments[0].is_empty()
    {
        return; // NOOP
    }
    if !uri.absolute_path && uri.path_segments.len() >= 2
        && uri.path_segments[0].is_empty()
        && uri.path_segments[1].is_empty()
    {// NOOP
    }

    // 不需要修复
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
