//! IPv4 地址解析模块
//!
//! 解析 IPv4 地址的 dotted-decimal 表示。

use crate::types::{UriIp4, UriError};

/// IPv4 解析器状态栈
struct Ip4Parser {
    stack_count: u8,
    stack_one: u8,
    stack_two: u8,
    stack_three: u8,
}

impl Ip4Parser {
    fn new() -> Self {
        Ip4Parser {
            stack_count: 0,
            stack_one: 0,
            stack_two: 0,
            stack_three: 0,
        }
    }

    fn push(&mut self, digit: u8) {
        match self.stack_count {
            0 => {
                self.stack_one = digit;
                self.stack_count = 1;
            }
            1 => {
                self.stack_two = digit;
                self.stack_count = 2;
            }
            2 => {
                self.stack_three = digit;
                self.stack_count = 3;
            }
            _ => {}
        }
    }

    fn stack_to_octet(&mut self) -> u8 {
        let octet = match self.stack_count {
            1 => self.stack_one,
            2 => self.stack_one * 10 + self.stack_two,
            3 => self.stack_one * 100 + self.stack_two * 10 + self.stack_three,
            _ => 0,
        };
        self.stack_count = 0;
        octet
    }
}

/// 解析 IPv4 地址字符串。
///
/// 返回四个 octet。输入必须完全消耗，否则返回 Syntax 错误。
pub fn parse_ip_four_address(input: &str) -> Result<UriIp4, UriError> {
    let bytes = input.as_bytes();
    let len = bytes.len();

    if len == 0 {
        return Err(UriError::Syntax);
    }

    let mut parser = Ip4Parser::new();
    let mut octets = [0u8; 4];
    let mut pos = 0;

    for octet_idx in 0..4 {
        if pos >= len {
            return Err(UriError::Syntax);
        }

        // 解析一个十进制八位组
        pos = parse_dec_octet(bytes, len, pos, &mut parser)?;

        // 复制 octet
        octets[octet_idx] = parser.stack_to_octet();

        if octet_idx < 3 {
            // 需要 '.'
            if pos >= len || bytes[pos] != b'.' {
                return Err(UriError::Syntax);
            }
            pos += 1;
        }
    }

    if pos != len {
        return Err(UriError::Syntax);
    }

    Ok(UriIp4 { data: octets })
}

/// 解析一个十进制八位组 [decOctet]
fn parse_dec_octet(bytes: &[u8], len: usize, pos: usize, parser: &mut Ip4Parser) -> Result<usize, UriError> {
    if pos >= len {
        return Err(UriError::Syntax);
    }

    match bytes[pos] {
        b'0' => {
            parser.push(0);
            return Ok(pos + 1);
        }
        b'1' => {
            parser.push(1);
            return parse_dec_octet_one(bytes, len, pos + 1, parser);
        }
        b'2' => {
            parser.push(2);
            return parse_dec_octet_two(bytes, len, pos + 1, parser);
        }
        b'3'..=b'9' => {
            let d = bytes[pos] - b'0';
            parser.push(d);
            return parse_dec_octet_three(bytes, len, pos + 1, parser);
        }
        _ => return Err(UriError::Syntax),
    };
}

/// [decOctetOne] -> ε | [DIGIT] [decOctetThree]
fn parse_dec_octet_one(bytes: &[u8], len: usize, pos: usize, parser: &mut Ip4Parser) -> Result<usize, UriError> {
    if pos >= len {
        return Ok(pos);
    }
    if bytes[pos].is_ascii_digit() {
        parser.push(bytes[pos] - b'0');
        return parse_dec_octet_three(bytes, len, pos + 1, parser);
    }
    Ok(pos)
}

/// [decOctetTwo] -> ε | '0'-'4' [decOctetThree] | '5' [decOctetFour] | '6'-'9'
fn parse_dec_octet_two(bytes: &[u8], len: usize, pos: usize, parser: &mut Ip4Parser) -> Result<usize, UriError> {
    if pos >= len {
        return Ok(pos);
    }
    match bytes[pos] {
        b'0'..=b'4' => {
            parser.push(bytes[pos] - b'0');
            parse_dec_octet_three(bytes, len, pos + 1, parser)
        }
        b'5' => {
            parser.push(5);
            parse_dec_octet_four(bytes, len, pos + 1, parser)
        }
        b'6'..=b'9' => {
            parser.push(bytes[pos] - b'0');
            Ok(pos + 1)
        }
        _ => Ok(pos),
    }
}

/// [decOctetThree] -> ε | [DIGIT]
fn parse_dec_octet_three(bytes: &[u8], len: usize, pos: usize, parser: &mut Ip4Parser) -> Result<usize, UriError> {
    if pos >= len {
        return Ok(pos);
    }
    if bytes[pos].is_ascii_digit() {
        parser.push(bytes[pos] - b'0');
        return Ok(pos + 1);
    }
    Ok(pos)
}

/// [decOctetFour] -> ε | '0'-'5'
fn parse_dec_octet_four(bytes: &[u8], len: usize, pos: usize, parser: &mut Ip4Parser) -> Result<usize, UriError> {
    if pos >= len {
        return Ok(pos);
    }
    match bytes[pos] {
        b'0'..=b'5' => {
            parser.push(bytes[pos] - b'0');
            Ok(pos + 1)
        }
        _ => Ok(pos),
    }
}
