pub use crate::*;

// 实现 URI 组件格式的格式检查（well-formedness）和 URI 相等比较。

use crate::types::*;
use crate::error::*;

pub fn is_well_formed_scheme(text: &[u8]) -> bool {
    if text.is_empty() { return false; }
    let first = text[0];
    if !((first >= b'A' && first <= b'Z') || (first >= b'a' && first <= b'z')) { return false; }
    for &ch in &text[1..] {
        if !((ch >= b'A' && ch <= b'Z') || (ch >= b'a' && ch <= b'z') || (ch >= b'0' && ch <= b'9') || ch == b'+' || ch == b'-' || ch == b'.') {
            return false;
        }
    }
    true
}

pub(crate) fn is_well_formed_user_info(text: &[u8]) -> bool {
    let mut i = 0;
    while i < text.len() {
        let c = text[i];
        if c.is_ascii_alphanumeric() || c == b'-' || c == b'.' || c == b'_' || c == b'~' { i += 1; }
        else if c == b'!' || c == b'$' || c == b'&' || c == b'\'' || c == b'(' || c == b')' || c == b'*' || c == b'+' || c == b',' || c == b';' || c == b'=' { i += 1; }
        else if c == b':' { i += 1; }
        else if c == b'%' {
            if i + 2 >= text.len() { return false; }
            let h1 = text[i+1]; let h2 = text[i+2];
            if !h1.is_ascii_hexdigit() || !h2.is_ascii_hexdigit() { return false; }
            i += 3;
        } else { return false; }
    }
    true
}

pub(crate) fn is_well_formed_host_ip4(text: &[u8]) -> bool {
    if text.is_empty() { return false; }
    crate::ip::parse_ipv4(text).is_ok()
}

pub(crate) fn is_well_formed_host_ip6(text: &[u8]) -> bool {
    if text.is_empty() { return false; }
    if text.len() > 39 { return false; }
    if text[0] == b'v' || text[0] == b'V' { return false; }
    let needed = 3 + text.len() + 1;
    let mut buf = Vec::new();
    if buf.try_reserve(needed).is_err() { return false; }
    buf.extend_from_slice(b"//["); buf.extend_from_slice(text); buf.push(b']');
    match crate::parse::parse_uri(&buf, None) { Ok(_) => true, Err(_) => false }
}

pub(crate) fn is_well_formed_host_ipfuture(text: &[u8]) -> bool {
    if text.is_empty() { return false; }
    let first = text[0];
    if first != b'v' && first != b'V' { return false; }
    let total_len = 4_usize.checked_add(text.len()).unwrap_or(usize::MAX);
    if total_len == usize::MAX { return false; }
    let mut synthetic = Vec::new();
    if synthetic.try_reserve_exact(total_len).is_err() { return false; }
    synthetic.extend_from_slice(b"//["); synthetic.extend_from_slice(text); synthetic.push(b']');
    match crate::parse::parse_uri(&synthetic, None) { Ok(_) => true, Err(_) => false }
}

pub(crate) fn is_well_formed_host_reg_name(text: &[u8]) -> bool {
    let mut i = 0;
    let len = text.len();
    while i < len {
        let c = text[i];
        match c {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~'
            | b'!' | b'$' | b'&' | b'\'' | b'(' | b')' | b'*' | b'+' | b',' | b';' | b'=' => { i += 1; }
            b'%' => {
                if i + 2 < len && text[i+1].is_ascii_hexdigit() && text[i+2].is_ascii_hexdigit() { i += 3; } else { return false; }
            }
            _ => return false,
        }
    }
    true
}

pub(crate) fn is_well_formed_port(text: &[u8]) -> bool {
    for &byte in text { if !byte.is_ascii_digit() { return false; } }
    true
}

pub(crate) fn is_well_formed_path(text: &[u8], has_host: bool) -> bool {
    if has_host && text.is_empty() { return false; }
    if text.is_empty() { return true; }
    if has_host && text[0] != b'/' { return false; }
    fn is_hex_digit(c: u8) -> bool { matches!(c, b'0'..=b'9' | b'A'..=b'F' | b'a'..=b'f') }
    fn is_path_char(c: u8) -> bool {
        matches!(c, b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~'
            | b'!' | b'$' | b'&' | b'\'' | b'(' | b')' | b'*' | b'+' | b',' | b';' | b'='
            | b':' | b'@' | b'/')
    }
    let mut i = 0;
    while i < text.len() {
        let c = text[i];
        if c == b'%' {
            if i + 2 >= text.len() { return false; }
            let h1 = text[i+1]; let h2 = text[i+2];
            if !is_hex_digit(h1) || !is_hex_digit(h2) { return false; }
            i += 3;
        } else if is_path_char(c) { i += 1; } else { return false; }
    }
    true
}

