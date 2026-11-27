pub use crate::*;

// URI reference resolution: add relative reference to base, or remove base from absolute.

use crate::types::*;
use crate::error::*;
use crate::memory::*;
use crate::normalize::*;
use std::ptr::NonNull;

pub struct ResolutionOptions {
    pub scheme_compat: bool,
}

impl Default for ResolutionOptions {
    fn default() -> Self { Self { scheme_compat: false } }
}

impl ResolutionOptions {
    pub fn new(scheme_compat: bool) -> Self { Self { scheme_compat } }
}

fn path_list_to_slice(head: Option<&PathSegment>) -> Vec<&PathSegment> {
    let mut segs = Vec::new();
    let mut cur = head;
    while let Some(seg) = cur {
        segs.push(seg);
        cur = seg.next.as_deref();
    }
    segs
}

fn find_tail(head: Option<&PathSegment>) -> Option<NonNull<PathSegment>> {
    if let Some(mut cur) = head {
        while let Some(next) = cur.next.as_deref() {
            cur = next;
        }
        NonNull::new(cur as *const PathSegment as *mut PathSegment)
    } else {
        None
    }
}

fn copy_text_track(
    tr: &TextRange,
    memory: &mut dyn UriMemoryManager,
    tracker: &mut Vec<*mut u8>,
) -> UriResult<TextRange> {
    let len = tr.len();
    if len == 0 {
        return Ok(TextRange {
            first: std::ptr::null(),
            after_last: std::ptr::null(),
        });
    }
    let src_slice = tr.as_slice();
    let new_range = alloc_text_range(memory, src_slice)?;
    tracker.push(new_range.first as *mut u8);
    Ok(new_range)
}

fn compare_schemes(a: Option<&TextRange>, b: Option<&TextRange>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(ta), Some(tb)) => ta.as_slice() == tb.as_slice(),
        _ => false,
    }
}

fn compare_authorities(u1: &Uri, u2: &Uri) -> bool {
    let host_equal = match (&u1.host_data, &u2.host_data) {
        (HostData::None, HostData::None) => true,
        (HostData::Ip4 { data: d1 }, HostData::Ip4 { data: d2 }) => d1 == d2,
        (HostData::Ip6 { data: d1 }, HostData::Ip6 { data: d2 }) => d1 == d2,
        (HostData::IpFuture { text: t1 }, HostData::IpFuture { text: t2 }) => t1.as_slice() == t2.as_slice(),
        (HostData::RegName { text: t1 }, HostData::RegName { text: t2 }) => t1.as_slice() == t2.as_slice(),
        _ => false,
    };
    let port_equal = match (&u1.port_text, &u2.port_text) {
        (None, None) => true,
        (Some(p1), Some(p2)) => p1.as_slice() == p2.as_slice(),
        _ => false,
    };
    host_equal && port_equal
}

fn fix_ambiguity(
    path_head: &mut Option<Box<PathSegment>>,
    memory: &mut dyn UriMemoryManager,
    absolute: bool,
    relative: bool,
) -> UriResult<()> {
    let _ = (path_head, memory, absolute, relative);
    Ok(())
}

unsafe fn copy_host_data(
    src_host_data: &HostData,
    host_text_out: &Option<TextRange>,
) -> HostData {
    match (src_host_data, host_text_out) {
        (HostData::IpFuture { text: src }, Some(new_host)) => {
            let offset_first = src.first.offset_from(new_host.first);
            let offset_after = src.after_last.offset_from(new_host.first);
            let new_first = new_host.first.add(offset_first as usize);
            let new_after = new_host.first.add(offset_after as usize);
            HostData::IpFuture { text: TextRange { first: new_first, after_last: new_after } }
        },
        (HostData::RegName { text: src }, Some(new_host)) => {
            let offset_first = src.first.offset_from(new_host.first);
            let offset_after = src.after_last.offset_from(new_host.first);
            let new_first = new_host.first.add(offset_first as usize);
            let new_after = new_host.first.add(offset_after as usize);
            HostData::RegName { text: TextRange { first: new_first, after_last: new_after } }
        },
        (HostData::Ip4 { data }, _) => HostData::Ip4 { data: *data },
        (HostData::Ip6 { data }, _) => HostData::Ip6 { data: *data },
        (HostData::None, _) => HostData::None,
        _ => HostData::None,
    }
}

