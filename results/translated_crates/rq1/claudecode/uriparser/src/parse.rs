//! RFC 3986 URI 解析器
//!
//! 实现完整的 RFC 3986 URI 语法解析，包括：
//! - scheme, authority (userinfo, host, port)
//! - path (absolute, rootless, empty)
//! - query, fragment
//! - IPv4, IPv6, IPvFuture 主机地址

use crate::types::*;
use crate::ip4;

// ============================================================
// 字符集辅助函数
// ============================================================

fn is_digit(c: u8) -> bool { c.is_ascii_digit() }
fn is_hexdig(c: u8) -> bool { c.is_ascii_hexdigit() }
fn is_alpha(c: u8) -> bool { c.is_ascii_alphabetic() }
fn is_unreserved(c: u8) -> bool {
    is_alpha(c) || is_digit(c) || matches!(c, b'-' | b'.' | b'_' | b'~')
}
fn is_sub_delims(c: u8) -> bool {
    matches!(c, b'!' | b'$' | b'&' | b'\'' | b'(' | b')' | b'*' | b'+' | b',' | b';' | b'=')
}
fn is_pchar_without_percent(c: u8) -> bool {
    is_unreserved(c) || is_sub_delims(c) || matches!(c, b':' | b'@')
}
fn is_pchar(c: u8) -> bool {
    is_pchar_without_percent(c) || c == b'%'
}

/// 检查是否匹配字母或数字（用于 or-pattern 替代）
fn is_alpha_or_digit(c: u8) -> bool {
    is_alpha(c) || is_digit(c)
}

/// 检查是否匹配 sub_delims 或 unreserved
fn is_sub_delims_or_unreserved(c: u8) -> bool {
    is_sub_delims(c) || is_unreserved(c)
}

// ============================================================
// 解析器状态
// ============================================================

struct Parser<'a> {
    bytes: &'a [u8],
    pos: usize,
    uri: Uri,
    error_code: Option<UriError>,
    error_pos: Option<usize>,
}

impl<'a> Parser<'a> {
    fn new(input: &'a str) -> Self {
        Parser {
            bytes: input.as_bytes(),
            pos: 0,
            uri: Uri::default(),
            error_code: None,
            error_pos: None,
        }
    }

    fn len(&self) -> usize { self.bytes.len() }

    fn peek(&self) -> Option<u8> {
        if self.pos < self.len() { Some(self.bytes[self.pos]) } else { None }
    }

    fn advance(&mut self) {
        if self.pos < self.len() {
            self.pos += 1;
        }
    }

    fn slice(&self, start: usize, end: usize) -> &str {
        std::str::from_utf8(&self.bytes[start..end]).unwrap_or("")
    }

    fn stop_syntax(&mut self, error_pos: usize) {
        self.error_code = Some(UriError::Syntax);
        self.error_pos = Some(error_pos);
    }
}

// ============================================================
// 公共 API
// ============================================================

/// 解析单个 URI 字符串。
pub fn parse_uri_single(input: &str) -> Result<Uri, UriError> {
    parse_uri_single_ex(input)
}

/// 解析单个 URI 字符串（使用显式边界）。
pub fn parse_uri_single_ex(input: &str) -> Result<Uri, UriError> {
    let mut parser = Parser::new(input);
    parse_uri_reference(&mut parser);

    if let Some(code) = parser.error_code {
        return Err(code);
    }

    if parser.pos != parser.len() {
        return Err(UriError::Syntax);
    }

    Ok(parser.uri)
}

// ============================================================
// [uriReference] 入口规则
// ============================================================

