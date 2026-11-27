pub use crate::*;

use crate::types::*;
use crate::error::*;
use crate::memory::*;
use crate::compare::*;
use std::ptr::NonNull;

impl crate::types::Uri {
    fn make_owner(&mut self, memory: &mut dyn crate::memory::UriMemoryManager) -> crate::error::UriResult<()> {
        use crate::types::TextRange;
        use crate::error::UriError;
        use crate::memory::UriMemoryManager;

        if self.owner == crate::types::Ownership::Owned { return Ok(()); }

        fn alloc_copy_range(range: &TextRange, memory: &mut dyn UriMemoryManager) -> Result<Option<TextRange>, UriError> {
            if range.first.is_null() || range.after_last.is_null() {
                return Ok(None);
            }
            if range.len() == 0 {
                return Ok(None);
            }
            let new_range = alloc_text_range(memory, range.as_slice())?;
            Ok(Some(new_range))
        }

        let mut allocated: Vec<TextRange> = Vec::new();
        fn cleanup(memory: &mut dyn crate::memory::UriMemoryManager, allocated: &mut Vec<TextRange>) {
            for tr in allocated.drain(..) { crate::memory::free_text_range_val(memory, tr); }
        }

        let new_scheme = match &self.scheme {
            Some(r) => match alloc_copy_range(r, memory) {
                Err(e) => { cleanup(memory, &mut allocated); return Err(e); }
                Ok(Some(tr)) => { allocated.push(tr); Some(tr) }
                Ok(None) => None,
            }
            None => None,
        };
        let new_user_info = match &self.user_info {
            Some(r) => match alloc_copy_range(r, memory) {
                Err(e) => { cleanup(memory, &mut allocated); return Err(e); }
                Ok(Some(tr)) => { allocated.push(tr); Some(tr) }
                Ok(None) => None,
            }
            None => None,
        };
        let new_host_text = match &self.host_text {
            Some(r) => match alloc_copy_range(r, memory) {
                Err(e) => { cleanup(memory, &mut allocated); return Err(e); }
                Ok(Some(tr)) => { allocated.push(tr); Some(tr) }
                Ok(None) => None,
            }
            None => None,
        };
        let new_port_text = match &self.port_text {
            Some(r) => match alloc_copy_range(r, memory) {
                Err(e) => { cleanup(memory, &mut allocated); return Err(e); }
                Ok(Some(tr)) => { allocated.push(tr); Some(tr) }
                Ok(None) => None,
            }
            None => None,
        };
        let new_query = match &self.query {
            Some(r) => match alloc_copy_range(r, memory) {
                Err(e) => { cleanup(memory, &mut allocated); return Err(e); }
                Ok(Some(tr)) => { allocated.push(tr); Some(tr) }
                Ok(None) => None,
            }
            None => None,
        };
        let new_fragment = match &self.fragment {
            Some(r) => match alloc_copy_range(r, memory) {
                Err(e) => { cleanup(memory, &mut allocated); return Err(e); }
                Ok(Some(tr)) => { allocated.push(tr); Some(tr) }
                Ok(None) => None,
            }
            None => None,
        };

        struct PathTextUpdate {
            node: NonNull<PathSegment>,
            new_text: Option<TextRange>,
        }
        let mut path_updates: Vec<PathTextUpdate> = Vec::new();
        let mut current: Option<&mut PathSegment> = self.path_head.as_deref_mut();
        while let Some(seg) = current {
            let update = if !seg.text.first.is_null() && !seg.text.after_last.is_null() {
                if seg.text.len() > 0 {
                    match alloc_text_range(memory, seg.text.as_slice()) {
                        Ok(new_tr) => {
                            allocated.push(new_tr);
                            Some(new_tr)
                        }
                        Err(e) => { cleanup(memory, &mut allocated); return Err(e); }
                    }
                } else { None }
            } else { None };
            let seg_ptr = seg as *mut PathSegment;
            let node_ptr = NonNull::new(seg_ptr).expect("non-null segment");
            let next: Option<&mut PathSegment> = seg.next.as_deref_mut();
            path_updates.push(PathTextUpdate { node: node_ptr, new_text: update });
            current = next;
        }

        if let Some(tr) = new_scheme { self.scheme = Some(tr); }
        if let Some(tr) = new_user_info { self.user_info = Some(tr); }
        if let Some(tr) = new_host_text { self.host_text = Some(tr); }
        if let Some(tr) = new_port_text { self.port_text = Some(tr); }
        if let Some(tr) = new_query { self.query = Some(tr); }
        if let Some(tr) = new_fragment { self.fragment = Some(tr); }

        for pu in &mut path_updates {
            if let Some(new_tr) = pu.new_text {
                unsafe { pu.node.as_mut().text = new_tr; }
            }
        }

        match &mut self.host_data {
            crate::types::HostData::IpFuture { text } | crate::types::HostData::RegName { text } => {
                if let Some(ref ht) = self.host_text { text.first = ht.first; text.after_last = ht.after_last; }
                else { text.first = std::ptr::null(); text.after_last = std::ptr::null(); }
            }
            _ => {}
        }

        self.owner = crate::types::Ownership::Owned;
        allocated.clear();
        path_updates.clear();
        Ok(())
    }
}

