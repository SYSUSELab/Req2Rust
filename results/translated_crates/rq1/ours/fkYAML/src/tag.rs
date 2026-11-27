use crate::error::Error;

#[derive(Debug, PartialEq, Eq, Clone)]
pub enum Tag {
    None,
    NonSpecific,
    Custom(String),
    Sequence,
    Mapping,
    Null,
    Boolean,
    Integer,
    Float,
    String,
}

impl std::fmt::Display for Tag {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Tag::None | Tag::NonSpecific => write!(f, ""),
            Tag::Custom(s) => write!(f, "{}", s),
            Tag::Sequence => write!(f, "!!seq"),
            Tag::Mapping => write!(f, "!!map"),
            Tag::Null => write!(f, "!!null"),
            Tag::Boolean => write!(f, "!!bool"),
            Tag::Integer => write!(f, "!!int"),
            Tag::Float => write!(f, "!!float"),
            Tag::String => write!(f, "!!str"),
        }
    }
}

pub struct TagResolver;

impl TagResolver {
    pub fn resolve(&self, tag: &str) -> Result<Tag, Error> {
        Ok(crate::resolve_tag(tag))
    }

    pub fn resolve_scalar(&self, scalar: &str) -> Result<Tag, Error> {
        Ok(crate::resolve_implicit_tag(scalar))
    }
}

pub fn resolve_tag(tag: &str) -> Tag {
    let trimmed = tag.trim();
    if trimmed.is_empty() {
        return Tag::None;
    }
    let type_name = if let Some(s) = trimmed.strip_prefix("!!") {
        s
    } else if let Some(s) = trimmed.strip_prefix('!') {
        s
    } else if let Some(s) = trimmed.strip_prefix("tag:yaml.org,2002:") {
        s
    } else {
        return Tag::Custom(tag.to_string());
    };
    match type_name {
        "null" => Tag::Null,
        "bool" => Tag::Boolean,
        "int" => Tag::Integer,
        "float" => Tag::Float,
        "str" => Tag::String,
        "seq" => Tag::Sequence,
        "map" => Tag::Mapping,
        _ => Tag::Custom(tag.to_string()),
    }
}

pub fn resolve_implicit_tag(scalar: &str) -> Tag {
    scan(scalar)
}

fn scan(s: &str) -> Tag {
    let bytes = s.as_bytes();
    if bytes.is_empty() {
        return Tag::String; // C++ scalar_scanner::scan returns STRING for empty input
    }
    let len = bytes.len();
    if len > 5 {
        return scan_possible_number_token(bytes, 0, len);
    }
    // literal checks for lengths <= 5, mirroring C++ scalar_scanner::scan
    match len {
        1 => {
            if bytes[0] == b'~' {
                return Tag::Null;
            }
        }
        4 => {
            let arr: &[u8; 4] = bytes.try_into().unwrap();
            match arr {
                b"null" | b"Null" | b"NULL" => return Tag::Null,
                b"true" | b"True" | b"TRUE" => return Tag::Boolean,
                b".inf" | b".Inf" | b".INF" | b".nan" | b".NaN" | b".NAN" => return Tag::Float,
                _ => {}
            }
        }
        5 => {
            let arr: &[u8; 5] = bytes.try_into().unwrap();
            match arr {
                b"false" | b"False" | b"FALSE" => return Tag::Boolean,
                b"+.inf" | b"+.Inf" | b"+.INF" | b"-.inf" | b"-.Inf" | b"-.INF" => return Tag::Float,
                _ => {}
            }
        }
        _ => {}
    }
    scan_possible_number_token(bytes, 0, len)
}

fn scan_possible_number_token(bytes: &[u8], offset: usize, len: usize) -> Tag {
    if len == 0 {
        return Tag::String;
    }
    let first = bytes[offset];
    match first {
        b'-' => if len > 1 { scan_negative_number(bytes, offset + 1, len - 1) } else { Tag::String },
        b'+' => if len > 1 { scan_decimal_number(bytes, offset + 1, len - 1) } else { Tag::String },
        b'.' => if len > 1 { scan_after_decimal_point(bytes, offset + 1, len - 1) } else { Tag::String },
        b'0' => if len > 1 { scan_after_zero_at_first(bytes, offset + 1, len - 1) } else { Tag::Integer },
        b'1'..=b'9' => if len > 1 { scan_decimal_number(bytes, offset + 1, len - 1) } else { Tag::Integer },
        _ => Tag::String,
    }
}