fn parse_uri_reference(parser: &mut Parser) {
    if parser.pos >= parser.len() {
        return;
    }

    let c = parser.peek().unwrap();
    if is_alpha(c) {
        // 以字母开头 → 可能是 scheme
        let scheme_start = parser.pos;
        parser.advance();
        parse_segment_nz_nc_or_scheme2(parser, scheme_start);
    } else if is_digit(c) || is_sub_delims(c)
        || matches!(c, b'.' | b'_' | b'~' | b'-' | b'@')
    {
        // 以数字 / sub-delims / unreserved（非字母）开头 → 段开始
        let seg_start = parser.pos;
        parser.advance();
        parse_must_be_segment_nz_nc(parser, seg_start);
    } else if c == b'%' {
        let pct_start = parser.pos;
        if !parse_pct_encoded(parser) {
            return;
        }
        parse_must_be_segment_nz_nc(parser, pct_start);
    } else if c == b'/' {
        // 可能是 authority 或路径
        parser.advance();
        parse_part_helper_two(parser);
        parse_uri_tail(parser);
    } else {
        parse_uri_tail(parser);
    }
}

// ============================================================
// [segmentNzNcOrScheme2]
// ============================================================

fn parse_segment_nz_nc_or_scheme2(parser: &mut Parser, scheme_start: usize) {
    loop {
        if parser.pos >= parser.len() {
            // 到达末尾 → 整个内容是第一个路径段，不是 scheme
            push_path_segment(parser, scheme_start, parser.pos);
            return;
        }

        let c = parser.peek().unwrap();
        if matches!(c, b'.' | b'+' | b'-') || is_alpha_or_digit(c) {
            parser.advance();
        } else if c == b'%' {
            if !parse_pct_encoded(parser) {
                return;
            }
            parse_must_be_segment_nz_nc(parser, scheme_start);
            return;
        } else if matches!(c, b'!' | b'$' | b'&' | b'(' | b')' | b'*' | b','
            | b';' | b'@' | b'_' | b'~' | b'=' | b'\'')
        {
            parser.advance();
            parse_must_be_segment_nz_nc(parser, scheme_start);
            return;
        } else if c == b'/' {
            let slash_pos = parser.pos;
            parser.advance();
            parse_segment(parser);
            if parser.error_code.is_some() { return; }
            push_path_segment(parser, scheme_start, slash_pos);
            push_path_segment(parser, slash_pos + 1, parser.pos);
            parse_zero_more_slash_segs(parser);
            parse_uri_tail(parser);
            return;
        } else if c == b':' {
            // 冒号 → 确认这是一个 scheme（保持原始大小写）
            parser.uri.scheme = Some(parser.slice(scheme_start, parser.pos).to_string());
            parser.advance();
            parse_hier_part(parser);
            parse_uri_tail(parser);
            return;
        } else {
            // 其他字符 → 段结束
            push_path_segment(parser, scheme_start, parser.pos);
            parse_uri_tail(parser);
            return;
        }
    }
}

// ============================================================
// [mustBeSegmentNzNc]
// ============================================================

fn parse_must_be_segment_nz_nc(parser: &mut Parser, seg_start: usize) {
    loop {
        if parser.pos >= parser.len() {
            push_path_segment(parser, seg_start, parser.pos);
            return;
        }

        let c = parser.peek().unwrap();
        if c == b'%' {
            if !parse_pct_encoded(parser) { return; }
        } else if c == b'@' || is_sub_delims_or_unreserved(c) {
            parser.advance();
        } else if c == b'/' {
            let slash_pos = parser.pos;
            parser.advance();
            parse_segment(parser);
            if parser.error_code.is_some() { return; }
            push_path_segment(parser, seg_start, slash_pos);
            push_path_segment(parser, slash_pos + 1, parser.pos);
            parse_zero_more_slash_segs(parser);
            parse_uri_tail(parser);
            return;
        } else {
            push_path_segment(parser, seg_start, parser.pos);
            parse_uri_tail(parser);
            return;
        }
    }
}

// ============================================================
// [hierPart] → [pathRootless] | "/" [partHelperTwo]
// ============================================================

fn parse_hier_part(parser: &mut Parser) {
    if parser.pos >= parser.len() {
        return;
    }

    if is_pchar(parser.peek().unwrap()) {
        parse_path_rootless(parser);
    } else if parser.peek().unwrap() == b'/' {
        parser.advance();
        parse_part_helper_two(parser);
    }
}