impl Uri {
    fn set_text_component(&mut self, memory: &mut dyn UriMemoryManager, target: &mut Option<TextRange>, text: Option<&[u8]>) -> UriResult<()> {
        match text {
            None => {
                if self.owner == Ownership::Owned {
                    free_text_range(memory, target);
                } else {
                    *target = None;
                }
                Ok(())
            }
            Some(s) => {
                if self.owner == Ownership::Borrowed { self.make_owner(memory)?; }
                free_text_range(memory, target);
                *target = Some(alloc_text_range(memory, s)?);
                Ok(())
            }
        }
    }
}

impl crate::types::Uri {
    fn clear_path(&mut self, memory: &mut dyn crate::memory::UriMemoryManager) {
        let mut current = self.path_head.take();
        while let Some(mut seg) = current {
            let next = seg.next.take();
            if self.owner == Ownership::Owned {
                crate::memory::free_text_range_val(memory, seg.text);
            }
            current = next;
        }
        self.path_tail = None;
    }
}

impl crate::types::Uri {
    pub fn set_scheme(&mut self, memory: &mut dyn UriMemoryManager, text: Option<&[u8]>) -> UriResult<()> {
        if let Some(t) = text { if !crate::compare::is_well_formed_scheme(t) { return Err(UriError::Syntax); } }
        let mut target = self.scheme;
        let result = self.set_text_component(memory, &mut target, text);
        self.scheme = target;
        result
    }
}

impl Uri {
    pub fn set_user_info(&mut self, memory: &mut dyn UriMemoryManager, text: Option<&[u8]>) -> UriResult<()> {
        if let Some(t) = text { if !self.host_text.as_ref().map_or(true, |h| !h.first.is_null()) { return Err(UriError::SetUserInfoHostNotSet); } }
        if let Some(t) = text { if !crate::compare::is_well_formed_user_info(t) { return Err(UriError::Syntax); } }
        let mut target = self.user_info;
        let result = self.set_text_component(memory, &mut target, text);
        self.user_info = target;
        result
    }
}

impl Uri {
    pub fn set_port(&mut self, memory: &mut dyn UriMemoryManager, text: Option<&[u8]>) -> UriResult<()> {
        if let Some(t) = text { if !self.host_text.as_ref().map_or(true, |h| !h.first.is_null()) { return Err(UriError::SetPortHostNotSet); } }
        if let Some(t) = text { if !crate::compare::is_well_formed_port(t) { return Err(UriError::Syntax); } }
        let mut target = self.port_text;
        let result = self.set_text_component(memory, &mut target, text);
        self.port_text = target;
        result
    }
}

