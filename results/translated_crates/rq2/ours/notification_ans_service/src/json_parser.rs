use std::collections::HashMap;

#[derive(Debug, Clone)]
pub enum Value {
    Null,
    Bool(bool),
    Number(f64),
    String(String),
    Array(Vec<Value>),
    Object(HashMap<String, Value>),
}

impl Value {
    pub fn get(&self, key: &str) -> Option<&Value> {
        match self {
            Value::Object(map) => map.get(key),
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Value::String(s) => Some(s.as_str()),
            _ => None,
        }
    }

    pub fn as_i64(&self) -> Option<i64> {
        match self {
            Value::Number(n) => {
                let v = *n as i64;
                if (v as f64) == *n { Some(v) } else { None }
            }
            _ => None,
        }
    }

    pub fn as_u64(&self) -> Option<u64> {
        match self {
            Value::Number(n) => {
                if *n >= 0.0 && *n <= u64::MAX as f64 {
                    let v = *n as u64;
                    if (v as f64) == *n { Some(v) } else { None }
                } else {
                    None
                }
            }
            _ => None,
        }
    }

    pub fn as_array(&self) -> Option<&Vec<Value>> {
        match self {
            Value::Array(a) => Some(a),
            _ => None,
        }
    }

    pub fn as_object(&self) -> Option<&HashMap<String, Value>> {
        match self {
            Value::Object(m) => Some(m),
            _ => None,
        }
    }

    pub fn pointer(&self, pointer: &str) -> Option<&Value> {
        let tokens: Vec<&str> = pointer.split('/').filter(|s| !s.is_empty()).collect();
        let mut current = self;
        for token in tokens {
            if token == "" {
                continue;
            }
            current = match current {
                Value::Object(map) => map.get(token)?,
                _ => return None,
            };
        }
        Some(current)
    }

    pub fn clone(&self) -> Self {
        match self {
            Value::Null => Value::Null,
            Value::Bool(b) => Value::Bool(*b),
            Value::Number(n) => Value::Number(*n),
            Value::String(s) => Value::String(s.clone()),
            Value::Array(arr) => Value::Array(arr.clone()),
            Value::Object(map) => Value::Object(map.clone()),
        }
    }
}

// Minimal JSON parser supporting objects, arrays, strings, numbers, booleans, null.
pub fn from_str(s: &str) -> Result<Value, String> {
    let mut chars = s.chars().peekable();
    let val = parse_value(&mut chars)?;
    // optionally consume trailing whitespace
    skip_whitespace(&mut chars);
    if chars.peek().is_some() {
        return Err(format!("unexpected trailing characters after JSON value"));
    }
    Ok(val)
}

fn skip_whitespace<I: Iterator<Item = char>>(chars: &mut std::iter::Peekable<I>) {
    while chars.peek().map_or(false, |ch| ch.is_ascii_whitespace()) {
        chars.next();
    }
}

fn parse_value<I: Iterator<Item = char>>(chars: &mut std::iter::Peekable<I>) -> Result<Value, String> {
    skip_whitespace(chars);
    match chars.peek() {
        Some('{') => parse_object(chars),
        Some('[') => parse_array(chars),
        Some('"') => parse_string(chars).map(Value::String),
        Some('t') | Some('f') => parse_bool(chars).map(Value::Bool),
        Some('n') => parse_null(chars),
        Some(ch) if *ch == '-' || ch.is_ascii_digit() => parse_number(chars).map(Value::Number),
        Some(ch) => Err(format!("unexpected character '{}'", ch)),
        None => Err("unexpected end of input".into()),
    }
}

fn parse_object<I: Iterator<Item = char>>(chars: &mut std::iter::Peekable<I>) -> Result<Value, String> {
    consume(chars, '{')?;
    let mut map = HashMap::new();
    loop {
        skip_whitespace(chars);
        if let Some(&'}') = chars.peek() {
            chars.next();
            break;
        }
        if !map.is_empty() {
            consume(chars, ',')?;
            skip_whitespace(chars);
            if let Some(&'}') = chars.peek() {
                chars.next();
                break;
            }
        }
        // key
        let key = parse_string(chars)?;
        consume(chars, ':')?;
        let val = parse_value(chars)?;
        map.insert(key, val);
    }
    Ok(Value::Object(map))
}

