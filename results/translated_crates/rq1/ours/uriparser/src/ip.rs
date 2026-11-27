pub use crate::*;

pub fn parse_ipv4(_text: &[u8]) -> Result<[u8; 4], ()> {
    Err(())
}

pub fn parse_ipv6(_text: &[u8]) -> Result<[u8; 16], ()> {
    Err(())
}

pub(crate) fn parse_ipv6_core(text: &[u8]) -> Result<[u8; 16], ()> {
    if text.is_empty() { return Err(()); }
    // simplified placeholder
    Err(())
}
