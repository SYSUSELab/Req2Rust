// YAML 词法分析器，负责将输入字符流转化为 token
// 所属模块: parser, 对应 fkYAML 的 lexical_analyzer + input_adapter
#![allow(dead_code)] // 保留未来使用的字段和方法

use crate::error::ParseError;

/// 词法 token 类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)]
pub enum TokenType {
    // 文档标记
    YamlVersionDirective,
    TagDirective,
    EndOfDirectives,   // ---
    EndOfDocument,      // ...

    // 结构标记
    SequenceBlockPrefix, // - (块序列条目)
    SequenceFlowBegin,   // [
    SequenceFlowEnd,     // ]
    MappingFlowBegin,    // {
    MappingFlowEnd,      // }
    KeySeparator,        // :
    ValueSeparator,      // ,
    ExplicitKeyPrefix,   // ?

    // 标量
    PlainScalar,
    SingleQuotedScalar,
    DoubleQuotedScalar,
    BlockLiteralScalar,  // |
    BlockFoldedScalar,   // >

    // 节点属性
    AnchorPrefix,  // &
    TagPrefix,     // !
    AliasPrefix,   // *

    // 特殊
    EndOfBuffer,
    Invalid,
}

/// 词法 token，包含类型和字符串值。
#[derive(Debug, Clone)]
pub struct Token {
    pub token_type: TokenType,
    pub value: String,
    pub line: u32,
    pub column: u32,
}

/// 块标量头部信息（用于 | 和 >）。
#[derive(Debug, Clone, Default)]
pub struct BlockScalarHeader {
    pub chomping: ChompingIndicator,
    pub indent: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChompingIndicator {
    Clip,  // 默认：保留最后的换行，去除末尾空行
    Strip, // -: 去除最后的换行和所有末尾空行
    Keep,  // +: 保留最后的换行和所有末尾空行
}

impl Default for ChompingIndicator {
    fn default() -> Self {
        ChompingIndicator::Clip
    }
}

/// 词法分析器：将 YAML 文本转化为 token 流。
#[allow(dead_code)]
pub struct Lexer<'a> {
    /// 输入字符流
    input: &'a [u8],
    /// 当前位置
    pos: usize,
    /// 当前行号（从 0 开始）
    line: u32,
    /// 当前列号（从 0 开始）
    column: u32,
    /// 上一个 token 的起始列
    last_token_begin_pos: u32,
    /// 已处理的行数
    lines_processed: u32,
    /// 是否在文档指令区域
    in_document_state: bool,
    /// 是否在流上下文中（[] 或 {} 内）
    in_flow_context: bool,
    /// 当前块标量头部
    block_scalar_header: BlockScalarHeader,
    /// YAML 版本字符串缓存
    yaml_version: String,
    /// 标签句柄缓存
    tag_handle: String,
    /// 标签前缀缓存
    tag_prefix: String,
}

impl<'a> Lexer<'a> {
    /// 创建新的词法分析器。
    pub fn new(input: &'a str) -> Self {
        Lexer {
            input: input.as_bytes(),
            pos: 0,
            line: 0,
            column: 0,
            last_token_begin_pos: 0,
            lines_processed: 0,
            in_document_state: false,
            in_flow_context: false,
            block_scalar_header: BlockScalarHeader::default(),
            yaml_version: String::new(),
            tag_handle: String::new(),
            tag_prefix: String::new(),
        }
    }

    /// 返回已处理的行数。
    pub fn lines_processed(&self) -> u32 {
        self.lines_processed
    }

    /// 返回上一个 token 的起始位置（列）。
    pub fn last_token_begin_pos(&self) -> u32 {
        self.last_token_begin_pos
    }

    /// 设置是否在文档指令状态。
    pub fn set_document_state(&mut self, state: bool) {
        self.in_document_state = state;
    }

    /// 设置是否在流上下文状态。
    pub fn set_flow_context(&mut self, state: bool) {
        self.in_flow_context = state;
    }

    /// 获取 YAML 版本字符串。
    pub fn yaml_version(&self) -> &str {
        &self.yaml_version
    }

