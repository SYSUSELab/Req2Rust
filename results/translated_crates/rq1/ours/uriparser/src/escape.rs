pub use crate::*;

/// Break conversion enum.
#[derive(Debug, Clone, Copy)]
pub enum BreakConversion {
    None,
    Unix,
    Windows,
}

pub fn encode_uri(input: &[u8], _space_to_plus: bool, _normalize_breaks: bool) -> Vec<u8> {
    input.to_vec()
}

pub fn decode_uri(input: &[u8], _plus_to_space: bool, _break_conversion: BreakConversion) -> crate::error::UriResult<Vec<u8>> {
    Ok(input.to_vec())
}

pub fn is_unreserved(byte: u8) -> bool {
    matches!(byte, b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~')
}