// ============================================================
// [partHelperTwo] → [pathAbsNoLeadSlash] | "/" [authority] [pathAbsEmpty]
// ============================================================

fn parse_part_helper_two(parser: &mut Parser) {
    if parser.pos >= parser.len() {
        parser.uri.absolute_path = true;
        return;
    }

    if parser.peek().unwrap() == b'/' {
        parser.advance();
        parse_authority(parser);
        if parser.error_code.is_some() { return; }
        parse_path_abs_empty(parser);
        fix_empty_trail_segment(parser);
    } else {
        parser.uri.absolute_path = true;
        parse_path_abs_no_lead_slash(parser);
    }
}

// ============================================================
// [authority] → "[" [ipLit2] [authorityTwo] | [ownHostUserInfoNz]
// ============================================================

fn parse_authority(parser: &mut Parser) {
    if parser.pos >= parser.len() {
        // 空 host → 零长度注册名
        parser.uri.host_text = Some(String::new());
        parser.uri.host_data = HostData::RegName;
        return;
    }

    let c = parser.peek().unwrap();
    if c == b'[' {
        parser.advance();
        let host_start = parser.pos;
        parse_ip_lit2(parser);
        if parser.error_code.is_some() { return; }
        // host_text 包含 "[" 之后 "]" 之前的内容
        if parser.pos < parser.len() && parser.bytes[parser.pos] == b']' {
            parser.uri.host_text = Some(parser.slice(host_start, parser.pos).to_string());
        }
        if parser.pos < parser.len() && parser.bytes[parser.pos] == b']' {
            parser.advance(); // 跳过 ']'
        }
        parse_authority_two(parser);
    } else if is_pchar_without_percent(c) || c == b'%' {
        let user_info_start = parser.pos;
        parse_own_host_user_info_nz(parser, user_info_start);
    } else {
        // 空 host
        parser.uri.host_text = Some(String::new());
        parser.uri.host_data = HostData::RegName;
    }
}

// ============================================================
// [authorityTwo] → ":" [port] | ε
// ============================================================

fn parse_authority_two(parser: &mut Parser) {
    if parser.pos >= parser.len() {
        return;
    }

    if parser.peek().unwrap() == b':' {
        parser.advance();
        let port_start = parser.pos;
        parse_port(parser);
        parser.uri.port_text = Some(parser.slice(port_start, parser.pos).to_string());
    }
}

// ============================================================
// [ipLit2] → [ipFuture] "]" | [IPv6address2]
// ============================================================

fn parse_ip_lit2(parser: &mut Parser) {
    if parser.pos >= parser.len() {
        parser.stop_syntax(parser.pos);
        return;
    }

    let c = parser.peek().unwrap();
    if c == b'v' || c == b'V' {
        // IPvFuture
        parser.advance();
        parse_ip_future(parser);
    } else if c == b':' || c == b']' || is_hexdig(c) {
        // IPv6
        parse_ipv6_address2(parser);
    } else {
        parser.stop_syntax(parser.pos);
    }
}

// ============================================================
// [ipFuture] → "v" HEXDIG hexZero "." ipFutLoop
// ============================================================

fn parse_ip_future(parser: &mut Parser) {
    if parser.pos >= parser.len() || parser.pos + 1 >= parser.len() {
        parser.stop_syntax(parser.pos);
        return;
    }

    let ipf_start = parser.pos - 1; // 包含 'v'

    if !is_hexdig(parser.bytes[parser.pos]) {
        parser.stop_syntax(parser.pos);
        return;
    }
    parser.advance(); // 跳过一个 hexdig

    // [hexZero]
    parse_hex_zero(parser);

    if parser.pos >= parser.len() || parser.bytes[parser.pos] != b'.' {
        parser.stop_syntax(parser.pos);
        return;
    }
    parser.advance(); // 跳过 '.'

    // [ipFutLoop]
    let _loop_start = parser.pos;
    parse_ip_fut_loop(parser);
    if parser.error_code.is_some() { return; }

    let ipf_text = parser.slice(ipf_start, parser.pos).to_string();
    parser.uri.host_text = Some(ipf_text.clone());
    parser.uri.host_data = HostData::IpFuture(ipf_text);
}