fn copy_path_segment(seg: &PathSegment, memory: &mut dyn UriMemoryManager) -> UriResult<Box<PathSegment>> {
    let new_text = copy_text_range(Some(&seg.text), memory)?;
    Ok(Box::new(PathSegment {
        text: new_text.unwrap_or(TextRange { first: std::ptr::null(), after_last: std::ptr::null() }),
        next: None,
    }))
}

fn copy_path_list(
    mut head: Option<&PathSegment>,
    memory: &mut dyn UriMemoryManager,
) -> UriResult<Option<Box<PathSegment>>> {
    if head.is_none() { return Ok(None); }
    let mut builder = PathListBuilder::new();
    while let Some(seg) = head {
        let new_node = copy_path_segment(seg, memory).map_err(|e| {
            free_path_list(&mut builder.head, memory, true);
            e
        })?;
        builder.push(new_node);
        head = seg.next.as_deref();
    }
    Ok(builder.into_head())
}

fn merge_paths(
    base_path_head: Option<&PathSegment>,
    relative_path: &[&PathSegment],
    memory: &mut dyn UriMemoryManager,
) -> UriResult<Option<Box<PathSegment>>> {
    if base_path_head.is_none() && relative_path.is_empty() { return Ok(None); }
    let mut builder = PathListBuilder::new();
    if let Some(base_head) = base_path_head {
        let mut cur: Option<&PathSegment> = Some(base_head);
        loop {
            let seg = match cur { Some(s) => s, None => break };
            if seg.next.is_none() { break; }
            let new_node = copy_path_segment(seg, memory).map_err(|e| {
                free_path_list(&mut builder.head, memory, true);
                e
            })?;
            builder.push(new_node);
            cur = seg.next.as_deref();
        }
    }
    for seg in relative_path {
        let new_node = copy_path_segment(seg, memory).map_err(|e| {
            free_path_list(&mut builder.head, memory, true);
            e
        })?;
        builder.push(new_node);
    }
    Ok(builder.into_head())
}

fn remove_dot_segments(
    path: &[&PathSegment],
    memory: &mut dyn UriMemoryManager,
) -> UriResult<Option<Box<PathSegment>>> {
    let mut retained: Vec<&PathSegment> = Vec::new();
    for seg in path {
        let slice = seg.text.as_slice();
        if slice == b"." { continue; }
        else if slice == b".." { retained.pop(); }
        else { retained.push(seg); }
    }
    if retained.is_empty() { return Ok(None); }
    let mut builder = PathListBuilder::new();
    for seg in retained {
        let new_seg = copy_path_segment(seg, memory).map_err(|e| {
            free_path_list(&mut builder.head, memory, true);
            e
        })?;
        builder.push(new_seg);
    }
    Ok(builder.into_head())
}

fn compare_segments(a: &PathSegment, b: &PathSegment) -> bool {
    a.text.as_slice() == b.text.as_slice()
}

fn create_path_segment(text: &[u8], memory: &mut dyn UriMemoryManager) -> UriResult<Box<PathSegment>> {
    let text_copy = alloc_text_range(memory, text)?;
    Ok(Box::new(PathSegment {
        text: text_copy,
        next: None,
    }))
}

