//! IPv6 地址解析模块
//!
//! 解析 IPv6 地址的文本表示，支持压缩零（"::"）和内嵌 IPv4。

use crate::types::{UriIp6, UriError};

/// 将十六进制数字字符转为 0-15 的整数值
fn hexdig_to_int(c: u8) -> u8 {
    match c {
        b'0'..=b'9' => c - b'0',
        b'a'..=b'f' => 10 + c - b'a',
        b'A'..=b'F' => 10 + c - b'A',
        _ => 0,
    }
}

/// 将十六进制数字组（1-4 个）写入两个字节
fn write_quad_to_double_byte(hex_digits: &[u8], digit_count: usize, output: &mut [u8]) {
    match digit_count {
        1 => {
            output[0] = 0;
            output[1] = hex_digits[0];
        }
        2 => {
            output[0] = 0;
            output[1] = 16 * hex_digits[0] + hex_digits[1];
        }
        3 => {
            output[0] = hex_digits[0];
            output[1] = 16 * hex_digits[1] + hex_digits[2];
        }
        4 => {
            output[0] = 16 * hex_digits[0] + hex_digits[1];
            output[1] = 16 * hex_digits[2] + hex_digits[3];
        }
        _ => {}
    }
}

/// 解析 IPv6 地址字符串。
///
/// 返回 16 字节的 IPv6 地址。输入必须完全消耗，否则返回 Syntax 错误。
pub fn parse_ip_six_address(input: &str) -> Result<UriIp6, UriError> {
    let bytes = input.as_bytes();
    let len = bytes.len();

    if len == 0 {
        return Err(UriError::Syntax);
    }

    let mut data = [0u8; 16];
    let mut zipper_ever = false;
    let mut quads_done = 0;
    let mut digit_count = 0;
    let mut digit_history = [0u8; 4];
    let mut quads_after_zipper = [0u8; 14];
    let mut quads_after_zipper_count = 0;
    let mut ip4_octets_done = 0;
    let mut pos = 0;

    while pos < len {
        // 检查是否进入 IPv4 部分
        if ip4_octets_done > 0 {
            // 解析剩余的 IPv4 地址
            let _pos = parse_ipv4_tail(bytes, len, pos, &mut data, &mut digit_history,
                &mut digit_count, &mut ip4_octets_done,
                &mut quads_after_zipper, quads_after_zipper_count)?;
            // 修复：在 IPv4 之前复制缺失的 quad
            let offset = 16 - 4 - 2 * quads_after_zipper_count;
            data[offset..offset + 2 * quads_after_zipper_count]
                .copy_from_slice(&quads_after_zipper[..2 * quads_after_zipper_count]);
            return Ok(UriIp6 { data });
        }

        match bytes[pos] {
            b'a'..=b'f' | b'A'..=b'F' => {
                if digit_count == 4 {
                    return Err(UriError::Syntax);
                }
                digit_history[digit_count] = hexdig_to_int(bytes[pos]);
                digit_count += 1;
                pos += 1;
            }
            b'0'..=b'9' => {
                if digit_count == 4 {
                    return Err(UriError::Syntax);
                }
                digit_history[digit_count] = bytes[pos] - b'0';
                digit_count += 1;
                pos += 1;
            }
            b':' => {
                if digit_count > 0 {
                    if zipper_ever {
                        write_quad_to_double_byte(
                            &digit_history, digit_count,
                            &mut quads_after_zipper[2 * quads_after_zipper_count..],
                        );
                        quads_after_zipper_count += 1;
                    } else {
                        write_quad_to_double_byte(
                            &digit_history, digit_count,
                            &mut data[2 * quads_done..],
                        );
                    }
                    quads_done += 1;
                    digit_count = 0;
                }

                if quads_done >= 8 - (if zipper_ever { 1 } else { 0 }) {
                    return Err(UriError::Syntax);
                }

                // 检查 "::"
                if pos + 1 < len && bytes[pos + 1] == b':' {
                    pos += 1;
                    if zipper_ever {
                        return Err(UriError::Syntax); // "::.+::"
                    }

                    let reset_offset = 2 * (quads_done + (if digit_count > 0 { 1 } else { 0 }));
                    for i in reset_offset..16 {
                        data[i] = 0;
                    }
                    zipper_ever = true;

                    // 检查 ":::"
                    if pos + 1 < len && bytes[pos + 1] == b':' {
                        return Err(UriError::Syntax);
                    }
                } else if quads_done == 0 || (pos + 1 < len && bytes[pos + 1] == b']') {
                    return Err(UriError::Syntax);
                }
                pos += 1;
            }
            b'.' => {
                let has_letters = digit_history[..digit_count].iter().any(|&d| d > 9);
                if (quads_done + (if zipper_ever { 1 } else { 0 }) > 6)
                    || (!zipper_ever && quads_done < 6)
                    || has_letters
                    || digit_count == 0
                    || digit_count == 4
                {
                    return Err(UriError::Syntax);
                }

                // 复制第一个 IPv4 octet
                data[12] = get_octet_value(&digit_history, digit_count);
                digit_count = 0;

                // 切换到 IPv4 循环
                ip4_octets_done = 1;
                pos += 1;
            }
            _ => {
                return Err(UriError::Syntax);
            }
        }
    }

    // 到达末尾但没有 ']' — 对于公用的 parse_ip_six_address，这是可以的
    // 但如果还有未消耗的数据需要处理
    if digit_count > 0 && quads_done < 8 {
        if zipper_ever {
            if quads_done >= 7 {
                return Err(UriError::Syntax);
            }
            write_quad_to_double_byte(
                &digit_history, digit_count,
                &mut quads_after_zipper[2 * quads_after_zipper_count..],
            );
            quads_after_zipper_count += 1;
        } else {
            write_quad_to_double_byte(
                &digit_history, digit_count,
                &mut data[2 * quads_done..],
            );
        }
    }

    // 复制缺失的 quad 到末尾
    let offset = 16 - 2 * quads_after_zipper_count;
    data[offset..offset + 2 * quads_after_zipper_count]
        .copy_from_slice(&quads_after_zipper[..2 * quads_after_zipper_count]);

    Ok(UriIp6 { data })
}