pub(crate) fn is_well_formed_query(text: &[u8]) -> bool {
    let is_hex = |c: u8| matches!(c, b'0'..=b'9' | b'A'..=b'F' | b'a'..=b'f');
    let is_allowed = |c: u8| matches!(c, b'0'..=b'9' | b'A'..=b'Z' | b'a'..=b'z'
        | b'-' | b'.' | b'_' | b'~'
        | b'!' | b'$' | b'&' | b'\'' | b'(' | b')' | b'*' | b'+' | b',' | b';' | b'='
        | b':' | b'@' | b'/' | b'?');
    let mut i = 0;
    while i < text.len() {
        let c = text[i];
        if c == b'%' {
            if i + 2 >= text.len() || !is_hex(text[i+1]) || !is_hex(text[i+2]) { return false; }
            i += 3;
        } else if is_allowed(c) { i += 1; } else { return false; }
    }
    true
}

pub(crate) fn is_well_formed_fragment(text: &[u8]) -> bool {
    let mut i = 0;
    while i < text.len() {
        match text[i] {
            b'%' => {
                if i + 2 >= text.len() || !text[i+1].is_ascii_hexdigit() || !text[i+2].is_ascii_hexdigit() { return false; }
                i += 3;
            }
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9'
            | b'-' | b'.' | b'_' | b'~'
            | b'!' | b'$' | b'&' | b'\'' | b'(' | b')' | b'*' | b'+' | b',' | b';' | b'='
            | b':' | b'@' | b'/' | b'?' => { i += 1; }
            _ => return false,
        }
    }
    true
}

pub fn equals_uri(a: Option<&crate::Uri>, b: Option<&crate::Uri>) -> bool {
    match (a, b) {
        (None, None) => true,
        (None, Some(_)) | (Some(_), None) => false,
        (Some(a_ref), Some(b_ref)) => equals_uri_non_null(a_ref, b_ref),
    }
}

fn equals_uri_non_null(a: &crate::Uri, b: &crate::Uri) -> bool {
    fn opt_text_range_eq(a: &Option<crate::TextRange>, b: &Option<crate::TextRange>) -> bool {
        match (a, b) { (None, None) => true, (Some(ra), Some(rb)) => ra.as_slice() == rb.as_slice(), _ => false }
    }
    if !opt_text_range_eq(&a.scheme, &b.scheme) { return false; }
    let a_has_host = match a.host_data { crate::HostData::None => a.host_text.is_some(), _ => true };
    let b_has_host = match b.host_data { crate::HostData::None => b.host_text.is_some(), _ => true };
    if !a_has_host && !b_has_host { if a.absolute_path != b.absolute_path { return false; } }
    if !opt_text_range_eq(&a.user_info, &b.user_info) { return false; }
    match (&a.host_data, &b.host_data) {
        (crate::HostData::None, crate::HostData::None) => { if !opt_text_range_eq(&a.host_text, &b.host_text) { return false; } }
        (crate::HostData::Ip4 { data: a4 }, crate::HostData::Ip4 { data: b4 }) => { if a4 != b4 { return false; } }
        (crate::HostData::Ip6 { data: a6 }, crate::HostData::Ip6 { data: b6 }) => { if a6 != b6 { return false; } }
        (crate::HostData::IpFuture { text: af }, crate::HostData::IpFuture { text: bf }) => { if af.as_slice() != bf.as_slice() { return false; } }
        (crate::HostData::RegName { text: ar }, crate::HostData::RegName { text: br }) => { if ar.as_slice() != br.as_slice() { return false; } }
        _ => { return false; }
    }
    if !opt_text_range_eq(&a.port_text, &b.port_text) { return false; }
    // Path comparison using safe references.
    let mut seg_a = a.path_head.as_deref();
    let mut seg_b = b.path_head.as_deref();
    loop {
        match (seg_a, seg_b) {
            (Some(seg_a_ref), Some(seg_b_ref)) => {
                if seg_a_ref.text.as_slice() != seg_b_ref.text.as_slice() { return false; }
                seg_a = seg_a_ref.next.as_deref();
                seg_b = seg_b_ref.next.as_deref();
            }
            (None, None) => break,
            _ => return false,
        }
    }
    if !opt_text_range_eq(&a.query, &b.query) { return false; }
    if !opt_text_range_eq(&a.fragment, &b.fragment) { return false; }
    true
}