impl Uri {
    pub fn set_path(&mut self, memory: &mut dyn UriMemoryManager, text: Option<&[u8]>) -> UriResult<()> {
        let has_host = self.host_text.is_some() || match self.host_data { HostData::None => false, _ => true };
        if let Some(t) = text {
            if !crate::compare::is_well_formed_path(t, has_host) { return Err(UriError::Syntax); }
        }
        self.clear_path(memory);
        if let Some(path_bytes) = text {
            if path_bytes.is_empty() { return Ok(()); }
            let mut builder = PathListBuilder::new();
            let mut start = 0;
            let bytes = path_bytes;
            if !bytes.is_empty() && bytes[0] == b'/' { start = 1; }
            while start < bytes.len() {
                let mut end = start;
                while end < bytes.len() && bytes[end] != b'/' { end += 1; }
                let seg_text = if start == end {
                    TextRange { first: std::ptr::null(), after_last: std::ptr::null() }
                } else {
                    match alloc_text_range(memory, &bytes[start..end]) {
                        Ok(tr) => tr,
                        Err(_) => { free_path_list(&mut builder.head, memory, true); return Err(UriError::Malloc); }
                    }
                };
                let node = Box::new(PathSegment { text: seg_text, next: None });
                builder.push(node);
                start = end + 1;
            }
            let (head, tail_opt) = builder.into_parts();
            self.path_head = head;
            self.path_tail = tail_opt;
        }
        Ok(())
    }
}

impl Uri {
    pub fn set_query(&mut self, memory: &mut dyn UriMemoryManager, text: Option<&[u8]>) -> UriResult<()> {
        if let Some(t) = text { if !crate::compare::is_well_formed_query(t) { return Err(UriError::Syntax); } }
        let mut target = self.query;
        let result = self.set_text_component(memory, &mut target, text);
        self.query = target;
        result
    }
}

impl Uri {
    pub fn set_fragment(&mut self, memory: &mut dyn UriMemoryManager, text: Option<&[u8]>) -> UriResult<()> {
        if let Some(t) = text { if !crate::compare::is_well_formed_fragment(t) { return Err(UriError::Syntax); } }
        let mut target = self.fragment;
        let result = self.set_text_component(memory, &mut target, text);
        self.fragment = target;
        result
    }
}

impl Uri {
    pub fn set_host_ip4(&mut self, memory: &mut dyn UriMemoryManager, data: Option<&[u8; 4]>) -> UriResult<()> {
        if self.user_info.as_ref().map_or(false, |r| !r.first.is_null()) { return Err(UriError::SetHostUserInfoSet); }
        if self.port_text.as_ref().map_or(false, |r| !r.first.is_null()) { return Err(UriError::SetHostPortSet); }
        if let Some(data) = data {
            let mut target = self.host_text;
            let mut buf = [0u8; 16];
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
            let ipv4_str = &buf[..pos];
            let result = self.set_text_component(memory, &mut target, Some(ipv4_str));
            self.host_text = target;
            result?;
            self.host_data = HostData::Ip4 { data: *data };
            Ok(())
        } else {
            if self.user_info.is_some() { return Err(UriError::SetHostUserInfoSet); }
            if self.port_text.is_some() { return Err(UriError::SetHostPortSet); }
            let mut target = self.host_text;
            let result = self.set_text_component(memory, &mut target, None);
            self.host_text = target;
            self.host_data = HostData::None;
            result
        }
    }
}

impl Uri {
    pub fn set_host_ip6(&mut self, memory: &mut dyn UriMemoryManager, data: Option<&[u8; 16]>) -> UriResult<()> {
        if self.user_info.as_ref().map_or(false, |r| !r.first.is_null()) { return Err(UriError::SetHostUserInfoSet); }
        if self.port_text.as_ref().map_or(false, |r| !r.first.is_null()) { return Err(UriError::SetHostPortSet); }
        if let Some(data) = data {
            let mut target = self.host_text;
            let mut buf = [0u8; 41];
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
            let ipv6_str = &buf[..pos];
            let result = self.set_text_component(memory, &mut target, Some(ipv6_str));
            self.host_text = target;
            result?;
            self.host_data = HostData::Ip6 { data: *data };
            Ok(())
        } else {
            if self.user_info.is_some() { return Err(UriError::SetHostUserInfoSet); }
            if self.port_text.is_some() { return Err(UriError::SetHostPortSet); }
            let mut target = self.host_text;
            let result = self.set_text_component(memory, &mut target, None);
            self.host_text = target;
            self.host_data = HostData::None;
            result
        }
    }
}