/// 获取 octet 的值（1-3 位十进制数）
fn get_octet_value(digits: &[u8], count: usize) -> u8 {
    match count {
        1 => digits[0],
        2 => 10 * digits[0] + digits[1],
        _ => 100 * digits[0] + 10 * digits[1] + digits[2],
    }
}

/// 解析 IPv6 末尾嵌入的 IPv4 地址
fn parse_ipv4_tail(
    bytes: &[u8], len: usize, mut pos: usize,
    data: &mut [u8; 16],
    digit_history: &mut [u8; 4],
    digit_count: &mut usize,
    ip4_octets_done: &mut usize,
    quads_after_zipper: &mut [u8; 14],
    quads_after_zipper_count: usize,
) -> Result<usize, UriError> {
    loop {
        if pos >= len {
            return Err(UriError::Syntax);
        }

        match bytes[pos] {
            b'0'..=b'9' => {
                if *digit_count == 4 {
                    return Err(UriError::Syntax);
                }
                digit_history[*digit_count] = bytes[pos] - b'0';
                *digit_count += 1;
            }
            b'.' => {
                if *ip4_octets_done == 4 || *digit_count == 0 || *digit_count == 4 {
                    return Err(UriError::Syntax);
                }
                if *digit_count > 1 && digit_history[0] == 0 {
                    // 前导零
                    return Err(UriError::Syntax);
                }
                if *digit_count == 3 {
                    let val = 100 * digit_history[0] as u16
                        + 10 * digit_history[1] as u16
                        + digit_history[2] as u16;
                    if val > 255 {
                        return Err(UriError::Syntax);
                    }
                }

                let octet_idx = 16 - 4 + *ip4_octets_done;
                data[octet_idx] = get_octet_value(digit_history, *digit_count);
                *digit_count = 0;
                *ip4_octets_done += 1;
            }
            _ => {
                // 可能是 ']' 或结束 — 在 parse_ipv6address2 的语境中
                // 但我们在这里假定这应该是最后一个 octet 的结束
                if *ip4_octets_done != 3 || *digit_count == 0 || *digit_count == 4 {
                    return Err(UriError::Syntax);
                }
                if *digit_count > 1 && digit_history[0] == 0 {
                    return Err(UriError::Syntax);
                }
                if *digit_count == 3 {
                    let val = 100 * digit_history[0] as u16
                        + 10 * digit_history[1] as u16
                        + digit_history[2] as u16;
                    if val > 255 {
                        return Err(UriError::Syntax);
                    }
                }

                // 复制最后一个 IPv4 octet
                data[15] = get_octet_value(digit_history, *digit_count);

                // 在 IPv4 之前复制缺失的 quad
                let offset = 16 - 4 - 2 * quads_after_zipper_count;
                data[offset..offset + 2 * quads_after_zipper_count]
                    .copy_from_slice(&quads_after_zipper[..2 * quads_after_zipper_count]);

                return Ok(pos);
            }
        }
        pos += 1;
    }
}