fn parse_hex_zero(parser: &mut Parser) {
    while parser.pos < parser.len() && is_hexdig(parser.bytes[parser.pos]) {
        parser.advance();
    }
}

fn parse_ip_fut_loop(parser: &mut Parser) {
    let start = parser.pos;
    while parser.pos < parser.len() {
        let c = parser.bytes[parser.pos];
        if c == b':' || is_sub_delims_or_unreserved(c) {
            parser.advance();
        } else {
            break;
        }
    }
    if parser.pos == start {
        parser.stop_syntax(parser.pos);
    }
}

// ============================================================
// [IPv6address2] — 完整的 IPv6 地址解析器
// ============================================================

fn parse_ipv6_address2(parser: &mut Parser) {
    let mut zipper_ever = false;
    let mut quads_done = 0;
    let mut digit_count = 0;
    let mut digit_history = [0u8; 4];
    let mut ip4_octets_done = 0u8;
    let mut quads_after_zipper = [0u8; 14];
    let mut quads_after_zipper_count = 0;

    // 保存已写入前面 quad 的位置 — 使用临时数组
    let mut pre_zipper_quads: [u8; 14] = [0; 14];
    let mut pre_zipper_quads_count = 0;

    loop {
        if parser.pos >= parser.len() {
            parser.stop_syntax(parser.pos);
            return;
        }

        if ip4_octets_done > 0 {
            // IPv4 地址尾部
            loop {
                if parser.pos >= parser.len() {
                    parser.stop_syntax(parser.pos);
                    return;
                }

                let c = parser.bytes[parser.pos];
                if is_digit(c) {
                    if digit_count == 4 {
                        parser.stop_syntax(parser.pos);
                        return;
                    }
                    digit_history[digit_count] = c - b'0';
                    digit_count += 1;
                } else if c == b'.' {
                    if ip4_octets_done == 4 || digit_count == 0 || digit_count == 4 {
                        parser.stop_syntax(parser.pos);
                        return;
                    }
                    if !validate_ipv4_octet_inner(parser, &digit_history, digit_count) {
                        return;
                    }
                    digit_count = 0;
                    ip4_octets_done += 1;
                } else if c == b']' {
                    if ip4_octets_done != 3 || digit_count == 0 || digit_count == 4 {
                        parser.stop_syntax(parser.pos);
                        return;
                    }
                    if !validate_ipv4_octet_inner(parser, &digit_history, digit_count) {
                        return;
                    }

                    let mut ip6_data = [0u8; 16];
                    // 在前面复制 quad
                    let offset = 12 - 2 * quads_after_zipper_count;
                    ip6_data[offset..offset + 2 * quads_after_zipper_count]
                        .copy_from_slice(&quads_after_zipper[..2 * quads_after_zipper_count]);
                    // 在 offset 之前复制 pre-zipper quads
                    let pre_offset = 0;
                    ip6_data[pre_offset..pre_offset + 2 * pre_zipper_quads_count]
                        .copy_from_slice(&pre_zipper_quads[..2 * pre_zipper_quads_count]);
                    // 最后一个 octet
                    ip6_data[15] = get_octet_value(&digit_history, digit_count);

                    parser.uri.host_data = HostData::Ip6(UriIp6 { data: ip6_data });
                    parser.advance(); // 跳过 ']'
                    return;
                } else {
                    parser.stop_syntax(parser.pos);
                    return;
                }
                parser.advance();
            }
        }

        // 主 IPv6 循环
        let mut walking = true;
        let mut letter_among = false;

        while walking {
            if parser.pos >= parser.len() {
                parser.stop_syntax(parser.pos);
                return;
            }

            let c = parser.bytes[parser.pos];
            if matches!(c, b'a'..=b'f' | b'A'..=b'F') {
                letter_among = true;
                if digit_count == 4 {
                    parser.stop_syntax(parser.pos);
                    return;
                }
                digit_history[digit_count] = hexdig_to_int(c);
                digit_count += 1;
            } else if is_digit(c) {
                if digit_count == 4 {
                    parser.stop_syntax(parser.pos);
                    return;
                }
                digit_history[digit_count] = c - b'0';
                digit_count += 1;
            } else if c == b':' {
                let mut set_zipper = false;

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
                            &mut pre_zipper_quads[2 * pre_zipper_quads_count..],
                        );
                        pre_zipper_quads_count += 1;
                    }
                    quads_done += 1;
                    digit_count = 0;
                }
                letter_among = false;

                if quads_done >= 8 - (if zipper_ever { 1 } else { 0 }) {
                    parser.stop_syntax(parser.pos);
                    return;
                }

                // 检查 "::"
                if parser.pos + 1 >= parser.len() {
                    parser.stop_syntax(parser.pos);
                    return;
                }
                if parser.bytes[parser.pos + 1] == b':' {
                    parser.advance(); // 跳过第二个 ':'
                    if zipper_ever {
                        parser.stop_syntax(parser.pos);
                        return;
                    }
                    set_zipper = true;
                    // 检查 ":::"
                    if parser.pos + 1 < parser.len() && parser.bytes[parser.pos + 1] == b':' {
                        parser.stop_syntax(parser.pos + 1);
                        return;
                    }
                } else if quads_done == 0
                    || (parser.pos + 1 < parser.len() && parser.bytes[parser.pos + 1] == b']')
                {
                    parser.stop_syntax(parser.pos);
                    return;
                }

                if set_zipper {
                    zipper_ever = true;
                }
            } else if c == b'.' {
                if (quads_done + (if zipper_ever { 1 } else { 0 }) > 6)
                    || (!zipper_ever && quads_done < 6)
                    || letter_among
                    || digit_count == 0
                    || digit_count == 4
                {
                    parser.stop_syntax(parser.pos);
                    return;
                }
                if !validate_ipv4_octet_inner(parser, &digit_history, digit_count) {
                    return;
                }

                digit_count = 0;
                ip4_octets_done = 1;
                walking = false;
            } else if c == b']' {
                // 结束
                if !zipper_ever && !(quads_done == 7 && digit_count > 0) {
                    parser.stop_syntax(parser.pos);
                    return;
                }

                let mut ip6_data = [0u8; 16];

                if digit_count > 0 {
                    if zipper_ever {
                        if quads_done >= 7 {
                            parser.stop_syntax(parser.pos);
                            return;
                        }
                        write_quad_to_double_byte(
                            &digit_history, digit_count,
                            &mut quads_after_zipper[2 * quads_after_zipper_count..],
                        );
                        quads_after_zipper_count += 1;
                    } else {
                        write_quad_to_double_byte(
                            &digit_history, digit_count,
                            &mut pre_zipper_quads[2 * pre_zipper_quads_count..],
                        );
                        pre_zipper_quads_count += 1;
                    }
                }

                // 复制 pre-zipper quads
                let pre_end = 2 * pre_zipper_quads_count;
                ip6_data[..pre_end].copy_from_slice(&pre_zipper_quads[..pre_end]);

                // 复制 after-zipper quads 到末尾
                let offset = 16 - 2 * quads_after_zipper_count;
                ip6_data[offset..offset + 2 * quads_after_zipper_count]
                    .copy_from_slice(&quads_after_zipper[..2 * quads_after_zipper_count]);

                parser.uri.host_data = HostData::Ip6(UriIp6 { data: ip6_data });
                parser.advance(); // 跳过 ']'
                return;
            } else {
                parser.stop_syntax(parser.pos);
                return;
            }
            parser.advance();
        }
    }
}