impl Uri {
    pub fn set_host_ipfuture(&mut self, memory: &mut dyn UriMemoryManager, text: Option<&[u8]>) -> UriResult<()> {
        if let Some(s) = text {
            if !crate::compare::is_well_formed_host_ipfuture(s) { return Err(UriError::Syntax); }
            let mut target = self.host_text;
            let result = self.set_text_component(memory, &mut target, Some(s));
            self.host_text = target;
            result?;
            if let Some(ref ht) = self.host_text { self.host_data = HostData::IpFuture { text: *ht }; }
            else { self.host_data = HostData::None; }
            Ok(())
        } else {
            if self.user_info.is_some() { return Err(UriError::SetHostUserInfoSet); }
            if self.port_text.is_some() { return Err(UriError::SetHostPortSet); }
            let mut target = self.host_text;
            let result = self.set_text_component(memory, &mut target, None);
            self.host_text = target;
            self.host_data = HostData::None;
            result
        }
    }
}

impl Uri {
    pub fn set_host_regname(&mut self, memory: &mut dyn UriMemoryManager, text: Option<&[u8]>) -> UriResult<()> {
        if let Some(s) = text {
            if !crate::compare::is_well_formed_host_reg_name(s) { return Err(UriError::Syntax); }
            let mut target = self.host_text;
            let result = self.set_text_component(memory, &mut target, Some(s));
            self.host_text = target;
            result?;
            if let Some(ref ht) = self.host_text { self.host_data = HostData::RegName { text: *ht }; }
            Ok(())
        } else {
            if self.user_info.is_some() { return Err(UriError::SetHostUserInfoSet); }
            if self.port_text.is_some() { return Err(UriError::SetHostPortSet); }
            let mut target = self.host_text;
            let result = self.set_text_component(memory, &mut target, None);
            self.host_text = target;
            self.host_data = HostData::None;
            result
        }
    }
}

#[cfg(test)]
mod make_owner_tests {
    use super::*;
    use crate::error::UriError;
    use crate::memory::UriMemoryManager;
    use crate::types::{HostData, Ownership, TextRange, PathSegment};

    struct TestMemoryManager { allocs: Vec<*mut u8>, free_calls: Vec<*mut u8>, fail_after: Option<usize>, alloc_count: usize }
    impl TestMemoryManager {
        fn new(fail_after: Option<usize>) -> Self { TestMemoryManager { allocs: Vec::new(), free_calls: Vec::new(), fail_after, alloc_count: 0 } }
    }
    unsafe impl UriMemoryManager for TestMemoryManager {
        unsafe fn malloc(&mut self, size: usize) -> *mut u8 {
            if let Some(limit) = self.fail_after { if self.alloc_count >= limit { return std::ptr::null_mut(); } }
            self.alloc_count += 1;
            let layout = std::alloc::Layout::from_size_align(size, 1).unwrap();
            let ptr = std::alloc::alloc(layout);
            self.allocs.push(ptr);
            ptr
        }
        unsafe fn free(&mut self, ptr: *mut u8) { self.free_calls.push(ptr); }
        unsafe fn realloc(&mut self, _ptr: *mut u8, _new_size: usize) -> *mut u8 { unimplemented!() }
    }
    impl Drop for TestMemoryManager { fn drop(&mut self) { for &_ptr in &self.allocs {} } }

    fn text_range_opt_eq(a: &Option<TextRange>, b: &Option<TextRange>) -> bool {
        match (a, b) {
            (Some(a), Some(b)) => a.as_slice() == b.as_slice(),
            (None, None) => true,
            _ => false,
        }
    }