fn parse_array<I: Iterator<Item = char>>(chars: &mut std::iter::Peekable<I>) -> Result<Value, String> {
    consume(chars, '[')?;
    let mut arr = vec![];
    loop {
        skip_whitespace(chars);
        if let Some(&']') = chars.peek() {
            chars.next();
            break;
        }
        if !arr.is_empty() {
            consume(chars, ',')?;
            skip_whitespace(chars);
            if let Some(&']') = chars.peek() {
                chars.next();
                break;
            }
        }
        let val = parse_value(chars)?;
        arr.push(val);
    }
    Ok(Value::Array(arr))
}

fn parse_string<I: Iterator<Item = char>>(chars: &mut std::iter::Peekable<I>) -> Result<String, String> {
    consume(chars, '"')?;
    let mut s = String::new();
    while let Some(&ch) = chars.peek() {
        if ch == '\\' {
            chars.next(); // consume '\\'
            match chars.next() {
                Some('"') => s.push('"'),
                Some('\\') => s.push('\\'),
                Some('n') => s.push('\n'),
                Some('r') => s.push('\r'),
                Some('t') => s.push('\t'),
                Some('u') => {
                    // skip unicode escape
                    for _ in 0..4 {
                        chars.next();
                    }
                    s.push('?');
                }
                Some(c) => s.push(c),
                None => return Err("unexpected end of string escape".into()),
            }
        } else if ch == '"' {
            chars.next();
            return Ok(s);
        } else if ch.is_control() {
            return Err("control character in string".into());
        } else {
            s.push(ch);
            chars.next();
        }
    }
    Err("unexpected end of string".into())
}

fn parse_number<I: Iterator<Item = char>>(chars: &mut std::iter::Peekable<I>) -> Result<f64, String> {
    let mut num_str = String::new();
    // negative sign
    if chars.peek() == Some(&'-') {
        num_str.push('-');
        chars.next();
    }
    // integer part
    if let Some('0') = chars.peek() {
        num_str.push('0');
        chars.next();
        // after leading zero, only decimal or exponent allowed
        if chars.peek().map_or(false, |ch| ch.is_ascii_digit()) {
            return Err("leading zero not allowed".into());
        }
    } else {
        let mut has_digit = false;
        while chars.peek().map_or(false, |ch| ch.is_ascii_digit()) {
            num_str.push(chars.next().unwrap());
            has_digit = true;
        }
        if !has_digit {
            return Err("missing digits in number".into());
        }
    }
    // fractional part
    if chars.peek() == Some(&'.') {
        num_str.push('.');
        chars.next();
        let mut has_digit = false;
        while chars.peek().map_or(false, |ch| ch.is_ascii_digit()) {
            num_str.push(chars.next().unwrap());
            has_digit = true;
        }
        if !has_digit {
            return Err("missing fractional digits".into());
        }
    }
    // exponent part
    if chars.peek() == Some(&'e') || chars.peek() == Some(&'E') {
        num_str.push(chars.next().unwrap());
        if let Some(&ch) = chars.peek() {
            if ch == '+' || ch == '-' {
                num_str.push(chars.next().unwrap());
            }
        }
        let mut has_digit = false;
        while chars.peek().map_or(false, |ch| ch.is_ascii_digit()) {
            num_str.push(chars.next().unwrap());
            has_digit = true;
        }
        if !has_digit {
            return Err("missing exponent digits".into());
        }
    }
    num_str.parse::<f64>().map_err(|e| format!("invalid number '{}': {}", num_str, e))
}

fn parse_bool<I: Iterator<Item = char>>(chars: &mut std::iter::Peekable<I>) -> Result<bool, String> {
    skip_whitespace(chars);
    if chars.peek() == Some(&'t') {
        if expect_word(chars, "true") {
            return Ok(true);
        }
    } else if chars.peek() == Some(&'f') {
        if expect_word(chars, "false") {
            return Ok(false);
        }
    }
    Err("invalid boolean".into())
}

fn parse_null<I: Iterator<Item = char>>(chars: &mut std::iter::Peekable<I>) -> Result<Value, String> {
    if expect_word(chars, "null") {
        Ok(Value::Null)
    } else {
        Err("invalid null".into())
    }
}

fn expect_word<I: Iterator<Item = char>>(chars: &mut std::iter::Peekable<I>, word: &str) -> bool {
    for c in word.chars() {
        if chars.peek() != Some(&c) {
            return false;
        }
        chars.next();
    }
    true
}

fn consume<I: Iterator<Item = char>>(chars: &mut std::iter::Peekable<I>, expected: char) -> Result<(), String> {
    skip_whitespace(chars);
    match chars.next() {
        Some(ch) if ch == expected => Ok(()),
        Some(ch) => Err(format!("expected '{}', found '{}'", expected, ch)),
        None => Err(format!("expected '{}', but end of input", expected)),
    }
}
