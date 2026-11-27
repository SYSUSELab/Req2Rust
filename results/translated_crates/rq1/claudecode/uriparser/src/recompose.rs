//! URI 重组模块（序列化为字符串）
//!
//! 将 URI 结构转换为符合 RFC 3986 的字符串表示。

use crate::types::*;

/// 将 URI 转换为字符串。
pub fn uri_to_string(uri: &Uri) -> String {
    let mut result = String::new();

    // Scheme
    if let Some(ref scheme) = uri.scheme {
        result.push_str(scheme);
        result.push(':');
    }

    // Authority
    if uri.has_host() {
        result.push_str("//");

        // User info
        if let Some(ref user_info) = uri.user_info {
            result.push_str(user_info);
            result.push('@');
        }

        // Host
        match &uri.host_data {
            HostData::Ip4(ip4) => {
                result.push_str(&format!(
                    "{}.{}.{}.{}",
                    ip4.data[0], ip4.data[1], ip4.data[2], ip4.data[3]
                ));
            }
            HostData::Ip6(ip6) => {
                result.push('[');
                for i in 0..8 {
                    if i > 0 {
                        result.push(':');
                    }
                    let hi = ip6.data[2 * i];
                    let lo = ip6.data[2 * i + 1];
                    result.push_str(&format!("{:x}{:x}", hi, lo));
                }
                result.push(']');
            }
            HostData::IpFuture(ref ipf) => {
                result.push('[');
                result.push_str(ipf);
                result.push(']');
            }
            HostData::RegName => {
                if let Some(ref host) = uri.host_text {
                    result.push_str(host);
                }
            }
        }

        // Port
        if let Some(ref port) = uri.port_text {
            result.push(':');
            result.push_str(port);
        }
    }

    // Path
    if uri.absolute_path || (!uri.path_segments.is_empty() && uri.has_host()) {
        result.push('/');
    }

    if !uri.path_segments.is_empty() {
        for (i, seg) in uri.path_segments.iter().enumerate() {
            if i > 0 {
                result.push('/');
            }
            result.push_str(seg);
        }
    }

    // Query
    if let Some(ref query) = uri.query {
        result.push('?');
        result.push_str(query);
    }

    // Fragment
    if let Some(ref fragment) = uri.fragment {
        result.push('#');
        result.push_str(fragment);
    }

    result
}

/// 计算 URI 字符串表示所需的字符数（不含终止符）。
pub fn chars_required(uri: &Uri) -> usize {
    uri_to_string(uri).len()
}