    /// 获取标签句柄。
    pub fn tag_handle(&self) -> &str {
        &self.tag_handle
    }

    /// 获取标签前缀。
    pub fn tag_prefix(&self) -> &str {
        &self.tag_prefix
    }

    /// 获取块标量头部。
    pub fn block_scalar_header(&self) -> &BlockScalarHeader {
        &self.block_scalar_header
    }

    /// 获取下一个 token。
    pub fn next_token(&mut self) -> Result<Token, crate::error::Error> {
        self.skip_whitespace_and_comments();
        self.last_token_begin_pos = self.column;
        self.lines_processed = self.line;

        if self.pos >= self.input.len() {
            return Ok(Token {
                token_type: TokenType::EndOfBuffer,
                value: String::new(),
                line: self.line,
                column: self.column,
            });
        }

        let ch = self.peek();

        match ch {
            b'\n' | b'\r' => {
                self.advance_line();
                self.next_token()
            }
            b'-' => self.lex_dash(),
            b'[' => {
                self.advance();
                Ok(self.make_token(TokenType::SequenceFlowBegin, "["))
            }
            b']' => {
                self.advance();
                Ok(self.make_token(TokenType::SequenceFlowEnd, "]"))
            }
            b'{' => {
                self.advance();
                Ok(self.make_token(TokenType::MappingFlowBegin, "{"))
            }
            b'}' => {
                self.advance();
                Ok(self.make_token(TokenType::MappingFlowEnd, "}"))
            }
            b',' => {
                self.advance();
                Ok(self.make_token(TokenType::ValueSeparator, ","))
            }
            b':' => {
                self.advance();
                // 检查是否后面跟空格或换行（作为键值分隔符）
                Ok(self.make_token(TokenType::KeySeparator, ":"))
            }
            b'?' => {
                self.advance();
                if self.peek() == b' ' {
                    self.advance();
                }
                Ok(self.make_token(TokenType::ExplicitKeyPrefix, "?"))
            }
            b'&' => {
                self.advance();
                let anchor = self.lex_anchor_name()?;
                Ok(self.make_token(TokenType::AnchorPrefix, &anchor))
            }
            b'*' => {
                self.advance();
                let alias = self.lex_anchor_name()?;
                Ok(self.make_token(TokenType::AliasPrefix, &alias))
            }
            b'!' => self.lex_exclamation(),
            b'%' => self.lex_directive(),
            b'|' => {
                self.advance();
                self.lex_block_scalar_header(TokenType::BlockLiteralScalar);
                Ok(self.make_token(TokenType::BlockLiteralScalar, "|"))
            }
            b'>' => {
                self.advance();
                self.lex_block_scalar_header(TokenType::BlockFoldedScalar);
                Ok(self.make_token(TokenType::BlockFoldedScalar, ">"))
            }
            b'\'' => self.lex_single_quoted_scalar(),
            b'"' => self.lex_double_quoted_scalar(),
            b'.' => self.lex_dots(),
            _ => self.lex_plain_scalar_or_invalid(),
        }
    }

    // ---- 内部辅助方法 ----

    fn make_token(&self, token_type: TokenType, value: &str) -> Token {
        Token {
            token_type,
            value: value.to_string(),
            line: self.line,
            column: self.last_token_begin_pos,
        }
    }

    fn peek(&self) -> u8 {
        if self.pos < self.input.len() {
            self.input[self.pos]
        } else {
            0
        }
    }

    fn peek_at(&self, offset: usize) -> u8 {
        let p = self.pos + offset;
        if p < self.input.len() {
            self.input[p]
        } else {
            0
        }
    }

    fn advance(&mut self) -> u8 {
        if self.pos >= self.input.len() {
            return 0;
        }
        let ch = self.input[self.pos];
        self.pos += 1;
        self.column += 1;
        ch
    }

    fn advance_line(&mut self) {
        if self.pos < self.input.len() && self.input[self.pos] == b'\r' {
            self.pos += 1;
        }
        if self.pos < self.input.len() && self.input[self.pos] == b'\n' {
            self.pos += 1;
        }
        self.line += 1;
        self.column = 0;
    }

