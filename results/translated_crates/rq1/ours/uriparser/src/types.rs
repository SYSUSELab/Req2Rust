pub use crate::*;

use std::ptr::NonNull;
use std::alloc::Layout;
use crate::memory::default_memory_manager;
use crate::memory::alloc_text_range;

pub struct Uri {
    pub scheme: Option<TextRange>,
    pub user_info: Option<TextRange>,
    pub host_text: Option<TextRange>,
    pub host_data: HostData,
    pub port_text: Option<TextRange>,
    pub path_head: Option<Box<PathSegment>>,
    pub path_tail: Option<NonNull<PathSegment>>,
    pub query: Option<TextRange>,
    pub fragment: Option<TextRange>,
    pub absolute_path: bool,
    pub owner: Ownership,
}

impl Uri {
    pub fn is_owner(&self) -> bool {
        self.owner == Ownership::Owned
    }

    pub(crate) fn free_text_range_mm(range: &mut Option<TextRange>, memory: &mut dyn UriMemoryManager) {
        crate::memory::free_text_range(memory, range);
    }

    fn free_uri_members_internal(&mut self, memory: &mut dyn UriMemoryManager) {
        let is_owned = self.owner == Ownership::Owned;

        if is_owned {
            Uri::free_text_range_mm(&mut self.scheme, memory);
            Uri::free_text_range_mm(&mut self.user_info, memory);
            Uri::free_text_range_mm(&mut self.host_text, memory);
            Uri::free_text_range_mm(&mut self.port_text, memory);
            Uri::free_text_range_mm(&mut self.query, memory);
            Uri::free_text_range_mm(&mut self.fragment, memory);
        }

        self.host_data = HostData::None;

        free_path_list(&mut self.path_head, memory, is_owned);
        self.path_tail = None;
    }

    pub fn free_uri_members_mm(&mut self, memory: &mut dyn UriMemoryManager) {
        self.free_uri_members_internal(memory);
        self.owner = Ownership::Borrowed;
    }
}

impl Drop for Uri {
    fn drop(&mut self) {
        self.free_uri_members_internal(default_memory_manager());
    }
}

#[derive(Debug, Clone, Copy)]
pub struct TextRange {
    pub first: *const u8,
    pub after_last: *const u8,
}

impl TextRange {
    pub fn len(&self) -> usize {
        if self.first.is_null() || self.after_last.is_null() {
            0
        } else {
            (self.after_last as usize).wrapping_sub(self.first as usize)
        }
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn as_slice(&self) -> &[u8] {
        if self.first.is_null() || (self.after_last as usize) < (self.first as usize) {
            &[]
        } else {
            unsafe { std::slice::from_raw_parts(self.first, self.len()) }
        }
    }

    pub fn from_indices(slice: &[u8], start: usize, end: usize) -> TextRange {
        debug_assert!(end >= start);
        debug_assert!(end <= slice.len());
        let first = slice[start..].as_ptr();
        let after_last = if end <= slice.len() { slice[end..].as_ptr() } else { std::ptr::null() };
        TextRange { first, after_last }
    }

    pub fn as_mut_slice(&mut self) -> &mut [u8] {
        if self.first.is_null() || self.after_last.is_null() || (self.after_last as usize) < (self.first as usize) {
            &mut []
        } else {
            unsafe { std::slice::from_raw_parts_mut(self.first as *mut u8, self.len()) }
        }
    }

    pub fn truncate(&mut self, new_len: usize) {
        debug_assert!(new_len <= self.len());
        if self.first.is_null() {
            return;
        }
        let new_after = unsafe { (self.first as *mut u8).add(new_len) as *const u8 };
        self.after_last = new_after;
    }

    pub fn offset_first(&mut self, offset: isize) {
        if self.first.is_null() { return; }
        self.first = unsafe { (self.first as *mut u8).offset(offset) as *const u8 };
    }
}

pub struct PathSegment {
    pub text: TextRange,
    pub next: Option<Box<PathSegment>>,
}

pub struct PathListBuilder {
    pub head: Option<Box<PathSegment>>,
    pub tail: Option<NonNull<PathSegment>>,
}

impl PathListBuilder {
    pub fn new() -> Self {
        PathListBuilder {
            head: None,
            tail: None,
        }
    }