fn validate_ipv4_octet_inner(parser: &mut Parser, digits: &[u8], count: usize) -> bool {
    if count > 1 && digits[0] == 0 {
        // 前导零
        parser.stop_syntax(parser.pos - count);
        return false;
    }
    if count == 3 {
        let val = 100u16 * digits[0] as u16 + 10u16 * digits[1] as u16 + digits[2] as u16;
        if val > 255 {
            parser.stop_syntax(parser.pos);
            return false;
        }
    }
    true
}

fn hexdig_to_int(c: u8) -> u8 {
    match c {
        b'0'..=b'9' => c - b'0',
        b'a'..=b'f' => 10 + c - b'a',
        b'A'..=b'F' => 10 + c - b'A',
        _ => 0,
    }
}

fn write_quad_to_double_byte(hex_digits: &[u8], digit_count: usize, output: &mut [u8]) {
    match digit_count {
        1 => { output[0] = 0; output[1] = hex_digits[0]; }
        2 => { output[0] = 0; output[1] = 16 * hex_digits[0] + hex_digits[1]; }
        3 => { output[0] = hex_digits[0]; output[1] = 16 * hex_digits[1] + hex_digits[2]; }
        4 => { output[0] = 16 * hex_digits[0] + hex_digits[1]; output[1] = 16 * hex_digits[2] + hex_digits[3]; }
        _ => {}
    }
}

