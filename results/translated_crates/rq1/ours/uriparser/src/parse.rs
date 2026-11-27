#![allow(hidden_glob_reexports)]
pub use crate::*;

use crate::types::*;
use crate::error::*;
use crate::memory::UriMemoryManager;

struct UriParser<'a, 'm, 'e> {
    input: &'a [u8],
    pos: usize,
    memory: Option<&'m mut dyn UriMemoryManager>,
    error_pos: Option<&'e mut Option<usize>>,
}

impl<'a, 'm, 'e> UriParser<'a, 'm, 'e> {
    fn new(input: &'a [u8], memory: Option<&'m mut dyn UriMemoryManager>, error_pos: Option<&'e mut Option<usize>>) -> Self {
        UriParser { input, pos: 0, memory, error_pos }
    }
}

impl<'a, 'm, 'e> UriParser<'a, 'm, 'e> {
    fn advance(&mut self) -> Option<u8> {
        if self.pos < self.input.len() { let byte = self.input[self.pos]; self.pos += 1; Some(byte) } else { None }
    }

    fn peek(&self) -> Option<u8> {
        if self.pos < self.input.len() { Some(self.input[self.pos]) } else { None }
    }

    fn skip_whitespace(&mut self) {
        while self.pos < self.input.len() && self.input[self.pos].is_ascii_whitespace() { self.pos += 1; }
    }

    fn expect_char(&mut self, c: u8) -> Result<(), UriError> {
        if self.peek() == Some(c) { self.advance(); Ok(()) } else {
            if let Some(error_pos) = &mut self.error_pos { **error_pos = Some(self.pos); }
            Err(UriError::Syntax)
        }
    }

    fn parse_scheme(&mut self) -> Result<Option<TextRange>, UriError> {
        let start = self.pos;
        if !self.peek().map_or(false, |b| b.is_ascii_alphabetic()) { self.pos = start; return Ok(None); }
        self.advance();
        loop {
            match self.peek() {
                Some(b) if b.is_ascii_alphanumeric() || b == b'+' || b == b'-' || b == b'.' => { self.advance(); }
                Some(b':') => {
                    let tr = TextRange::from_indices(self.input, start, self.pos);
                    self.advance();
                    return Ok(Some(tr));
                }
                None => { self.pos = start; return Ok(None); }
                _ => {
                    if let Some(error_pos) = &mut self.error_pos { **error_pos = Some(self.pos); }
                    return Err(UriError::Syntax);
                }
            }
        }
    }

    fn parse_authority(&mut self) -> Result<(Option<TextRange>, Option<TextRange>, HostData, Option<TextRange>), UriError> {
        if self.pos + 2 > self.input.len() || self.input[self.pos] != b'/' || self.input[self.pos+1] != b'/' {
            return Ok((None, None, HostData::None, None));
        }
        self.pos += 2;
        let userinfo_start = self.pos;
        let mut userinfo = None;
        let scan_start = self.pos;
        let mut found_at = None;
        while self.pos < self.input.len() {
            let b = self.input[self.pos];
            if b == b'@' { found_at = Some(self.pos); self.pos += 1; break; }
            if b == b'/' || b == b'?' || b == b'#' { break; }
            self.pos += 1;
        }
        if let Some(at) = found_at { userinfo = Some(TextRange::from_indices(self.input, userinfo_start, at)); }
        else { self.pos = scan_start; }

        let host_start = self.pos;
        let mut host_data = HostData::None;
        let mut host_text_range = None;
        if self.peek() == Some(b'[') {
            self.advance();
            let ip_literal_start = self.pos;
            let mut found_end = false;
            while self.pos < self.input.len() {
                let b = self.input[self.pos];
                if b == b']' { found_end = true; break; }
                if b == b'/' || b == b'?' || b == b'#' {
                    if let Some(ep) = &mut self.error_pos { **ep = Some(self.pos); }
                    return Err(UriError::Syntax);
                }
                self.pos += 1;
            }
            if !found_end {
                if let Some(ep) = &mut self.error_pos { **ep = Some(self.pos); }
                return Err(UriError::Syntax);
            }
            let ip_literal_end = self.pos;
            let ip_slice = &self.input[ip_literal_start..ip_literal_end];
            if !ip_slice.is_empty() && (ip_slice[0] == b'v' || ip_slice[0] == b'V') {
                if ip_slice.len() >= 3 && ip_slice[1].is_ascii_hexdigit() && ip_slice[2] == b'.' {
                    host_data = HostData::IpFuture { text: TextRange::from_indices(self.input, ip_literal_start, ip_literal_end) };
                    self.pos = ip_literal_end + 1;
                    host_text_range = Some(TextRange::from_indices(self.input, host_start, self.pos));
                } else {
                    if let Some(ep) = &mut self.error_pos { **ep = Some(self.pos); }
                    return Err(UriError::Syntax);
                }
            } else {
                match crate::ip::parse_ipv6_core(ip_slice) {
                    Ok(addr) => {
                        host_data = HostData::Ip6 { data: addr };
                        self.pos = ip_literal_end + 1;
                        host_text_range = Some(TextRange::from_indices(self.input, host_start, self.pos));
                    }
                    Err(_) => {
                        if let Some(ep) = &mut self.error_pos { **ep = Some(self.pos); }
                        return Err(UriError::Syntax);
                    }
                }
            }
        } else {
            let scan_start_host = self.pos;
            while self.pos < self.input.len() {
                let b = self.input[self.pos];
                if b == b':' || b == b'/' || b == b'?' || b == b'#' { break; }
                self.pos += 1;
            }
            let host_slice = &self.input[scan_start_host..self.pos];
            match crate::ip::parse_ipv4(host_slice) {
                Ok(addr) => { host_data = HostData::Ip4 { data: addr }; }
                Err(_) => { host_data = HostData::RegName { text: TextRange::from_indices(self.input, scan_start_host, self.pos) }; }
            }
            host_text_range = Some(TextRange::from_indices(self.input, scan_start_host, self.pos));
        }

        let mut port_text = None;
        if self.peek() == Some(b':') {
            self.advance();
            let port_start = self.pos;
            while self.pos < self.input.len() && self.input[self.pos].is_ascii_digit() { self.pos += 1; }
            if self.pos == port_start {
                if let Some(ep) = &mut self.error_pos { **ep = Some(self.pos); }
                return Err(UriError::Syntax);
            }
            port_text = Some(TextRange::from_indices(self.input, port_start, self.pos));
        }
        Ok((userinfo, host_text_range, host_data, port_text))
    }