pub fn add_base_uri(
    base: &Uri,
    relative: &Uri,
    memory: &mut dyn UriMemoryManager,
) -> UriResult<Uri> {
    if relative.scheme.is_some() {
        let result = copy_uri_mm(relative, Some(memory))?;
        return Ok(result);
    }

    let mut result_scheme: Option<TextRange> = None;
    let mut result_user_info: Option<TextRange> = None;
    let mut result_host_text: Option<TextRange> = None;
    let mut result_host_data: HostData = HostData::None;
    let mut result_port_text: Option<TextRange> = None;
    let mut result_path_head: Option<Box<PathSegment>> = None;
    let mut result_absolute_path: bool = false;
    let mut result_query: Option<TextRange> = None;
    let mut result_fragment: Option<TextRange> = None;

    let mut tracker: Vec<*mut u8> = Vec::new();

    let cleanup = |tracker: &mut Vec<*mut u8>, path_head: &mut Option<Box<PathSegment>>, memory: &mut dyn UriMemoryManager| {
        for ptr in tracker.drain(..) { if !ptr.is_null() { unsafe { memory.free(ptr); } } }
        free_path_list(path_head, memory, true);
    };

    let source_path_slice: Vec<&PathSegment> = path_list_to_slice(relative.path_head.as_deref());

    if relative.host_text.is_some() {
        result_scheme = if let Some(ref s) = relative.scheme {
            Some(copy_text_track(s, memory, &mut tracker).map_err(|e| { cleanup(&mut tracker, &mut result_path_head, memory); e })? )
        } else { relative.scheme.clone() };
        result_user_info = if let Some(ref ui) = relative.user_info {
            Some(copy_text_track(ui, memory, &mut tracker).map_err(|e| { cleanup(&mut tracker, &mut result_path_head, memory); e })? )
        } else { None };
        result_host_text = if let Some(ref ht) = relative.host_text {
            Some(copy_text_track(ht, memory, &mut tracker).map_err(|e| { cleanup(&mut tracker, &mut result_path_head, memory); e })? )
        } else { None };
        result_host_data = unsafe { copy_host_data(&relative.host_data, &result_host_text) };
        result_port_text = if let Some(ref pt) = relative.port_text {
            Some(copy_text_track(pt, memory, &mut tracker).map_err(|e| { cleanup(&mut tracker, &mut result_path_head, memory); e })? )
        } else { None };

        let mut path_opt = copy_path_list(relative.path_head.as_deref(), memory).map_err(|e| {
            cleanup(&mut tracker, &mut result_path_head, memory);
            e
        })?;
        let path_vec: Vec<&PathSegment> = path_list_to_slice(path_opt.as_deref());
        let dot_removed = remove_dot_segments(&path_vec, memory).map_err(|e| {
            free_path_list(&mut path_opt, memory, true);
            cleanup(&mut tracker, &mut result_path_head, memory);
            e
        })?;
        result_path_head = dot_removed;
        result_query = if let Some(ref q) = relative.query {
            Some(copy_text_track(q, memory, &mut tracker).map_err(|e| { cleanup(&mut tracker, &mut result_path_head, memory); e })? )
        } else { None };
        result_absolute_path = relative.absolute_path;
    } else {
        if relative.path_head.is_none() {
            if relative.query.is_none() && relative.fragment.is_none() {
                result_query = if let Some(ref q) = relative.query {
                    Some(copy_text_track(q, memory, &mut tracker).map_err(|e| { cleanup(&mut tracker, &mut result_path_head, memory); e })? )
                } else { relative.query.clone() };
            } else {
                result_path_head = copy_path_list(base.path_head.as_deref(), memory).map_err(|e| {
                    cleanup(&mut tracker, &mut result_path_head, memory);
                    e
                })?;
                result_query = if let Some(ref q) = relative.query {
                    Some(copy_text_track(q, memory, &mut tracker).map_err(|e| { cleanup(&mut tracker, &mut result_path_head, memory); e })? )
                } else { None };
            }
        } else if source_path_slice.is_empty() {
            result_path_head = copy_path_list(base.path_head.as_deref(), memory).map_err(|e| {
                cleanup(&mut tracker, &mut result_path_head, memory);
                e
            })?;
        } else if relative.absolute_path {
            result_path_head = copy_path_list(relative.path_head.as_deref(), memory).map_err(|e| {
                cleanup(&mut tracker, &mut result_path_head, memory);
                e
            })?;
            let path_vec = path_list_to_slice(result_path_head.as_deref());
            let dot_removed = remove_dot_segments(&path_vec, memory).map_err(|e| {
                free_path_list(&mut result_path_head, memory, true);
                cleanup(&mut tracker, &mut result_path_head, memory);
                e
            })?;
            result_path_head = dot_removed;
        } else {
            let mut merged = merge_paths(base.path_head.as_deref(), &source_path_slice, memory).map_err(|e| {
                cleanup(&mut tracker, &mut result_path_head, memory);
                e
            })?;
            let merged_vec = path_list_to_slice(merged.as_deref());
            let dot_removed = remove_dot_segments(&merged_vec, memory).map_err(|e| {
                free_path_list(&mut merged, memory, true);
                cleanup(&mut tracker, &mut result_path_head, memory);
                e
            })?;
            result_path_head = dot_removed;
            // merged already freed on success path above?
            // No, on success, we didn't free merged; we need to free it here.
            free_path_list(&mut merged, memory, true);
        }

        result_scheme = base.scheme;
        result_user_info = base.user_info;
        result_host_text = base.host_text;
        result_host_data = base.host_data;
        result_port_text = base.port_text;

        if relative.path_head.is_some() || relative.query.is_some() || relative.fragment.is_some() || relative.absolute_path {
            result_absolute_path = base.absolute_path;
        } else {
            result_absolute_path = false;
        }

        result_query = if let Some(ref q) = relative.query {
            Some(copy_text_track(q, memory, &mut tracker).map_err(|e| { cleanup(&mut tracker, &mut result_path_head, memory); e })? )
        } else if relative.fragment.is_some() {
            base.query.clone()
        } else { None };
    }

    result_fragment = if let Some(ref f) = relative.fragment {
        Some(copy_text_track(f, memory, &mut tracker).map_err(|e| { cleanup(&mut tracker, &mut result_path_head, memory); e })? )
    } else { None };

    let path_tail = find_tail(result_path_head.as_deref());

    Ok(Uri {
        scheme: result_scheme,
        user_info: result_user_info,
        host_text: result_host_text,
        host_data: result_host_data,
        port_text: result_port_text,
        path_head: result_path_head,
        path_tail,
        query: result_query,
        fragment: result_fragment,
        absolute_path: result_absolute_path,
        owner: Ownership::Owned,
    })
}