// ============================================================
// [ownHostUserInfoNz] → userinfo 或 host
// ============================================================

fn parse_own_host_user_info_nz(parser: &mut Parser, user_info_start: usize) {
    let mut had_content = false;
    loop {
        if parser.pos >= parser.len() {
            break;
        }
        let c = parser.bytes[parser.pos];
        if c == b'%' || is_sub_delims_or_unreserved(c) {
            had_content = true;
            parse_pct_sub_unres(parser);
            if parser.error_code.is_some() { return; }
        } else if c == b':' {
            // ':' 在 userinfo 中是允许的（如 "user:pass"）
            had_content = true;
            parser.advance();
        } else {
            break;
        }
    }

    if parser.pos < parser.len() {
        let c = parser.bytes[parser.pos];
        if c == b':' {
            // host:port 形式但没有 userinfo 的 '@'
            // 实际上是 host:port
            let host_str = parser.slice(user_info_start, parser.pos).to_string();
            // 尝试解析为 IPv4
            if let Ok(ip4) = ip4::parse_ip_four_address(&host_str) {
                parser.uri.host_data = HostData::Ip4(ip4);
            } else {
                parser.uri.host_data = HostData::RegName;
            }
            parser.uri.host_text = Some(host_str);
            parser.advance(); // 跳过 ':'
            let port_start = parser.pos;
            parse_port(parser);
            parser.uri.port_text = Some(parser.slice(port_start, parser.pos).to_string());
            return;
        } else if c == b'@' {
            // userinfo@host
            parser.uri.user_info = Some(parser.slice(user_info_start, parser.pos).to_string());
            parser.advance(); // 跳过 '@'
            parse_own_host(parser);
            return;
        }
    }

    if !had_content && parser.pos == user_info_start {
        parser.stop_syntax(parser.pos);
        return;
    }

    // 没有 '@' → 全部是 host
    let host_string = parser.slice(user_info_start, parser.pos).to_string();
    if let Ok(ip4) = ip4::parse_ip_four_address(&host_string) {
        parser.uri.host_data = HostData::Ip4(ip4);
    } else {
        parser.uri.host_data = HostData::RegName;
    }
    parser.uri.host_text = Some(host_string);
}

// ============================================================
// [ownHost] → "[" [ipLit2] [authorityTwo] | [ownHost2]
// ============================================================

fn parse_own_host(parser: &mut Parser) {
    if parser.pos >= parser.len() {
        return;
    }

    if parser.peek().unwrap() == b'[' {
        parser.advance();
        let host_start = parser.pos;
        parse_ip_lit2(parser);
        if parser.error_code.is_some() { return; }
        if parser.pos < parser.len() && parser.bytes[parser.pos] == b']' {
            parser.uri.host_text = Some(parser.slice(host_start, parser.pos).to_string());
            parser.advance();
        }
        parse_authority_two(parser);
    } else {
        parse_own_host2(parser);
    }
}