    fn skip_whitespace_and_comments(&mut self) {
        loop {
            while self.pos < self.input.len() && self.peek() == b' ' {
                self.advance();
            }
            if self.pos < self.input.len() && self.peek() == b'#' {
                // 跳过注释直到行尾
                while self.pos < self.input.len() && self.peek() != b'\n' && self.peek() != b'\r' {
                    self.advance();
                }
            } else if self.pos < self.input.len() && (self.peek() == b'\n' || self.peek() == b'\r') {
                self.advance_line();
            } else {
                break;
            }
        }
    }

    fn skip_to_line_end(&mut self) {
        while self.pos < self.input.len() && self.peek() != b'\n' && self.peek() != b'\r' {
            self.advance();
        }
    }

    /// 判断字符是否为合法的锚点/别名名称字符。
    fn is_anchor_char(ch: u8) -> bool {
        ch.is_ascii_alphanumeric() || ch == b'-' || ch == b'_' || ch == b'.' || ch == b'/'
    }

    fn lex_anchor_name(&mut self) -> Result<String, crate::error::Error> {
        let mut name = String::new();
        while self.pos < self.input.len() && Self::is_anchor_char(self.peek()) {
            name.push(self.advance() as char);
        }
        if name.is_empty() {
            return Err(ParseError::new("Empty anchor name", self.line, self.column).into());
        }
        Ok(name)
    }

    fn lex_dash(&mut self) -> Result<Token, crate::error::Error> {
        self.advance(); // consume '-'
        if self.peek() == b'-' {
            self.advance();
            if self.peek() == b'-' {
                self.advance();
                return Ok(self.make_token(TokenType::EndOfDocument, "---"));
            }
            // "--" 不是有效 token
            return Err(ParseError::new("Invalid token '--'", self.line, self.column).into());
        }
        // 检查 "- " 模式（块序列条目）
        if self.peek() == b' ' || self.peek() == b'\n' || self.peek() == b'\r' || self.pos >= self.input.len() {
            if self.peek() == b' ' {
                self.advance(); // consume space
            }
            return Ok(self.make_token(TokenType::SequenceBlockPrefix, "-"));
        }
        // 否则是普通标量的一部分
        let mut scalar = String::from("-");
        self.lex_plain_scalar_rest(&mut scalar);
        Ok(self.make_token(TokenType::PlainScalar, &scalar))
    }

    fn lex_exclamation(&mut self) -> Result<Token, crate::error::Error> {
        self.advance(); // consume '!'
        if self.peek() == b'!' {
            // !! 标签前缀
            self.advance();
            let tag = self.lex_tag_body();
            let full = format!("!!{}", tag);
            return Ok(self.make_token(TokenType::TagPrefix, &full));
        }
        if self.peek() == b'<' {
            // !<...> 逐字标签
            self.advance();
            let mut tag = String::new();
            while self.pos < self.input.len() && self.peek() != b'>' {
                tag.push(self.advance() as char);
            }
            if self.pos < self.input.len() {
                self.advance(); // consume '>'
            }
            let full = format!("!<{}>", tag);
            return Ok(self.make_token(TokenType::TagPrefix, &full));
        }
        // !tag 命名标签
        let tag = self.lex_tag_body();
        let full = format!("!{}", tag);
        Ok(self.make_token(TokenType::TagPrefix, &full))
    }

    fn lex_tag_body(&mut self) -> String {
        let mut tag = String::new();
        while self.pos < self.input.len() && !self.peek().is_ascii_whitespace()
            && self.peek() != b',' && self.peek() != b']' && self.peek() != b'}'
            && self.peek() != b'#' && self.peek() != b'\n' && self.peek() != b'\r'
        {
            tag.push(self.advance() as char);
        }
        tag
    }

