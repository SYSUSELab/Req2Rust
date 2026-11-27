pub use crate::*;

// URI normalization (RFC 3986 Section 6)

use crate::types::*;
use crate::error::*;
use crate::memory::*;
use crate::escape::is_unreserved;
use std::ptr::NonNull;

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct NormalizationMask(pub u32);

impl NormalizationMask {
    pub const SCHEME: Self = Self(1 << 0);
    pub const USER_INFO: Self = Self(1 << 1);
    pub const HOST: Self = Self(1 << 2);
    pub const PATH: Self = Self(1 << 3);
    pub const QUERY: Self = Self(1 << 4);
    pub const FRAGMENT: Self = Self(1 << 5);
    pub const PORT: Self = Self(1 << 6);

    pub fn empty() -> Self { Self(0) }
    pub fn is_empty(self) -> bool { self.0 == 0 }
    pub fn contains(self, mask: Self) -> bool { (self.0 & mask.0) != 0 }
}

impl std::ops::BitOr for NormalizationMask {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self::Output { Self(self.0 | rhs.0) }
}
impl std::ops::BitAnd for NormalizationMask {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self::Output { Self(self.0 & rhs.0) }
}
impl std::ops::Not for NormalizationMask {
    type Output = Self;
    fn not(self) -> Self::Output { Self(!self.0) }
}

fn contains_ugly_percent_encoding(s: &[u8]) -> bool {
    let mut i = 0;
    while i < s.len() {
        if s[i] == b'%' && i + 2 < s.len() {
            let c1 = s[i + 1];
            let c2 = s[i + 2];
            let is_hex_digit = |c: u8| (c >= b'0' && c <= b'9') || (c >= b'A' && c <= b'F') || (c >= b'a' && c <= b'f');
            if is_hex_digit(c1) && is_hex_digit(c2) {
                if (c1 >= b'a' && c1 <= b'f') || (c2 >= b'a' && c2 <= b'f') { return true; }
                let left = if c1 >= b'0' && c1 <= b'9' { c1 - b'0' } else if c1 >= b'A' && c1 <= b'F' { c1 - b'A' + 10 } else { c1 - b'a' + 10 };
                let right = if c2 >= b'0' && c2 <= b'9' { c2 - b'0' } else if c2 >= b'A' && c2 <= b'F' { c2 - b'A' + 10 } else { c2 - b'a' + 10 };
                let byte = (left << 4) | right;
                if is_unreserved(byte) { return true; }
                i += 3;
            } else { i += 1; }
        } else { i += 1; }
    }
    false
}

fn fix_percent_encoding(buf: &mut [u8]) -> usize {
    if buf.is_empty() { return 0; }
    let mut i = 0;
    let mut write = 0;
    let len = buf.len();
    while i < len {
        if buf[i] == b'%' && i + 2 < len {
            let hex1 = buf[i + 1];
            let hex2 = buf[i + 2];
            let is_hex1 = (hex1 >= b'0' && hex1 <= b'9') || (hex1 >= b'A' && hex1 <= b'F') || (hex1 >= b'a' && hex1 <= b'f');
            let is_hex2 = (hex2 >= b'0' && hex2 <= b'9') || (hex2 >= b'A' && hex2 <= b'F') || (hex2 >= b'a' && hex2 <= b'f');
            if is_hex1 && is_hex2 {
                let left = if hex1 >= b'0' && hex1 <= b'9' { hex1 - b'0' } else if hex1 >= b'A' && hex1 <= b'F' { hex1 - b'A' + 10 } else { hex1 - b'a' + 10 };
                let right = if hex2 >= b'0' && hex2 <= b'9' { hex2 - b'0' } else if hex2 >= b'A' && hex2 <= b'F' { hex2 - b'A' + 10 } else { hex2 - b'a' + 10 };
                let byte = (left << 4) | right;
                if is_unreserved(byte) {
                    buf[write] = byte;
                    write += 1;
                    i += 3;
                } else {
                    buf[write] = b'%';
                    buf[write + 1] = if hex1 >= b'a' && hex1 <= b'f' { hex1 - 32 } else { hex1 };
                    buf[write + 2] = if hex2 >= b'a' && hex2 <= b'f' { hex2 - 32 } else { hex2 };
                    write += 3;
                    i += 3;
                }
            } else {
                buf[write] = buf[i];
                write += 1;
                i += 1;
            }
        } else {
            buf[write] = buf[i];
            write += 1;
            i += 1;
        }
    }
    write
}