fn parse_own_host2(parser: &mut Parser) {
    let host_start = parser.pos;
    loop {
        if parser.pos >= parser.len() {
            break;
        }
        let c = parser.bytes[parser.pos];
        if c == b'%' || is_sub_delims_or_unreserved(c) {
            parse_pct_sub_unres(parser);
            if parser.error_code.is_some() { return; }
        } else {
            break;
        }
    }
    let host_end = parser.pos;
    let host_str = parser.slice(host_start, host_end).to_string();
    // 尝试解析为 IPv4
    if let Ok(ip4) = ip4::parse_ip_four_address(&host_str) {
        parser.uri.host_data = HostData::Ip4(ip4);
    } else {
        parser.uri.host_data = HostData::RegName;
    }
    parser.uri.host_text = Some(host_str);
    parse_authority_two(parser);
}

// ============================================================
// [port] → DIGIT*
// ============================================================

fn parse_port(parser: &mut Parser) {
    while parser.pos < parser.len() && is_digit(parser.bytes[parser.pos]) {
        parser.advance();
    }
}

// ============================================================
// [pathRootless] → [segmentNz] [zeroMoreSlashSegs]
// ============================================================

fn parse_path_rootless(parser: &mut Parser) {
    let seg_start = parser.pos;
    parse_segment_nz(parser);
    if parser.error_code.is_some() { return; }
    push_path_segment(parser, seg_start, parser.pos);
    parse_zero_more_slash_segs(parser);
}

// ============================================================
// [pathAbsEmpty] → ("/" [segment])*
// ============================================================

fn parse_path_abs_empty(parser: &mut Parser) {
    loop {
        if parser.pos >= parser.len() {
            return;
        }
        if parser.bytes[parser.pos] == b'/' {
            parser.advance();
            let seg_start = parser.pos;
            parse_segment(parser);
            if parser.error_code.is_some() { return; }
            push_path_segment(parser, seg_start, parser.pos);
        } else {
            return;
        }
    }
}

// ============================================================
// [pathAbsNoLeadSlash] → [segmentNz] [zeroMoreSlashSegs] | ε
// ============================================================

fn parse_path_abs_no_lead_slash(parser: &mut Parser) {
    if parser.pos >= parser.len() {
        return;
    }

    if is_pchar(parser.bytes[parser.pos]) {
        let seg_start = parser.pos;
        parse_segment_nz(parser);
        if parser.error_code.is_some() { return; }
        push_path_segment(parser, seg_start, parser.pos);
        parse_zero_more_slash_segs(parser);
    }
}

// ============================================================
// [zeroMoreSlashSegs] → ("/" [segment])*
// ============================================================

fn parse_zero_more_slash_segs(parser: &mut Parser) {
    loop {
        if parser.pos >= parser.len() {
            return;
        }
        if parser.bytes[parser.pos] == b'/' {
            parser.advance();
            let seg_start = parser.pos;
            parse_segment(parser);
            if parser.error_code.is_some() { return; }
            push_path_segment(parser, seg_start, parser.pos);
        } else {
            return;
        }
    }
}

// ============================================================
// [segment] → [pchar]*
// ============================================================

fn parse_segment(parser: &mut Parser) {
    loop {
        if parser.pos >= parser.len() {
            return;
        }
        if is_pchar(parser.bytes[parser.pos]) {
            parse_pchar(parser);
            if parser.error_code.is_some() { return; }
        } else {
            return;
        }
    }
}

// ============================================================
// [segmentNz] → [pchar] [segment]
// ============================================================

fn parse_segment_nz(parser: &mut Parser) {
    parse_pchar(parser);
    if parser.error_code.is_some() { return; }
    parse_segment(parser);
}

// ============================================================
// [pchar] → "%" HEXDIG HEXDIG | pchar-without-percent
// ============================================================

fn parse_pchar(parser: &mut Parser) {
    if parser.pos >= parser.len() {
        parser.stop_syntax(parser.pos);
        return;
    }

    if parser.bytes[parser.pos] == b'%' {
        parse_pct_encoded(parser);
    } else if is_pchar_without_percent(parser.bytes[parser.pos]) {
        parser.advance();
    } else {
        parser.stop_syntax(parser.pos);
    }
}

