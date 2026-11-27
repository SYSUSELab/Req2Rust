pub use crate::*;

use crate::types::*;
use crate::error::*;
use crate::escape::*;

pub fn parse_query(input: &[u8], plus_to_space: bool, break_conversion: BreakConversion) -> UriResult<Option<Box<QueryList>>> {
    if input.is_empty() {
        return Ok(None);
    }

    let mut head: Option<Box<QueryList>> = None;
    let mut tail_next: &mut Option<Box<QueryList>> = &mut head;

    for segment in input.split(|&c| c == b'&') {
        let (key_bytes, value_bytes) = if let Some(pos) = segment.iter().position(|&c| c == b'=') {
            (&segment[..pos], Some(&segment[pos+1..]))
        } else {
            (segment, None)
        };

        // Decode key
        let key = if !key_bytes.is_empty() {
            let decoded = crate::escape::decode_uri(key_bytes, plus_to_space, break_conversion)?;
            if decoded.is_empty() { Vec::new() } else { decoded }
        } else {
            Vec::new()
        };

        // Decode value
        let value = if let Some(vb) = value_bytes {
            let decoded = crate::escape::decode_uri(vb, plus_to_space, break_conversion)?;
            Some(decoded)
        } else {
            None
        };

        // Skip if both are None
        if key.is_empty() && value_bytes.is_none() {
            continue;
        }

        let node = Box::new(QueryList {
            key,
            value,
            next: None,
        });
        let _ = tail_next.insert(node);
        tail_next = &mut tail_next.as_mut().unwrap().next;
    }

    Ok(head)
}

pub fn compose_query(list: &crate::types::QueryList, space_to_plus: bool, normalize_breaks: bool) -> crate::error::UriResult<Vec<u8>> {
    fn hex_char(n: u8) -> u8 {
        if n < 10 { b'0' + n } else { b'A' + (n - 10) }
    }

    fn encoded_length(slice: &[u8], space_to_plus: bool, normalize_breaks: bool) -> usize {
        let mut len = 0;
        let mut prev_was_cr = false;
        for &byte in slice {
            if space_to_plus && byte == b' ' {
                len += 1;
                prev_was_cr = false;
            } else if !crate::escape::is_unreserved(byte) {
                if normalize_breaks && byte == b'\r' {
                    len += 6;
                    prev_was_cr = true;
                } else if normalize_breaks && byte == b'\n' {
                    if !prev_was_cr {
                        len += 6;
                    }
                    prev_was_cr = false;
                } else {
                    len += 3;
                    prev_was_cr = false;
                }
            } else {
                len += 1;
                prev_was_cr = false;
            }
        }
        len
    }

    fn encode_to_vec(slice: &[u8], dest: &mut Vec<u8>, space_to_plus: bool, normalize_breaks: bool) {
        let mut i = 0;
        let mut prev_was_cr = false;
        while i < slice.len() {
            let byte = slice[i];
            if space_to_plus && byte == b' ' {
                dest.push(b'+');
                i += 1;
                prev_was_cr = false;
            } else if !crate::escape::is_unreserved(byte) {
                if normalize_breaks && byte == b'\r' {
                    dest.extend_from_slice(b"%0D%0A");
                    prev_was_cr = true;
                    i += 1;
                } else if normalize_breaks && byte == b'\n' {
                    if !prev_was_cr {
                        dest.extend_from_slice(b"%0D%0A");
                    }
                    prev_was_cr = false;
                    i += 1;
                } else {
                    let high = byte >> 4;
                    let low = byte & 0x0f;
                    dest.push(b'%');
                    dest.push(hex_char(high));
                    dest.push(hex_char(low));
                    prev_was_cr = false;
                    i += 1;
                }
            } else {
                dest.push(byte);
                i += 1;
                prev_was_cr = false;
            }
        }
    }

    let mut total: usize = 0;
    let mut current: Option<&crate::types::QueryList> = Some(list);
    let mut first_item = true;
    while let Some(node) = current {
        let key_slice = node.key.as_slice();
        let value_slice = node.value.as_ref().map(|v| v.as_slice());
        if !first_item {
            total = total.checked_add(1).ok_or(crate::error::UriError::OutputTooLarge)?;
        }
        let len = encoded_length(key_slice, space_to_plus, normalize_breaks);
        total = total.checked_add(len).ok_or(crate::error::UriError::OutputTooLarge)?;
        if let Some(v) = value_slice {
            total = total.checked_add(1).ok_or(crate::error::UriError::OutputTooLarge)?;
            let len = encoded_length(v, space_to_plus, normalize_breaks);
            total = total.checked_add(len).ok_or(crate::error::UriError::OutputTooLarge)?;
        }
        first_item = false;
        current = node.next.as_ref().map(|b| b.as_ref());
    }

    if total == 0 {
        return Ok(Vec::new());
    }

    let mut result = Vec::with_capacity(total);
    current = Some(list);
    first_item = true;
    while let Some(node) = current {
        let key_slice = node.key.as_slice();
        let value_slice = node.value.as_ref().map(|v| v.as_slice());
        if !first_item {
            result.push(b'&');
        }
        encode_to_vec(key_slice, &mut result, space_to_plus, normalize_breaks);
        if let Some(v) = value_slice {
            result.push(b'=');
            encode_to_vec(v, &mut result, space_to_plus, normalize_breaks);
        }
        first_item = false;
        current = node.next.as_ref().map(|b| b.as_ref());
    }

    Ok(result)
}