fn to_lowercase_in_place(buf: &mut [u8]) {
    for b in buf.iter_mut() {
        if *b >= b'A' && *b <= b'Z' { *b += 32; }
    }
}

fn to_lowercase_except_percent(buf: &mut [u8]) {
    let mut i = 0;
    while i < buf.len() {
        if buf[i] == b'%' {
            if i + 2 < buf.len() { i += 3; continue; }
            else { i += 1; continue; }
        }
        if buf[i] >= b'A' && buf[i] <= b'Z' { buf[i] += 32; }
        i += 1;
    }
}

pub fn normalize_mask_required(uri: &Uri) -> NormalizationMask {
    let mut mask = NormalizationMask::empty();
    if let Some(scheme) = &uri.scheme {
        let slice = scheme.as_slice();
        if slice.iter().any(|&c| c >= b'A' && c <= b'Z') { mask = mask | NormalizationMask::SCHEME; }
    }
    if let Some(user_info) = &uri.user_info {
        let slice = user_info.as_slice();
        if contains_ugly_percent_encoding(slice) { mask = mask | NormalizationMask::USER_INFO; }
    }
    match &uri.host_data {
        HostData::None | HostData::Ip4 { .. } => {}
        _ => {
            let host_slice = match &uri.host_data {
                HostData::Ip6 { .. } | HostData::RegName { .. } => {
                    uri.host_text.as_ref().map(|tr| tr.as_slice())
                }
                HostData::IpFuture { text } => Some(text.as_slice()),
                _ => None,
            };
            if let Some(slice) = host_slice {
                if slice.iter().any(|&c| c >= b'A' && c <= b'Z') || contains_ugly_percent_encoding(slice) {
                    mask = mask | NormalizationMask::HOST;
                }
            }
        }
    }
    let mut current: Option<&PathSegment> = uri.path_head.as_deref();
    while let Some(seg) = current {
        let seg_slice = seg.text.as_slice();
        if seg_slice == b"." || seg_slice == b".." || contains_ugly_percent_encoding(seg_slice) {
            mask = mask | NormalizationMask::PATH;
            break;
        }
        current = seg.next.as_deref();
    }
    if let Some(query) = &uri.query {
        let slice = query.as_slice();
        if contains_ugly_percent_encoding(slice) { mask = mask | NormalizationMask::QUERY; }
    }
    if let Some(fragment) = &uri.fragment {
        let slice = fragment.as_slice();
        if contains_ugly_percent_encoding(slice) { mask = mask | NormalizationMask::FRAGMENT; }
    }
    if let Some(port) = &uri.port_text {
        let slice = port.as_slice();
        if slice.len() > 1 && slice[0] == b'0' { mask = mask | NormalizationMask::PORT; }
    }
    mask
}

fn has_host(uri: &Uri) -> bool {
    uri.host_text.as_ref().map_or(false, |t| !t.first.is_null())
}

fn free_old_path_texts(old_head: Option<&PathSegment>, new_text_allocs: &[&*mut u8], memory: &mut dyn UriMemoryManager) {
    let mut current = old_head;
    while let Some(seg) = current {
        if !seg.text.first.is_null() {
            // free if not in new allocations
            let addr = seg.text.first as *mut u8;
            if !new_text_allocs.iter().any(|&&p| p == addr) {
                free_text_range_val(memory, TextRange { first: addr as *const u8, after_last: std::ptr::null() });
            }
        }
        current = seg.next.as_deref();
    }
}