// ============================================================
// [pctEncoded] → "%" HEXDIG HEXDIG
// ============================================================

fn parse_pct_encoded(parser: &mut Parser) -> bool {
    if parser.pos + 2 >= parser.len() {
        parser.stop_syntax(parser.pos);
        return false;
    }
    if parser.bytes[parser.pos] != b'%' {
        parser.stop_syntax(parser.pos);
        return false;
    }
    if !is_hexdig(parser.bytes[parser.pos + 1]) {
        parser.stop_syntax(parser.pos + 1);
        return false;
    }
    if !is_hexdig(parser.bytes[parser.pos + 2]) {
        parser.stop_syntax(parser.pos + 2);
        return false;
    }
    parser.pos += 3;
    true
}

// ============================================================
// [pctSubUnres] → [pctEncoded] | sub-delims | unreserved
// ============================================================

fn parse_pct_sub_unres(parser: &mut Parser) {
    if parser.pos >= parser.len() {
        parser.stop_syntax(parser.pos);
        return;
    }

    let c = parser.bytes[parser.pos];
    if c == b'%' {
        parse_pct_encoded(parser);
    } else if is_sub_delims_or_unreserved(c) {
        parser.advance();
    } else {
        parser.stop_syntax(parser.pos);
    }
}

// ============================================================
// [queryFrag] → ([pchar] | "/" | "?")*
// ============================================================

fn parse_query_frag(parser: &mut Parser) {
    loop {
        if parser.pos >= parser.len() {
            return;
        }
        let c = parser.bytes[parser.pos];
        if is_pchar(c) {
            parse_pchar(parser);
            if parser.error_code.is_some() { return; }
        } else if c == b'/' || c == b'?' {
            parser.advance();
        } else {
            return;
        }
    }
}

// ============================================================
// [uriTail] → "#" [queryFrag] | "?" [queryFrag] [uriTailTwo] | ε
// ============================================================

fn parse_uri_tail(parser: &mut Parser) {
    if parser.pos >= parser.len() {
        return;
    }

    match parser.bytes[parser.pos] {
        b'#' => {
            parser.advance();
            let frag_start = parser.pos;
            parse_query_frag(parser);
            parser.uri.fragment = Some(parser.slice(frag_start, parser.pos).to_string());
        }
        b'?' => {
            parser.advance();
            let query_start = parser.pos;
            parse_query_frag(parser);
            parser.uri.query = Some(parser.slice(query_start, parser.pos).to_string());
            parse_uri_tail_two(parser);
        }
        _ => {}
    }
}

// ============================================================
// [uriTailTwo] → "#" [queryFrag] | ε
// ============================================================

fn parse_uri_tail_two(parser: &mut Parser) {
    if parser.pos >= parser.len() {
        return;
    }

    if parser.bytes[parser.pos] == b'#' {
        parser.advance();
        let frag_start = parser.pos;
        parse_query_frag(parser);
        parser.uri.fragment = Some(parser.slice(frag_start, parser.pos).to_string());
    }
}

// ============================================================
// 路径段操作
// ============================================================

fn push_path_segment(parser: &mut Parser, start: usize, end: usize) {
    let seg = parser.slice(start, end).to_string();
    parser.uri.path_segments.push(seg);
}

fn fix_empty_trail_segment(parser: &mut Parser) {
    if !parser.uri.absolute_path
        && !parser.uri.has_host()
        && parser.uri.path_segments.len() == 1
        && parser.uri.path_segments[0].is_empty()
    {
        parser.uri.path_segments.clear();
    }
}

// ============================================================
// get_octet_value 辅助函数
// ============================================================

fn get_octet_value(digits: &[u8], count: usize) -> u8 {
    match count {
        1 => digits[0],
        2 => 10 * digits[0] + digits[1],
        _ => 100 * digits[0] + 10 * digits[1] + digits[2],
    }
}