    fn borrow_uri_sample() -> Uri {
        let input = b"http://user:pass@example.com:8080/one/two/three?q=v#frag";
        let mut uri = crate::parse_uri(input, None).expect("parse");
        uri.owner = Ownership::Borrowed;
        uri
    }

    struct UriSnapshot {
        scheme: Option<TextRange>, user_info: Option<TextRange>, host_text: Option<TextRange>, port_text: Option<TextRange>, query: Option<TextRange>, fragment: Option<TextRange>,
        path_head_ptr: Option<usize>, path_tail_ptr: Option<usize>, owner: Ownership,
    }
    impl UriSnapshot {
        fn from_uri(u: &Uri) -> Self {
            UriSnapshot {
                scheme: u.scheme, user_info: u.user_info, host_text: u.host_text, port_text: u.port_text, query: u.query, fragment: u.fragment,
                path_head_ptr: u.path_head.as_ref().map(|p| &**p as *const PathSegment as usize), path_tail_ptr: u.path_tail.map(|p| p.as_ptr() as usize),
                owner: u.owner,
            }
        }
        fn assert_unchanged(&self, current: &Uri) {
            macro_rules! cmp_opt { ($field:ident) => { assert!(text_range_opt_eq(&self.$field, &current.$field), "field {} changed", stringify!($field)); }; }
            cmp_opt!(scheme); cmp_opt!(user_info); cmp_opt!(host_text); cmp_opt!(port_text); cmp_opt!(query); cmp_opt!(fragment);
        }
    }

    #[test]
    fn test_make_owner_first_time_success() {
        let mut uri = borrow_uri_sample();
        let mut memory = TestMemoryManager::new(None);
        let snapshot = UriSnapshot::from_uri(&uri);
        uri.make_owner(&mut memory).expect("make_owner");
        assert_eq!(uri.owner, Ownership::Owned);
        snapshot.assert_unchanged(&uri);
        uri.free_uri_members_mm(&mut memory);
    }

    #[test]
    fn test_make_owner_noop_if_owned() {
        let mut uri = borrow_uri_sample();
        let mut memory = TestMemoryManager::new(None);
        uri.make_owner(&mut memory).unwrap();
        let snapshot = UriSnapshot::from_uri(&uri);
        uri.make_owner(&mut memory).unwrap();
        snapshot.assert_unchanged(&uri);
        uri.free_uri_members_mm(&mut memory);
    }

    #[test]
    fn test_make_owner_returns_error_and_unchanged_on_malloc_failure() {
        let mut uri = borrow_uri_sample();
        let snapshot = UriSnapshot::from_uri(&uri);
        let mut memory = TestMemoryManager::new(Some(0));
        let err = uri.make_owner(&mut memory).expect_err("should fail");
        assert_eq!(err, UriError::Malloc);
        assert_eq!(uri.owner, Ownership::Borrowed);
        snapshot.assert_unchanged(&uri);
    }

    #[test]
    fn test_make_owner_with_no_path() {
        let input = b"http://example.com";
        let mut uri = crate::parse_uri(input, None).expect("parse");
        uri.owner = Ownership::Borrowed;
        let mut memory = TestMemoryManager::new(None);
        uri.make_owner(&mut memory).unwrap();
        assert!(uri.path_head.is_none());
        uri.free_uri_members_mm(&mut memory);
    }

    #[test]
    fn test_make_owner_with_empty_path_segment() {
        let input = b"http://example.com/foo//bar";
        let mut uri = crate::parse_uri(input, None).expect("parse");
        uri.owner = Ownership::Borrowed;
        let mut memory = TestMemoryManager::new(None);
        uri.make_owner(&mut memory).unwrap();
        let first = uri.path_head.as_ref().unwrap();
        let seg = &*first;
        let second = seg.next.as_ref().unwrap();
        let seg2 = &**second;
        assert!(seg2.text.first.is_null());
        uri.free_uri_members_mm(&mut memory);
    }
}