fn remove_dot_segments_ex(
    path_head: &mut Option<Box<PathSegment>>,
    relative: bool,
    has_host: bool,
    absolute_path: bool,
) -> UriResult<()> {
    let old_head = path_head.take();
    if old_head.is_none() { return Ok(()); }

    let mut segments: Vec<PathSegment> = Vec::new();
    let mut current = old_head;
    while let Some(mut seg) = current {
        let next = seg.next.take();
        segments.push(*seg);
        current = next;
    }

    let mut output: Vec<TextRange> = Vec::new();
    let n = segments.len();
    for i in 0..n {
        let seg = &segments[i];
        let seg_slice = seg.text.as_slice();
        if seg_slice == b"." {
            let mut remove = true;
            if i == 0 {
                if i + 1 < n {
                    let next_seg = &segments[i+1];
                    let next_len = next_seg.text.len();
                    if next_len == 0 {
                        if !has_host { remove = false; }
                    } else if relative {
                        let first_byte = next_seg.text.as_slice().first().copied().unwrap_or(0);
                        if first_byte == b':' { remove = false; }
                    }
                }
            }
            if remove { continue; } else { output.push(seg.text); }
        } else if seg_slice == b".." {
            if relative && (output.is_empty() || output.last().map_or(false, |last| {
                last.as_slice() == b".."
            })) {
                let empty_seg = TextRange { first: std::ptr::null(), after_last: std::ptr::null() };
                output.push(empty_seg);
            } else if !output.is_empty() && !(output.len() == 1 && output[0].len() == 0) {
                output.pop();
            }
        } else {
            output.push(seg.text);
        }
    }

    if !has_host && !absolute_path && output.is_empty() {
        let empty_seg = TextRange { first: std::ptr::null(), after_last: std::ptr::null() };
        output.push(empty_seg);
    }

    let mut builder = PathListBuilder::new();
    for tr in output {
        let node = Box::new(PathSegment { text: tr, next: None });
        builder.push(node);
    }

    *path_head = builder.into_head();
    Ok(())
}