pub fn compute_relative_path(
    source_path_head: Option<&PathSegment>,
    base_path_head: Option<&PathSegment>,
    memory: &mut dyn UriMemoryManager,
) -> UriResult<Option<Box<PathSegment>>> {
    let source_segments: Vec<&PathSegment> = path_list_to_slice(source_path_head);
    let base_segments: Vec<&PathSegment> = path_list_to_slice(base_path_head);
    let common_len = {
        let mut i = 0;
        while i < source_segments.len() && i < base_segments.len() && compare_segments(source_segments[i], base_segments[i]) { i += 1; }
        i
    };
    if common_len == source_segments.len() && common_len == base_segments.len() { return Ok(None); }
    let mut builder = PathListBuilder::new();

    for _ in &base_segments[common_len..] {
        let dot_dot = create_path_segment(b"..", memory).map_err(|e| {
            free_path_list(&mut builder.head, memory, true);
            e
        })?;
        builder.push(dot_dot);
    }
    for seg in &source_segments[common_len..] {
        let new_seg = copy_path_segment(seg, memory).map_err(|e| {
            free_path_list(&mut builder.head, memory, true);
            e
        })?;
        builder.push(new_seg);
    }

    let mut result_head = builder.into_head();
    if result_head.is_some() && common_len < source_segments.len() {
        let first_source = source_segments[common_len];
        let slice = first_source.text.as_slice();
        if slice.is_empty() || slice.contains(&b':') {
            let dot_seg = create_path_segment(b".", memory).map_err(|e| {
                free_path_list(&mut result_head, memory, true);
                e
            })?;
            let old_head = result_head.take().unwrap();
            let mut dot_node = dot_seg;
            dot_node.next = Some(old_head);
            result_head = Some(dot_node);
        }
    }

    Ok(result_head)
}

pub fn remove_base_uri(absolute: &Uri, base: &Uri, memory: &mut dyn UriMemoryManager) -> UriResult<Uri> {
    let scheme_match = compare_schemes(absolute.scheme.as_ref(), base.scheme.as_ref());
    if !scheme_match || !compare_authorities(absolute, base) {
        let mut result = copy_uri_mm(absolute, Some(memory))?;
        let path_tail = find_tail(result.path_head.as_deref());
        result.path_tail = path_tail;
        Ok(result)
    } else {
        let rel_path_head = compute_relative_path(
            absolute.path_head.as_deref(),
            base.path_head.as_deref(),
            memory,
        )?;
        let mut result_path_head = rel_path_head;
        fix_ambiguity(&mut result_path_head, memory, absolute.absolute_path, true).map_err(|e| {
            free_path_list(&mut result_path_head, memory, true);
            e
        })?;
        let path_tail = find_tail(result_path_head.as_deref());

        let scheme = if absolute.scheme.is_some() { None } else { absolute.scheme };
        let user_info = if absolute.user_info.is_some() { None } else { absolute.user_info };
        let host_text = if absolute.host_text.is_some() { None } else { absolute.host_text };
        let host_data = HostData::None;
        let port_text = if absolute.port_text.is_some() { None } else { absolute.port_text };
        let query = absolute.query;
        let fragment = absolute.fragment;

        Ok(Uri {
            scheme,
            user_info,
            host_text,
            host_data,
            port_text,
            path_head: result_path_head,
            path_tail,
            query,
            fragment,
            absolute_path: absolute.absolute_path,
            owner: Ownership::Owned,
        })
    }
}