    fn lex_directive(&mut self) -> Result<Token, crate::error::Error> {
        self.advance(); // consume '%'
        let mut keyword = String::new();
        while self.pos < self.input.len() && !self.peek().is_ascii_whitespace() {
            keyword.push(self.advance() as char);
        }

        match keyword.as_str() {
            "YAML" => {
                self.skip_whitespace_and_comments();
                let mut version = String::new();
                while self.pos < self.input.len() && !self.peek().is_ascii_whitespace() && self.peek() != b'\n' && self.peek() != b'\r' && self.peek() != b'#' {
                    version.push(self.advance() as char);
                }
                self.yaml_version = version;
                Ok(self.make_token(TokenType::YamlVersionDirective, &self.yaml_version.clone()))
            }
            "TAG" => {
                self.skip_whitespace_and_comments();
                let mut handle = String::new();
                while self.pos < self.input.len() && !self.peek().is_ascii_whitespace() && self.peek() != b'\n' && self.peek() != b'\r' {
                    handle.push(self.advance() as char);
                }
                self.tag_handle = handle;

                self.skip_whitespace_and_comments();
                let mut prefix = String::new();
                while self.pos < self.input.len() && !self.peek().is_ascii_whitespace() && self.peek() != b'\n' && self.peek() != b'\r' && self.peek() != b'#' {
                    prefix.push(self.advance() as char);
                }
                self.tag_prefix = prefix;

                Ok(self.make_token(TokenType::TagDirective, &self.tag_prefix))
            }
            _ => Ok(self.make_token(TokenType::Invalid, &keyword)),
        }
    }

    fn lex_block_scalar_header(&mut self, _token_type: TokenType) {
        let mut header = BlockScalarHeader::default();

        // 检查 chomping 指示符
        match self.peek() {
            b'+' => {
                header.chomping = ChompingIndicator::Keep;
                self.advance();
            }
            b'-' => {
                header.chomping = ChompingIndicator::Strip;
                self.advance();
            }
            _ => {}
        }

        // 检查缩进指示符
        if self.peek().is_ascii_digit() {
            let mut indent_str = String::new();
            while self.pos < self.input.len() && self.peek().is_ascii_digit() {
                indent_str.push(self.advance() as char);
            }
            header.indent = indent_str.parse().unwrap_or(0);
        }

        self.block_scalar_header = header;
    }

    fn lex_single_quoted_scalar(&mut self) -> Result<Token, crate::error::Error> {
        self.advance(); // consume opening '
        let mut value = String::new();
        loop {
            match self.peek() {
                b'\'' => {
                    self.advance();
                    if self.peek() == b'\'' {
                        // 转义的单引号 ''
                        value.push('\'');
                        self.advance();
                    } else {
                        // 结束引号
                        break;
                    }
                }
                0 | b'\n' | b'\r' => {
                    return Err(ParseError::new(
                        "Unterminated single-quoted scalar",
                        self.line,
                        self.column,
                    ).into());
                }
                ch => {
                    value.push(ch as char);
                    self.advance();
                }
            }
        }
        Ok(self.make_token(TokenType::SingleQuotedScalar, &value))
    }

    fn lex_double_quoted_scalar(&mut self) -> Result<Token, crate::error::Error> {
        self.advance(); // consume opening "
        let mut value = String::new();
        loop {
            match self.peek() {
                b'"' => {
                    self.advance();
                    break;
                }
                b'\\' => {
                    self.advance(); // consume backslash
                    self.lex_escape_sequence(&mut value)?;
                }
                0 | b'\n' | b'\r' => {
                    return Err(ParseError::new(
                        "Unterminated double-quoted scalar",
                        self.line,
                        self.column,
                    ).into());
                }
                ch => {
                    value.push(ch as char);
                    self.advance();
                }
            }
        }
        Ok(self.make_token(TokenType::DoubleQuotedScalar, &value))
    }