pub fn normalize_uri(uri: &mut Uri, mask: NormalizationMask, memory: Option<&mut dyn UriMemoryManager>) -> UriResult<()> {
    use std::ptr;

    if mask.is_empty() { return Ok(()); }

    let memory: &mut dyn UriMemoryManager = match memory {
        Some(m) => m,
        None => crate::memory::default_memory_manager(),
    };

    const SCHEME: u32 = 1 << 0;
    const USER_INFO: u32 = 1 << 1;
    const HOST: u32 = 1 << 2;
    const PATH: u32 = 1 << 3;
    const QUERY: u32 = 1 << 4;
    const FRAGMENT: u32 = 1 << 5;
    const PORT: u32 = 1 << 6;

    let mut new_text_allocs: Vec<*mut u8> = Vec::new();

    let mut revert_mask: u32 = 0;
    let orig_scheme = uri.scheme;
    let orig_user_info = uri.user_info;
    let orig_host_text = uri.host_text;
    let orig_host_data = uri.host_data.clone();
    let orig_port_text = uri.port_text;
    let orig_query = uri.query;
    let orig_fragment = uri.fragment;
    let orig_path_head = uri.path_head.as_deref().map(|p| {
        // clone first segment to keep old values
        PathSegment { text: p.text, next: None }
    });
    let orig_path_head_box = uri.path_head.take();

    macro_rules! cleanup_and_return {
        ($error:expr) => {{
            for ptr in new_text_allocs.drain(..) {
                if !ptr.is_null() { free_text_range_val(memory, TextRange { first: ptr as *const u8, after_last: std::ptr::null() }); }
            }
            if (revert_mask & SCHEME) != 0 { uri.scheme = orig_scheme; }
            if (revert_mask & USER_INFO) != 0 { uri.user_info = orig_user_info; }
            if (revert_mask & HOST) != 0 {
                uri.host_text = orig_host_text;
                uri.host_data = orig_host_data;
            }
            if (revert_mask & PORT) != 0 { uri.port_text = orig_port_text; }
            if (revert_mask & QUERY) != 0 { uri.query = orig_query; }
            if (revert_mask & FRAGMENT) != 0 { uri.fragment = orig_fragment; }
            if (revert_mask & PATH) != 0 {
                uri.path_head = orig_path_head_box;
                // Note: path_tail may be lost, but will be recomputed if needed
            }
            return Err($error);
        }}
    }

    // Scheme
    if mask.contains(NormalizationMask::SCHEME) {
        if let Some(ref mut scheme) = uri.scheme {
            let len = scheme.len();
            if len > 0 {
                if uri.owner == Ownership::Owned {
                    to_lowercase_in_place(scheme.as_mut_slice());
                } else {
                    let tr = match alloc_text_range(memory, scheme.as_slice()) {
                        Ok(tr) => tr,
                        Err(e) => cleanup_and_return!(e),
                    };
                    let mut tr_mut = tr;
                    to_lowercase_in_place(tr_mut.as_mut_slice());
                    scheme.first = tr_mut.first;
                    scheme.after_last = tr_mut.after_last;
                    new_text_allocs.push(tr_mut.first as *mut u8);
                    revert_mask |= SCHEME;
                }
            }
        }
    }

    // Host
    if mask.contains(NormalizationMask::HOST) {
        if let Some(ref mut host_text) = uri.host_text {
            let mut host_len = host_text.len();
            if host_len > 0 {
                if uri.owner == Ownership::Owned {
                    let new_len;
                    {
                        let buf = host_text.as_mut_slice();
                        new_len = fix_percent_encoding(buf);
                    }
                    host_text.truncate(new_len);
                    {
                        let buf = host_text.as_mut_slice();
                        to_lowercase_except_percent(&mut buf[..new_len]);
                    }
                } else {
                    let tr = match alloc_text_range(memory, host_text.as_slice()) {
                        Ok(tr) => tr,
                        Err(e) => cleanup_and_return!(e),
                    };
                    let dest = tr.as_slice();
                    let mut tr_mut = tr;
                    let dest_mut = tr_mut.as_mut_slice();
                    let new_len = fix_percent_encoding(dest_mut);
                    to_lowercase_except_percent(&mut dest_mut[..new_len]);
                    host_text.first = tr_mut.first;
                    host_text.truncate(new_len);
                    new_text_allocs.push(tr_mut.first as *mut u8);
                    revert_mask |= HOST;
                }
                match &mut uri.host_data {
                    HostData::IpFuture { ref mut text } => *text = *host_text,
                    HostData::RegName { ref mut text } => *text = *host_text,
                    _ => {}
                }
            }
        }
    }

    // Port
    if mask.contains(NormalizationMask::PORT) {
        if let Some(ref mut port) = uri.port_text {
            let port_len = port.len();
            if port_len > 1 {
                let port_slice = port.as_slice();
                let first_byte = port_slice[0];
                if first_byte == b'0' {
                    let mut non_zero_offset = port_len;
                    let port_slice = port.as_slice();
                    for (i, &b) in port_slice.iter().enumerate() {
                        if b != b'0' { non_zero_offset = i; break; }
                    }
                    if non_zero_offset == port_len { non_zero_offset = port_len - 1; }
                    let new_len = port_len - non_zero_offset;
                    if uri.owner == Ownership::Owned {
                        let new_len;
                        {
                            let buf = port.as_mut_slice();
                            buf.copy_within(non_zero_offset.., 0);
                            new_len = port_len - non_zero_offset;
                        }
                        port.truncate(new_len);
                    } else {
                        port.offset_first(non_zero_offset as isize);
                    }
                }
            }
        }
    }

    // UserInfo
    if mask.contains(NormalizationMask::USER_INFO) {
        if let Some(ref mut ui) = uri.user_info {
            let len = ui.len();
            if len > 0 {
                if uri.owner == Ownership::Owned {
                    let new_len;
                    {
                        let buf = ui.as_mut_slice();
                        new_len = fix_percent_encoding(buf);
                    }
                    ui.truncate(new_len);
                } else {
                    let tr = match alloc_text_range(memory, ui.as_slice()) {
                        Ok(tr) => tr,
                        Err(e) => cleanup_and_return!(e),
                    };
                    let mut tr_mut = tr;
                    let dest = tr_mut.as_mut_slice();
                    let new_len = fix_percent_encoding(dest);
                    ui.first = tr_mut.first;
                    ui.truncate(new_len);
                    new_text_allocs.push(tr_mut.first as *mut u8);
                    revert_mask |= USER_INFO;
                }
            }
        }
    }

    // Path
    if mask.contains(NormalizationMask::PATH) {
        let relative = uri.scheme.is_none() && !uri.absolute_path;
        revert_mask |= PATH;

        // 8a: normalize percent encoding in each segment
        {
            let mut current = &mut uri.path_head;
            while let Some(ref mut seg) = *current {
                if !seg.text.is_empty() {
                    let len = seg.text.len();
                    if uri.owner == Ownership::Owned {
                        let new_len;
                        {
                            let buf = seg.text.as_mut_slice();
                            new_len = fix_percent_encoding(buf);
                        }
                        seg.text.truncate(new_len);
                    } else {
                        let mut tr = match alloc_text_range(memory, seg.text.as_slice()) {
                            Ok(tr) => tr,
                            Err(e) => cleanup_and_return!(e),
                        };
                        let dest = tr.as_mut_slice();
                        let new_len = fix_percent_encoding(dest);
                        seg.text.first = tr.first;
                        seg.text.truncate(new_len);
                        new_text_allocs.push(tr.first as *mut u8);
                    }
                }
                current = &mut seg.next;
            }
        }

        // 8b: remove dot segments
        let host_present = has_host(uri);
        let abs_path = uri.absolute_path;
        match remove_dot_segments_ex(&mut uri.path_head, relative, host_present, abs_path) {
            Ok(()) => {
                // Free old path texts that are not in new_text_allocs
                if let Some(old_head) = orig_path_head.as_ref() {
                    let mut cur: Option<&PathSegment> = Some(old_head);
                    while let Some(seg) = cur {
                        if !seg.text.first.is_null() {
                            let addr = seg.text.first as *mut u8;
                            if !new_text_allocs.iter().any(|&p| p == addr) {
                                free_text_range_val(memory, TextRange { first: addr as *const u8, after_last: std::ptr::null() });
                            }
                        }
                        cur = seg.next.as_deref();
                    }
                }
                revert_mask &= !PATH;
            }
            Err(e) => { cleanup_and_return!(e); }
        }
    }

    // Query
    if mask.contains(NormalizationMask::QUERY) {
        if let Some(ref mut q) = uri.query {
            let len = q.len();
            if len > 0 {
                if uri.owner == Ownership::Owned {
                    let new_len;
                    {
                        let buf = q.as_mut_slice();
                        new_len = fix_percent_encoding(buf);
                    }
                    q.truncate(new_len);
                } else {
                    let tr = match alloc_text_range(memory, q.as_slice()) {
                        Ok(tr) => tr,
                        Err(e) => cleanup_and_return!(e),
                    };
                    let mut tr_mut = tr;
                    let dest = tr_mut.as_mut_slice();
                    let new_len = fix_percent_encoding(dest);
                    q.first = tr_mut.first;
                    q.truncate(new_len);
                    new_text_allocs.push(tr_mut.first as *mut u8);
                    revert_mask |= QUERY;
                }
            }
        }
    }

    // Fragment
    if mask.contains(NormalizationMask::FRAGMENT) {
        if let Some(ref mut f) = uri.fragment {
            let len = f.len();
            if len > 0 {
                if uri.owner == Ownership::Owned {
                    let new_len;
                    {
                        let buf = f.as_mut_slice();
                        new_len = fix_percent_encoding(buf);
                    }
                    f.truncate(new_len);
                } else {
                    let tr = match alloc_text_range(memory, f.as_slice()) {
                        Ok(tr) => tr,
                        Err(e) => cleanup_and_return!(e),
                    };
                    let mut tr_mut = tr;
                    let dest = tr_mut.as_mut_slice();
                    let new_len = fix_percent_encoding(dest);
                    f.first = tr_mut.first;
                    f.truncate(new_len);
                    new_text_allocs.push(tr_mut.first as *mut u8);
                    revert_mask |= FRAGMENT;
                }
            }
        }
    }

    // make_owner if necessary
    if uri.owner == Ownership::Borrowed {
        macro_rules! ensure_owned {
            ($field:ident, $revert_const:ident) => {
                if let Some(ref mut tr) = uri.$field {
                    if tr.len() > 0 && !new_text_allocs.iter().any(|&p| p == tr.first as *mut u8) {
                        let new_tr = match alloc_text_range(memory, tr.as_slice()) {
                            Ok(t) => t,
                            Err(e) => cleanup_and_return!(e),
                        };
                        tr.first = new_tr.first;
                        tr.after_last = new_tr.after_last;
                        new_text_allocs.push(new_tr.first as *mut u8);
                        revert_mask |= $revert_const;
                    }
                }
            };
        }
        ensure_owned!(scheme, SCHEME);
        ensure_owned!(user_info, USER_INFO);
        ensure_owned!(host_text, HOST);
        ensure_owned!(port_text, PORT);
        ensure_owned!(query, QUERY);
        ensure_owned!(fragment, FRAGMENT);

        // Path segments
        {
            let mut cur: Option<&mut PathSegment> = uri.path_head.as_deref_mut();
            while let Some(seg) = cur {
                if seg.text.len() > 0 && !new_text_allocs.iter().any(|&p| p == seg.text.first as *mut u8) {
                    let new_tr = match alloc_text_range(memory, seg.text.as_slice()) {
                        Ok(t) => t,
                        Err(e) => cleanup_and_return!(e),
                    };
                    seg.text.first = new_tr.first;
                    seg.text.after_last = new_tr.after_last;
                    new_text_allocs.push(new_tr.first as *mut u8);
                    revert_mask |= PATH;
                }
                cur = seg.next.as_deref_mut();
            }
        }
    }

    // Free old path_head if still present (only if not reverted)
    uri.path_head = orig_path_head_box; // discard, since we already updated
    uri.owner = Ownership::Owned;
    Ok(())
}
