pub use crate::*;

// Reconstruct URI string from components.

use crate::types::*;
use crate::error::*;

fn recompose(uri: &Uri, dest: Option<&mut [u8]>) -> UriResult<usize> {
    fn format_ipv4(data: &[u8], buf: &mut [u8]) -> usize {
        let mut pos = 0;
        for i in 0..4 {
            if i > 0 { buf[pos] = b'.'; pos += 1; }
            let octet = data[i];
            if octet == 0 { buf[pos] = b'0'; pos += 1; }
            else {
                let mut temp = octet;
                let mut digits = [0u8; 3];
                let mut ndigits = 0;
                while temp > 0 { digits[ndigits] = temp % 10; ndigits += 1; temp /= 10; }
                for d in (0..ndigits).rev() { buf[pos] = b'0' + digits[d]; pos += 1; }
            }
        }
        pos
    }

    fn format_ipv6(data: &[u8], buf: &mut [u8]) -> usize {
        let mut pos = 0;
        for i in 0..8 {
            if i > 0 { buf[pos] = b':'; pos += 1; }
            let hi = data[i*2];
            let lo = data[i*2+1];
            let val = ((hi as u16) << 8) | (lo as u16);
            for shift in (0..4).rev() {
                let nibble = ((val >> (shift * 4)) & 0xF) as u8;
                buf[pos] = if nibble < 10 { b'0' + nibble } else { b'a' + (nibble - 10) };
                pos += 1;
            }
        }
        pos
    }

    let counting = dest.is_none();
    let mut total: usize = 0;
    let mut written: usize = 0;
    let mut buf: Option<&mut [u8]> = dest;

    macro_rules! output {
        ($slice:expr) => {{
            let s: &[u8] = $slice;
            if counting {
                total = total.checked_add(s.len()).ok_or(UriError::OutputTooLarge)?;
            } else if let Some(ref mut buf_slice) = buf {
                let new_written = written + s.len();
                if new_written > buf_slice.len() - 1 {
                    return Err(UriError::OutputTooLarge);
                }
                buf_slice[written..new_written].copy_from_slice(s);
                written = new_written;
            }
        }};
    }

    if let Some(scheme) = &uri.scheme { output!(scheme.as_slice()); output!(b":"); }

    let has_host = uri.host_text.is_some() || match &uri.host_data { HostData::None => false, _ => true, };
    if has_host {
        output!(b"://");
        if let Some(user_info) = &uri.user_info { output!(user_info.as_slice()); output!(b"@"); }
        match &uri.host_data {
            HostData::Ip4 { data } => {
                let mut buf_ip = [0u8; 16];
                let n = format_ipv4(data, &mut buf_ip);
                output!(&buf_ip[..n]);
            }
            HostData::Ip6 { data } => {
                output!(b"[");
                let mut buf_ip = [0u8; 41];
                let n = format_ipv6(data, &mut buf_ip);
                output!(&buf_ip[..n]);
                output!(b"]");
            }
            HostData::IpFuture { text } => {
                output!(b"[");
                output!(text.as_slice());
                output!(b"]");
            }
            HostData::RegName { text } => {
                output!(text.as_slice());
            }
            HostData::None => {
                if let Some(host_text) = &uri.host_text { output!(host_text.as_slice()); }
            }
        }
        if let Some(port_text) = &uri.port_text { output!(b":"); output!(port_text.as_slice()); }
    }

    let path_non_empty = uri.path_head.is_some();
    let need_slash = uri.absolute_path || (has_host && path_non_empty);
    if need_slash { output!(b"/"); }
    let mut need_sep = false;
    let mut current: Option<&PathSegment> = uri.path_head.as_deref();
    while let Some(seg) = current {
        if need_sep { output!(b"/"); }
        output!(seg.text.as_slice());
        need_sep = true;
        current = seg.next.as_deref();
    }

    if let Some(query) = &uri.query { output!(b"?"); output!(query.as_slice()); }
    if let Some(fragment) = &uri.fragment { output!(b"#"); output!(fragment.as_slice()); }

    if counting {
        Ok(total)
    } else {
        if let Some(buf) = buf {
            buf[written] = 0;
        }
        Ok(written)
    }
}

pub fn uri_to_string_chars_required(uri: &Uri) -> UriResult<usize> { recompose(uri, None) }

pub fn uri_to_string(uri: &Uri, dest: &mut [u8]) -> UriResult<usize> {
    if dest.is_empty() { return Err(UriError::OutputTooLarge); }
    recompose(uri, Some(dest))
}