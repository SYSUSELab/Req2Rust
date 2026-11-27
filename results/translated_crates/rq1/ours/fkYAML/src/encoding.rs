pub struct YamlEscaper;

impl YamlEscaper {
    pub fn escape(&self, input: &str) -> String {
        crate::encoding::escape(input)
    }

    pub fn unescape(&self, input: &str) -> Option<String> {
        crate::encoding::unescape(input)
    }
}

pub fn needs_escaping(s: &str) -> bool {
    s.contains(|c: char| c.is_ascii_control() || c == '\"' || c == '\\' || !c.is_ascii())
}

pub fn escape(input: &str) -> String {
    let mut result = String::with_capacity(input.len());
    for c in input.chars() {
        match c {
            '\\' => result.push_str("\\\\"),
            '"' => result.push_str("\\\""),
            '\x00' => result.push_str("\\0"),
            '\x07' => result.push_str("\\a"),
            '\x08' => result.push_str("\\b"),
            '\t' => result.push_str("\\t"),
            '\n' => result.push_str("\\n"),
            '\x0B' => result.push_str("\\v"),
            '\x0C' => result.push_str("\\f"),
            '\r' => result.push_str("\\r"),
            '\x1B' => result.push_str("\\e"),
            c if c.is_ascii_control() => result.push_str(&unicode_escape(c)),
            c if !c.is_ascii() => result.push_str(&unicode_escape(c)),
            _ => result.push(c),
        }
    }
    result
}

fn unescape(input: &str) -> Option<String> {
    let mut output = String::with_capacity(input.len());
    let mut chars = input.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            let next = chars.next()?;
            match next {
                '0' => output.push('\x00'),
                'a' => output.push('\x07'),
                'b' => output.push('\x08'),
                't' => output.push('\t'),
                'n' => output.push('\n'),
                'v' => output.push('\x0B'),
                'f' => output.push('\x0C'),
                'r' => output.push('\r'),
                'e' => output.push('\x1B'),
                '\\' => output.push('\\'),
                '"' => output.push('"'),
                'u' => {
                    let mut buf = String::with_capacity(4);
                    for _ in 0..4 {
                        buf.push(chars.next()?);
                    }
                    let n = u32::from_str_radix(&buf, 16).ok()?;
                    if !is_valid_unicode_scalar(n) {
                        return None;
                    }
                    output.push(char::from_u32(n)?);
                }
                'U' => {
                    let mut buf = String::with_capacity(8);
                    for _ in 0..8 {
                        buf.push(chars.next()?);
                    }
                    let n = u32::from_str_radix(&buf, 16).ok()?;
                    if !is_valid_unicode_scalar(n) {
                        return None;
                    }
                    output.push(char::from_u32(n)?);
                }
                _ => return None,
            }
        } else {
            output.push(c);
        }
    }
    Some(output)
}

fn unicode_escape(c: char) -> String {
    let n = c as u32;
    if n <= 0xFFFF {
        format!("\\u{:04X}", n)
    } else {
        format!("\\U{:08X}", n)
    }
}

fn is_valid_unicode_scalar(n: u32) -> bool {
    matches!(n, 0x0000..=0xD7FF | 0xE000..=0x10FFFF)
}

pub mod utf {
    pub fn encode_utf8(code: u32) -> Vec<u8> {
        if let Some(c) = std::char::from_u32(code) {
            let mut buf = [0u8; 4];
            let s = c.encode_utf8(&mut buf);
            s.as_bytes().to_vec()
        } else {
            Vec::new()
        }
    }

    pub fn decode_utf8(bytes: &[u8]) -> Option<char> {
        if bytes.is_empty() {
            return None;
        }
        let first = bytes[0];
        let len = if first < 0x80 {
            1
        } else if (first & 0xE0) == 0xC0 {
            2
        } else if (first & 0xF0) == 0xE0 {
            3
        } else if (first & 0xF8) == 0xF0 {
            4
        } else {
            return None;
        };
        if bytes.len() < len {
            return None;
        }
        let seq = &bytes[..len];
        match std::str::from_utf8(seq) {
            Ok(s) => s.chars().next(),
            Err(_) => None,
        }
    }

    pub fn utf16_to_utf8(code: u16) -> Vec<u8> {
        if (0xD800..=0xDFFF).contains(&code) {
            return Vec::new();
        }
        if let Some(c) = std::char::from_u32(code as u32) {
            let mut buf = [0u8; 4];
            let s = c.encode_utf8(&mut buf);
            s.as_bytes().to_vec()
        } else {
            Vec::new()
        }
    }

    pub fn utf32_to_utf8(code: u32) -> Vec<u8> {
        encode_utf8(code)
    }

    pub fn validate_utf8(bytes: &[u8]) -> bool {
        let mut i = 0;
        while i < bytes.len() {
            let rest = &bytes[i..];
            match decode_utf8(rest) {
                Some(c) => i += c.len_utf8(),
                None => return false,
            }
        }
        true
    }
}

pub mod uri {
    fn is_unreserved(c: char) -> bool {
        matches!(c, 'A'..='Z' | 'a'..='z' | '0'..='9' | '-' | '_' | '.' | '~')
    }

    pub fn encode_uri(input: &str) -> String {
        let mut result = String::new();
        for ch in input.chars() {
            if is_unreserved(ch) {
                result.push(ch);
            } else {
                let mut buf = [0u8; 4];
                let encoded = ch.encode_utf8(&mut buf);
                for byte in encoded.bytes() {
                    use std::fmt::Write;
                    write!(&mut result, "%{:02X}", byte).unwrap();
                }
            }
        }
        result
    }

    pub fn decode_uri(input: &str) -> Option<String> {
        let bytes = input.as_bytes();
        let mut decoded = Vec::with_capacity(bytes.len());
        let mut i = 0;
        while i < bytes.len() {
            if bytes[i] == b'%' {
                if i + 2 >= bytes.len() {
                    return None;
                }
                let hi = bytes[i + 1];
                let lo = bytes[i + 2];
                if !hi.is_ascii_hexdigit() || !lo.is_ascii_hexdigit() {
                    return None;
                }
                let hi_val = if hi >= b'A' {
                    hi - b'A' + 10
                } else if hi >= b'a' {
                    hi - b'a' + 10
                } else {
                    hi - b'0'
                };
                let lo_val = if lo >= b'A' {
                    lo - b'A' + 10
                } else if lo >= b'a' {
                    lo - b'a' + 10
                } else {
                    lo - b'0'
                };
                let byte = (hi_val << 4) | lo_val;
                decoded.push(byte);
                i += 3;
            } else {
                decoded.push(bytes[i]);
                i += 1;
            }
        }
        String::from_utf8(decoded).ok()
    }
}
