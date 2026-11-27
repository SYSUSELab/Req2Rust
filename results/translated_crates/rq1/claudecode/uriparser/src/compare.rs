//! URI 比较模块
//!
//! 比较两个 URI 的各个组件是否相等。

use crate::types::*;

/// 比较两个 URI 是否相等。
pub fn uri_equals(a: &Uri, b: &Uri) -> bool {
    // scheme
    if a.scheme != b.scheme {
        return false;
    }

    // absolute_path — 对无 host 的 URI 有意义
    if !a.has_host() && a.absolute_path != b.absolute_path {
        return false;
    }

    // user info
    if a.user_info != b.user_info {
        return false;
    }

    // Host
    match (&a.host_data, &b.host_data) {
        (HostData::Ip4(ip4a), HostData::Ip4(ip4b)) => {
            if ip4a.data != ip4b.data {
                return false;
            }
        }
        (HostData::Ip6(ip6a), HostData::Ip6(ip6b)) => {
            if ip6a.data != ip6b.data {
                return false;
            }
        }
        (HostData::IpFuture(ipfa), HostData::IpFuture(ipfb)) => {
            if ipfa != ipfb {
                return false;
            }
        }
        (HostData::RegName, HostData::RegName) => {
            if a.host_text != b.host_text {
                return false;
            }
        }
        _ => return false, // 主机数据类型不匹配
    }

    // portText
    if a.port_text != b.port_text {
        return false;
    }

    // Path
    if a.path_segments.len() != b.path_segments.len() {
        return false;
    }
    for (sa, sb) in a.path_segments.iter().zip(b.path_segments.iter()) {
        if sa != sb {
            return false;
        }
    }

    // query
    if a.query != b.query {
        return false;
    }

    // fragment
    if a.fragment != b.fragment {
        return false;
    }

    true
}