    fn lex_escape_sequence(&mut self, output: &mut String) -> Result<(), crate::error::Error> {
        match self.peek() {
            b'0' => { self.advance(); output.push('\0'); }
            b'a' => { self.advance(); output.push('\x07'); }
            b'b' => { self.advance(); output.push('\x08'); }
            b't' | b'\t' => { self.advance(); output.push('\t'); }
            b'n' => { self.advance(); output.push('\n'); }
            b'v' => { self.advance(); output.push('\x0b'); }
            b'f' => { self.advance(); output.push('\x0c'); }
            b'r' => { self.advance(); output.push('\r'); }
            b'e' => { self.advance(); output.push('\x1b'); }
            b' ' => { self.advance(); output.push(' '); }
            b'"' => { self.advance(); output.push('"'); }
            b'/' => { self.advance(); output.push('/'); }
            b'\\' => { self.advance(); output.push('\\'); }
            b'N' => { self.advance(); }  // 下一个换行符将被跳过
            b'_' => { self.advance(); }  // 不间断空格
            b'L' => { self.advance(); }  // 行分隔符
            b'P' => { self.advance(); }  // 段落分隔符
            b'x' => {
                self.advance();
                let hex = self.lex_hex_bytes(2)?;
                output.push(hex as u8 as char);
            }
            b'u' => {
                self.advance();
                let codepoint = self.lex_hex_bytes(4)?;
                output.push(char::from_u32(codepoint).unwrap_or('\u{FFFD}'));
            }
            b'U' => {
                self.advance();
                let codepoint = self.lex_hex_bytes(8)?;
                output.push(char::from_u32(codepoint).unwrap_or('\u{FFFD}'));
            }
            b'\n' | b'\r' => {
                self.advance_line();
                // 跳过后续空白
                while self.pos < self.input.len() && self.peek().is_ascii_whitespace() && self.peek() != b'\n' && self.peek() != b'\r' {
                    self.advance();
                }
            }
            _ => {
                // 未知转义序列，保留原样
                let ch = self.advance();
                output.push('\\');
                output.push(ch as char);
            }
        }
        Ok(())
    }

    fn lex_hex_bytes(&mut self, count: usize) -> Result<u32, crate::error::Error> {
        let mut value: u32 = 0;
        for _ in 0..count {
            let ch = self.peek();
            let digit = match ch {
                b'0'..=b'9' => ch - b'0',
                b'a'..=b'f' => ch - b'a' + 10,
                b'A'..=b'F' => ch - b'A' + 10,
                _ => return Err(ParseError::new(
                    "Invalid hex digit in escape sequence",
                    self.line,
                    self.column,
                ).into()),
            };
            value = (value << 4) | digit as u32;
            self.advance();
        }
        Ok(value)
    }

    fn lex_dots(&mut self) -> Result<Token, crate::error::Error> {
        // 检查是否为 "..."
        if self.peek_at(1) == b'.' && self.peek_at(2) == b'.' {
            self.advance(); // consume first '.'
            self.advance(); // consume second '.'
            self.advance(); // consume third '.'
            return Ok(self.make_token(TokenType::EndOfDocument, "..."));
        }
        // 不是文档结束标记，作为普通标量处理
        let mut scalar = String::from(".");
        self.lex_plain_scalar_rest(&mut scalar);
        Ok(self.make_token(TokenType::PlainScalar, &scalar))
    }

    fn lex_plain_scalar_or_invalid(&mut self) -> Result<Token, crate::error::Error> {
        let mut scalar = String::new();
        self.lex_plain_scalar_rest(&mut scalar);

        if scalar.is_empty() {
            return Err(ParseError::new(
                &format!("Unexpected character: '{}'", self.peek() as char),
                self.line,
                self.column,
            ).into());
        }

        // 检查是否为特殊关键字
        let token_type = match scalar.as_str() {
            "null" | "NULL" | "Null" | "~" => {
                if self.is_plain_scalar_terminated() {
                    // 这将被解析器处理为 null — 但我们先保留为标量让解析器判断
                    TokenType::PlainScalar
                } else {
                    TokenType::PlainScalar
                }
            }
            "true" | "True" | "TRUE" | "false" | "False" | "FALSE" |
            "yes" | "Yes" | "YES" | "no" | "No" | "NO" |
            "on" | "On" | "ON" | "off" | "Off" | "OFF" => {
                TokenType::PlainScalar
            }
            _ => TokenType::PlainScalar,
        };

        Ok(self.make_token(token_type, &scalar))
    }

