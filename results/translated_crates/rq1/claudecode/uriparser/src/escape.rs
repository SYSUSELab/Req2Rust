//! 百分号编解码模块
//!
//! 实现 RFC 3986 百分号编码（转义）和解码（反转义），
//! 包括换行归一化和空格/加号转换。

/// 判断字符是否属于 unreserved 集合
fn is_unreserved(ch: char) -> bool {
    matches!(ch,
        'a'..='z' | 'A'..='Z' | '0'..='9' | '-' | '.' | '_' | '~'
    )
}

/// 将十六进制数字字符转为 0-15 的整数值
fn hexdig_to_int(hexdig: char) -> u8 {
    match hexdig {
        '0'..='9' => (hexdig as u8) - b'0',
        'a'..='f' => 10 + (hexdig as u8) - b'a',
        'A'..='F' => 10 + (hexdig as u8) - b'A',
        _ => 0,
    }
}

/// 将 0-15 的值转为十六进制字母
fn hex_to_letter(value: u8, uppercase: bool) -> char {
    match value {
        0..=9 => (b'0' + value) as char,
        10 => if uppercase { 'A' } else { 'a' },
        11 => if uppercase { 'B' } else { 'b' },
        12 => if uppercase { 'C' } else { 'c' },
        13 => if uppercase { 'D' } else { 'd' },
        14 => if uppercase { 'E' } else { 'e' },
        _ => if uppercase { 'F' } else { 'f' },
    }
}

/// 对字符串进行百分号编码。
///
/// - `space_to_plus`: 将空格 ' ' 编码为 '+' 而非 "%20"
/// - `normalize_breaks`: 将 CR/LF 归一化为 "%0D%0A"
///
/// 输出缓冲区应至少为输入的 3 倍（不归一化换行时）或 6 倍大小。
pub fn escape(input: &str, space_to_plus: bool, normalize_breaks: bool) -> String {
    let mut output = String::with_capacity(input.len() * 3);
    let mut prev_was_cr = false;

    for ch in input.chars() {
        match ch {
            '\0' => {
                break;
            }
            ' ' => {
                if space_to_plus {
                    output.push('+');
                } else {
                    output.push_str("%20");
                }
                prev_was_cr = false;
            }
            c if is_unreserved(c) => {
                output.push(c);
                prev_was_cr = false;
            }
            '\n' => {
                if normalize_breaks {
                    if !prev_was_cr {
                        output.push_str("%0D%0A");
                    }
                } else {
                    output.push_str("%0A");
                }
                prev_was_cr = false;
            }
            '\r' => {
                if normalize_breaks {
                    output.push_str("%0D%0A");
                } else {
                    output.push_str("%0D");
                }
                prev_was_cr = true;
            }
            other => {
                let code = other as u32;
                if code <= 0xFF {
                    // 百分号编码，使用大写字母（RFC 3986 section 2.1 推荐）
                    output.push('%');
                    output.push(hex_to_letter(((code >> 4) & 0x0f) as u8, true));
                    output.push(hex_to_letter((code & 0x0f) as u8, true));
                } else {
                    // 对多字节字符进行逐字节编码
                    let bytes = [code as u8];
                    for &b in &bytes {
                        output.push('%');
                        output.push(hex_to_letter((b >> 4) & 0x0f, true));
                        output.push(hex_to_letter(b & 0x0f, true));
                    }
                }
                prev_was_cr = false;
            }
        }
    }

    output
}

/// 原地进行百分号解码（使用默认选项：不转换 '+'，不转换换行）。
pub fn unescape_in_place(input: &str) -> String {
    unescape_in_place_ex(input, false, super::BreakConversion::DontTouch)
}

/// 原地进行百分号解码（带选项）。
///
/// - `plus_to_space`: 将 '+' 转换为 ' '
/// - `break_conversion`: 指定换行转换模式
pub fn unescape_in_place_ex(
    input: &str,
    plus_to_space: bool,
    break_conversion: super::BreakConversion,
) -> String {
    let mut output = String::with_capacity(input.len());
    let bytes = input.as_bytes();
    let len = bytes.len();
    let mut i = 0;
    let mut prev_was_cr = false;

    while i < len {
        match bytes[i] {
            b'%' => {
                if i + 2 < len && is_hexdig(bytes[i + 1]) && is_hexdig(bytes[i + 2]) {
                    let left = hexdig_to_int(bytes[i + 1] as char);
                    let right = hexdig_to_int(bytes[i + 2] as char);
                    let code = 16 * left + right;
                    match code {
                        10 => {
                            // LF
                            match break_conversion {
                                super::BreakConversion::ToLf => {
                                    if !prev_was_cr {
                                        output.push(10 as char);
                                    }
                                }
                                super::BreakConversion::ToCrLf => {
                                    if !prev_was_cr {
                                        output.push(13 as char);
                                        output.push(10 as char);
                                    }
                                }
                                super::BreakConversion::ToCr => {
                                    if !prev_was_cr {
                                        output.push(13 as char);
                                    }
                                }
                                super::BreakConversion::DontTouch => {
                                    output.push(10 as char);
                                }
                            }
                            prev_was_cr = false;
                        }
                        13 => {
                            // CR
                            match break_conversion {
                                super::BreakConversion::ToLf => {
                                    output.push(10 as char);
                                }
                                super::BreakConversion::ToCrLf => {
                                    output.push(13 as char);
                                    output.push(10 as char);
                                }
                                super::BreakConversion::ToCr => {
                                    output.push(13 as char);
                                }
                                super::BreakConversion::DontTouch => {
                                    output.push(13 as char);
                                }
                            }
                            prev_was_cr = true;
                        }
                        _ => {
                            output.push(code as char);
                            prev_was_cr = false;
                        }
                    }
                    i += 3;
                } else if i + 1 < len {
                    output.push(bytes[i] as char);
                    output.push(bytes[i + 1] as char);
                    i += 2;
                    prev_was_cr = false;
                } else {
                    output.push(bytes[i] as char);
                    i += 1;
                    prev_was_cr = false;
                }
            }
            b'+' => {
                if plus_to_space {
                    output.push(' ');
                } else {
                    output.push('+');
                }
                i += 1;
                prev_was_cr = false;
            }
            _ => {
                output.push(bytes[i] as char);
                i += 1;
                prev_was_cr = false;
            }
        }
    }

    output
}

fn is_hexdig(b: u8) -> bool {
    b.is_ascii_hexdigit()
}