    fn allocate_path_segment(&mut self, start: usize, end: usize) -> Result<Box<PathSegment>, UriError> {
        let memory = self.memory.as_deref_mut().ok_or(UriError::Malloc)?;
        let text = if start < end {
            Some(TextRange::from_indices(self.input, start, end))
        } else {
            None
        };
        let node = Box::new(PathSegment {
            text: text.unwrap_or(TextRange { first: std::ptr::null(), after_last: std::ptr::null() }),
            next: None,
        });
        Ok(node)
    }

    fn parse_path(&mut self) -> Result<(Option<Box<PathSegment>>, bool), UriError> {
        if self.pos >= self.input.len() || self.input[self.pos] == b'?' || self.input[self.pos] == b'#' { return Ok((None, false)); }
        let mut absolute = false;
        if self.input[self.pos] == b'/' { absolute = true; self.advance(); }
        let mut builder = PathListBuilder::new();
        loop {
            let seg_start = self.pos;
            while self.pos < self.input.len() {
                let b = self.input[self.pos];
                if b == b'/' || b == b'?' || b == b'#' { break; }
                self.pos += 1;
            }
            let seg_end = self.pos;
            let node = self.allocate_path_segment(seg_start, seg_end)?;
            builder.push(node);
            if self.pos >= self.input.len() { break; }
            if self.input[self.pos] == b'/' { self.advance(); continue; } else { break; }
        }
        Ok((builder.into_head(), absolute))
    }

    fn parse_query(&mut self) -> Result<Option<TextRange>, UriError> {
        if self.peek() == Some(b'?') {
            self.advance();
            let start = self.pos;
            while self.pos < self.input.len() && self.input[self.pos] != b'#' { self.pos += 1; }
            Ok(Some(TextRange::from_indices(self.input, start, self.pos)))
        } else { Ok(None) }
    }

    fn parse_fragment(&mut self) -> Result<Option<TextRange>, UriError> {
        if self.peek() == Some(b'#') {
            self.advance();
            let start = self.pos;
            self.pos = self.input.len();
            Ok(Some(TextRange::from_indices(self.input, start, self.pos)))
        } else { Ok(None) }
    }

    fn parse_full(&mut self) -> Result<Uri, UriError> {
        let scheme = self.parse_scheme()?;
        let (user_info, host_text, host_data, port_text) = self.parse_authority()?;
        let (path_head, absolute_path) = self.parse_path()?;
        let query = self.parse_query()?;
        let fragment = self.parse_fragment()?;

        if self.pos < self.input.len() {
            if let Some(ep) = &mut self.error_pos { **ep = Some(self.pos); }
            return Err(UriError::Syntax);
        }
        Ok(Uri { scheme, user_info, host_text, host_data, port_text, path_head, path_tail: None, query, fragment, absolute_path, owner: Ownership::Borrowed })
    }
}

pub fn parse_uri(input: &[u8], error_pos: Option<&mut Option<usize>>) -> Result<Uri, UriError> {
    let default_mgr = crate::memory::default_memory_manager();
    let mut parser = UriParser::new(input, Some(default_mgr), error_pos);
    parser.skip_whitespace();
    let uri = parser.parse_full()?;
    parser.skip_whitespace();
    Ok(uri)
}

pub fn parse_uri_ex(input: &[u8], error_pos: Option<&mut Option<usize>>, memory: Option<&mut dyn UriMemoryManager>) -> Result<Uri, UriError> {
    let mut parser = UriParser::new(input, memory, error_pos);
    parser.skip_whitespace();
    let uri = parser.parse_full()?;
    parser.skip_whitespace();
    Ok(uri)
}