    fn lex_plain_scalar_rest(&mut self, output: &mut String) {
        // 普通标量可以包含除了特殊字符外的任何内容
        // 特殊字符：: # { } [ ] , & * ? | - < > = ! % @ ` 以及空白、换行
        loop {
            if self.pos >= self.input.len() {
                break;
            }
            let ch = self.peek();
            match ch {
                b':' => {
                    // ':' 只有在后面跟空格、换行或 , ] } 时才作为分隔符
                    let next = self.peek_at(1);
                    if next == b' ' || next == b'\n' || next == b'\r' || next == b',' ||
                       next == b']' || next == b'}' || next == b'#' || next == 0
                    {
                        break;
                    }
                    output.push(ch as char);
                    self.advance();
                }
                b'#' => {
                    if output.is_empty() || output.ends_with(' ') {
                        break;
                    }
                    // # 在标量中间是合法的（YAML 1.2 规范允许）
                    // 但为简单起见，如果前面是空格则终止
                    let prev = output.chars().last().unwrap_or(' ');
                    if prev == ' ' {
                        break;
                    }
                    output.push(ch as char);
                    self.advance();
                }
                b'\n' | b'\r' => break,
                b' ' => {
                    // 空格后检查是否是特殊字符
                    output.push(ch as char);
                    self.advance();
                    let next = self.peek();
                    if next == b'#' || next == b':' || next == b'\n' || next == b'\r' {
                        // 回退并让调用者处理
                        break;
                    }
                }
                b'{' | b'}' | b'[' | b']' | b',' | b'&' | b'*' | b'?' | b'|' |
                b'>' | b'<' | b'=' | b'!' | b'%' | b'@' | b'`' => {
                    break;
                }
                _ => {
                    output.push(ch as char);
                    self.advance();
                }
            }
        }
        // 去除尾部空白
        while output.ends_with(' ') {
            output.pop();
        }
    }

    fn is_plain_scalar_terminated(&self) -> bool {
        if self.pos >= self.input.len() {
            return true;
        }
        let ch = self.peek();
        matches!(ch, b'\n' | b'\r' | b':' | b'#' | b',' | b']' | b'}' | b' ')
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lex_plain_scalar() {
        let mut lexer = Lexer::new("hello world");
        let token = lexer.next_token().unwrap();
        assert_eq!(token.token_type, TokenType::PlainScalar);
        assert_eq!(token.value, "hello world");
    }

    #[test]
    fn test_lex_sequence_prefix() {
        let mut lexer = Lexer::new("- item");
        let token = lexer.next_token().unwrap();
        assert_eq!(token.token_type, TokenType::SequenceBlockPrefix);
    }

    #[test]
    fn test_lex_mapping_key() {
        let mut lexer = Lexer::new("key: value");
        let token = lexer.next_token().unwrap();
        assert_eq!(token.token_type, TokenType::PlainScalar);
        assert_eq!(token.value, "key");
    }

    #[test]
    fn test_lex_double_quoted_scalar() {
        let mut lexer = Lexer::new("\"hello\\nworld\"");
        let token = lexer.next_token().unwrap();
        assert_eq!(token.token_type, TokenType::DoubleQuotedScalar);
        assert_eq!(token.value, "hello\nworld");
    }

    #[test]
    fn test_lex_anchor() {
        let mut lexer = Lexer::new("&anchor_name value");
        let token = lexer.next_token().unwrap();
        assert_eq!(token.token_type, TokenType::AnchorPrefix);
        assert_eq!(token.value, "anchor_name");
    }

    #[test]
    fn test_lex_alias() {
        let mut lexer = Lexer::new("*anchor_ref");
        let token = lexer.next_token().unwrap();
        assert_eq!(token.token_type, TokenType::AliasPrefix);
        assert_eq!(token.value, "anchor_ref");
    }

    #[test]
    fn test_lex_document_markers() {
        let mut lexer = Lexer::new("---\n...\n");
        let token = lexer.next_token().unwrap();
        assert_eq!(token.token_type, TokenType::EndOfDocument); // "---" 被识别为 EndOfDocument
    }
}