    pub fn push(&mut self, node: Box<PathSegment>) {
        let raw_ptr = Box::into_raw(node);
        let node_nonnull = NonNull::new(raw_ptr).expect("non-null");
        if let Some(mut tail_ptr) = self.tail {
            unsafe { tail_ptr.as_mut().next = Some(Box::from_raw(raw_ptr)); }
        } else {
            self.head = Some(unsafe { Box::from_raw(raw_ptr) });
        }
        self.tail = Some(node_nonnull);
    }

    pub fn into_parts(self) -> (Option<Box<PathSegment>>, Option<NonNull<PathSegment>>) {
        (self.head, self.tail)
    }

    pub fn into_head(self) -> Option<Box<PathSegment>> {
        self.head
    }
}

pub struct QueryList {
    pub key: Vec<u8>,
    pub value: Option<Vec<u8>>,
    pub next: Option<Box<QueryList>>,
}

#[derive(Debug, Clone, Copy)]
pub enum HostData {
    None,
    Ip4 { data: [u8; 4] },
    Ip6 { data: [u8; 16] },
    IpFuture { text: TextRange },
    RegName { text: TextRange },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ownership {
    Borrowed,
    Owned,
}

pub(crate) fn copy_text_range(src: Option<&TextRange>, memory: &mut dyn UriMemoryManager) -> Result<Option<TextRange>, UriError> {
    let src_range = match src {
        Some(r) => r,
        None => return Ok(None),
    };
    if src_range.first.is_null() {
        return Ok(None);
    }
    let len = src_range.len();
    let src_slice = if len > 0 { src_range.as_slice() } else { &[] };
    let tr = alloc_text_range(memory, src_slice)?;
    if len == 0 {
        // alloc_text_range for empty slices gives a valid buffer, but after_last must point to the allocated byte
        // (after_last is set correctly by alloc_text_range)
        Ok(Some(tr))
    } else {
        Ok(Some(tr))
    }
}

pub(crate) fn free_path_list(head: &mut Option<Box<PathSegment>>, memory: &mut dyn UriMemoryManager, is_owned: bool) {
    let mut current = head.take();
    while let Some(mut node) = current {
        if is_owned {
            crate::memory::free_text_range_val(memory, node.text);
        }
        current = node.next.take();
    }
}

fn cleanup_copy_uri_mm(
    dest: &mut Uri,
    mask: u32,
    manager: &mut dyn UriMemoryManager,
) {
    const BM_SCHEME: u32 = 1 << 0;
    const BM_USER_INFO: u32 = 1 << 1;
    const BM_HOST_TEXT: u32 = 1 << 2;
    const BM_PORT: u32 = 1 << 3;
    const BM_PATH: u32 = 1 << 4;
    const BM_QUERY: u32 = 1 << 5;
    const BM_FRAGMENT: u32 = 1 << 6;

    if (mask & BM_PATH) != 0 {
        free_path_list(&mut dest.path_head, manager, true);
        dest.path_tail = None;
    }
    if (mask & BM_SCHEME) != 0 { Uri::free_text_range_mm(&mut dest.scheme, manager); }
    if (mask & BM_USER_INFO) != 0 { Uri::free_text_range_mm(&mut dest.user_info, manager); }
    if (mask & BM_HOST_TEXT) != 0 { Uri::free_text_range_mm(&mut dest.host_text, manager); }
    if (mask & BM_PORT) != 0 { Uri::free_text_range_mm(&mut dest.port_text, manager); }
    if (mask & BM_QUERY) != 0 { Uri::free_text_range_mm(&mut dest.query, manager); }
    if (mask & BM_FRAGMENT) != 0 { Uri::free_text_range_mm(&mut dest.fragment, manager); }
    dest.owner = Ownership::Borrowed;
}

pub fn copy_uri_mm(source: &Uri, memory: Option<&mut dyn UriMemoryManager>) -> Result<Uri, UriError> {
    let manager: &mut dyn UriMemoryManager = match memory {
        Some(m) => m,
        None => default_memory_manager(),
    };

    let mut dest = Uri {
        scheme: None,
        user_info: None,
        host_text: None,
        host_data: HostData::None,
        port_text: None,
        path_head: None,
        path_tail: None,
        query: None,
        fragment: None,
        absolute_path: source.absolute_path,
        owner: Ownership::Owned,
    };

    let mut mask: u32 = 0;
    const BM_SCHEME: u32 = 1 << 0;
    const BM_USER_INFO: u32 = 1 << 1;
    const BM_HOST_TEXT: u32 = 1 << 2;
    const BM_PORT: u32 = 1 << 3;
    const BM_PATH: u32 = 1 << 4;
    const BM_QUERY: u32 = 1 << 5;
    const BM_FRAGMENT: u32 = 1 << 6;

    // scheme
    match copy_text_range(source.scheme.as_ref(), manager) {
        Ok(opt) => { dest.scheme = opt; mask |= BM_SCHEME; }
        Err(e) => { cleanup_copy_uri_mm(&mut dest, mask, manager); return Err(e); }
    }
    // user_info
    match copy_text_range(source.user_info.as_ref(), manager) {
        Ok(opt) => { dest.user_info = opt; mask |= BM_USER_INFO; }
        Err(e) => { cleanup_copy_uri_mm(&mut dest, mask, manager); return Err(e); }
    }
    // host_text
    match copy_text_range(source.host_text.as_ref(), manager) {
        Ok(opt) => { dest.host_text = opt; mask |= BM_HOST_TEXT; }
        Err(e) => { cleanup_copy_uri_mm(&mut dest, mask, manager); return Err(e); }
    }

    // Fix up host_data pointers if they point into host_text.
    if let Some(ref host_text_src) = source.host_text {
        let host_first = host_text_src.first;
        let new_host = dest.host_text.as_ref().unwrap();
        let new_host_first = new_host.first;
        match &source.host_data {
            HostData::IpFuture { text } => {
                let offset_first = unsafe { text.first.offset_from(host_first) };
                let offset_after = unsafe { text.after_last.offset_from(host_first) };
                let new_first = unsafe { new_host_first.offset(offset_first) };
                let new_after = unsafe { new_host_first.offset(offset_after) };
                dest.host_data = HostData::IpFuture { text: TextRange { first: new_first, after_last: new_after } };
            }
            HostData::RegName { text } => {
                let offset_first = unsafe { text.first.offset_from(host_first) };
                let offset_after = unsafe { text.after_last.offset_from(host_first) };
                let new_first = unsafe { new_host_first.offset(offset_first) };
                let new_after = unsafe { new_host_first.offset(offset_after) };
                dest.host_data = HostData::RegName { text: TextRange { first: new_first, after_last: new_after } };
            }
            HostData::Ip4 { data } => { dest.host_data = HostData::Ip4 { data: *data }; }
            HostData::Ip6 { data } => { dest.host_data = HostData::Ip6 { data: *data }; }
            HostData::None => { dest.host_data = HostData::None; }
        }
    } else {
        dest.host_data = match source.host_data {
            HostData::Ip4 { data } => HostData::Ip4 { data },
            HostData::Ip6 { data } => HostData::Ip6 { data },
            _ => HostData::None,
        };
    }

    // port_text
    match copy_text_range(source.port_text.as_ref(), manager) {
        Ok(opt) => { dest.port_text = opt; mask |= BM_PORT; }
        Err(e) => { cleanup_copy_uri_mm(&mut dest, mask, manager); return Err(e); }
    }

    // Copy path list.
    {
        let mut builder = PathListBuilder::new();
        let mut source_node: Option<&PathSegment> = source.path_head.as_deref();
        loop {
            let src_seg = match source_node {
                None => break,
                Some(seg) => seg,
            };
            let text = match copy_text_range(Some(&src_seg.text), manager) {
                Ok(t) => t,
                Err(e) => {
                    free_path_list(&mut builder.head, manager, true);
                    cleanup_copy_uri_mm(&mut dest, mask, manager);
                    return Err(e);
                }
            };
            let new_node = Box::new(PathSegment {
                text: text.unwrap_or(TextRange { first: std::ptr::null(), after_last: std::ptr::null() }),
                next: None,
            });
            builder.push(new_node);
            source_node = src_seg.next.as_deref();
        }
        let (head, tail_opt) = builder.into_parts();
        dest.path_head = head;
        dest.path_tail = tail_opt;
    }

    // query
    match copy_text_range(source.query.as_ref(), manager) {
        Ok(opt) => { dest.query = opt; mask |= BM_QUERY; }
        Err(e) => { cleanup_copy_uri_mm(&mut dest, mask, manager); return Err(e); }
    }
    // fragment
    match copy_text_range(source.fragment.as_ref(), manager) {
        Ok(opt) => { dest.fragment = opt; mask |= BM_FRAGMENT; }
        Err(e) => { cleanup_copy_uri_mm(&mut dest, mask, manager); return Err(e); }
    }

    Ok(dest)
}