fn scan_negative_number(bytes: &[u8], offset: usize, len: usize) -> Tag {
    let first = bytes[offset];
    if is_digit(first) {
        if len > 1 { scan_decimal_number(bytes, offset + 1, len - 1) } else { Tag::Integer }
    } else if first == b'.' {
        if len > 1 { scan_after_decimal_point(bytes, offset + 1, len - 1) } else { Tag::String }
    } else {
        Tag::String
    }
}

fn scan_after_zero_at_first(bytes: &[u8], offset: usize, len: usize) -> Tag {
    let first = bytes[offset];
    if is_digit(first) {
        // a token consisting of the beginning '0' and some following numbers, e.g., `0123`, is not an integer
        Tag::String
    } else {
        match first {
            b'.' => if len > 1 { scan_after_decimal_point(bytes, offset + 1, len - 1) } else { Tag::Float },
            b'e' | b'E' => if len > 1 { scan_after_exponent(bytes, offset + 1, len - 1) } else { Tag::String },
            b'o' => if len > 1 { scan_octal_number(bytes, offset + 1, len - 1) } else { Tag::String },
            b'x' => if len > 1 { scan_hexadecimal_number(bytes, offset + 1, len - 1) } else { Tag::String },
            _ => Tag::String,
        }
    }
}

fn scan_decimal_number(bytes: &[u8], offset: usize, len: usize) -> Tag {
    let first = bytes[offset];
    if is_digit(first) {
        if len > 1 { scan_decimal_number(bytes, offset + 1, len - 1) } else { Tag::Integer }
    } else {
        match first {
            b'.' => if len > 1 { scan_after_decimal_point(bytes, offset + 1, len - 1) } else { Tag::Float },
            b'e' | b'E' => if len > 1 { scan_after_exponent(bytes, offset + 1, len - 1) } else { Tag::String },
            _ => Tag::String,
        }
    }
}

fn scan_after_decimal_point(bytes: &[u8], offset: usize, len: usize) -> Tag {
    let mut i = offset;
    let end = offset + len;
    loop {
        if i >= end {
            return Tag::Float; // all remaining chars were digits (never encountered non-digit)
        }
        let c = bytes[i];
        if is_digit(c) {
            i += 1;
            continue;
        }
        if c == b'e' || c == b'E' {
            let remaining = end - i;
            if remaining > 1 {
                return scan_after_exponent(bytes, i + 1, remaining - 1);
            }
        }
        return Tag::String;
    }
}

fn scan_after_exponent(bytes: &[u8], offset: usize, len: usize) -> Tag {
    if len == 0 {
        return Tag::String;
    }
    let mut i = offset;
    let first = bytes[i];
    if first == b'+' || first == b'-' {
        if len == 1 {
            return Tag::String;
        }
        i += 1;
    }
    let mut found_digit = false;
    while i < offset + len {
        let c = bytes[i];
        if is_digit(c) {
            found_digit = true;
            i += 1;
        } else {
            return Tag::String;
        }
    }
    if found_digit { Tag::Float } else { Tag::String }
}

fn scan_octal_number(bytes: &[u8], offset: usize, len: usize) -> Tag {
    if len == 0 {
        return Tag::String;
    }
    let first = bytes[offset];
    match first {
        b'0'..=b'7' => if len > 1 { scan_octal_number(bytes, offset + 1, len - 1) } else { Tag::Integer },
        _ => Tag::String,
    }
}

fn scan_hexadecimal_number(bytes: &[u8], offset: usize, len: usize) -> Tag {
    if len == 0 {
        return Tag::String;
    }
    let first = bytes[offset];
    if is_xdigit(first) {
        if len > 1 { scan_hexadecimal_number(bytes, offset + 1, len - 1) } else { Tag::Integer }
    } else {
        Tag::String
    }
}

fn is_digit(c: u8) -> bool {
    c.is_ascii_digit()
}

fn is_xdigit(c: u8) -> bool {
    c.is_ascii_hexdigit()
}
