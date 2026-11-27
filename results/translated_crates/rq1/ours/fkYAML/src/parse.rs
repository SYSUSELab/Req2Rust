use std::collections::VecDeque;
use crate::node::OrderedMap;
use std::rc::Rc;
use crate::io::Input;
use crate::node::{Node, NodeValue, AliasInfo};
use crate::error::Error;
use crate::tag::{Tag, TagResolver};
use crate::anchor::AnchorTable;

const MAX_DEPTH: usize = 256;

fn try_parse_yaml_integer(s: &str) -> Result<i64, std::num::ParseIntError> {
    if s.len() >= 2 {
        let (sign, rest) = if s.starts_with('-') {
            (Some(-1), &s[1..])
        } else if s.starts_with('+') {
            (Some(1), &s[1..])
        } else {
            (None, s)
        };
        if let Some(hex) = rest.strip_prefix("0x") {
            let val = i64::from_str_radix(hex, 16)?;
            return Ok(if let Some(s) = sign { s * val } else { val });
        }
        if let Some(hex) = rest.strip_prefix("0X") {
            let val = i64::from_str_radix(hex, 16)?;
            return Ok(if let Some(s) = sign { s * val } else { val });
        }
        if let Some(oct) = rest.strip_prefix("0o") {
            let val = i64::from_str_radix(oct, 8)?;
            return Ok(if let Some(s) = sign { s * val } else { val });
        }
        if let Some(oct) = rest.strip_prefix("0O") {
            let val = i64::from_str_radix(oct, 8)?;
            return Ok(if let Some(s) = sign { s * val } else { val });
        }
    }
    s.parse::<i64>()
}

fn parse_yaml_float(s: &str) -> Option<f64> {
    let lower = s.to_lowercase();
    match lower.as_str() {
        ".inf" | "+.inf" => Some(f64::INFINITY),
        "-.inf" => Some(f64::NEG_INFINITY),
        ".nan" => Some(f64::NAN),
        _ => s.parse::<f64>().ok(),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlockStyle {
    Literal,
    Folded,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChompIndicator {
    Clip,
    Strip,
    Keep,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Token {
    EndOfBuffer,
    DocumentStart,
    DocumentEnd,
    BlockSequencePrefix,
    BlockMappingPrefix,
    Key,
    Value,
    PlainScalar(String),
    SingleQuotedScalar(String),
    DoubleQuotedScalar(String),
    LiteralBlockScalar { content: String, chomp: ChompIndicator },
    FoldedBlockScalar { content: String, chomp: ChompIndicator },
    AnchorPrefix,
    AliasPrefix,
    TagPrefix(String),
    FlowSequenceStart,
    FlowSequenceEnd,
    FlowMappingStart,
    FlowMappingEnd,
    FlowEntrySeparator,
}

pub struct Lexer {
    input: Box<dyn Input>,
    buf: VecDeque<char>,
    line: u32,
    col: u32,
    start_of_line: bool,
}

impl Lexer {
    pub fn new(input: Box<dyn Input>) -> Self {
        Lexer {
            input,
            buf: VecDeque::new(),
            line: 1,
            col: 0,
            start_of_line: true,
        }
    }

    pub fn position(&self) -> (u32, u32) {
        (self.line, self.col)
    }

    fn bump(&mut self) -> Result<Option<char>, Error> {
        if let Some(c) = self.buf.pop_front() {
            self.update_position(c);
            return Ok(Some(c));
        }
        match self.input.read_char() {
            Ok(Some(c)) => {
                self.update_position(c);
                Ok(Some(c))
            }
            Err(e) => Err(e),
            Ok(None) => Ok(None),
        }
    }

    fn peek(&mut self) -> Result<Option<char>, Error> {
        if self.buf.is_empty() {
            match self.input.read_char() {
                Ok(Some(c)) => self.buf.push_back(c),
                Err(e) => return Err(e),
                _ => return Ok(None),
            }
        }
        Ok(self.buf.front().copied())
    }

    fn putback(&mut self, c: char) {
        self.buf.push_front(c);
    }

    fn update_position(&mut self, c: char) {
        if c == '\n' {
            self.line += 1;
            self.col = 1;
        } else {
            self.col += 1;
        }
    }

    pub fn next_token(&mut self) -> Result<Token, Error> {
        loop {
            let c = match self.skip_whitespace_and_comments()? {
                Some(c) => c,
                None => return Ok(Token::EndOfBuffer),
            };
            match c {
                '-' => {
                    if self.start_of_line {
                        let next = self.peek()?;
                        if next == Some('-') {
                            self.bump()?;
                            let next2 = self.peek()?;
                            if next2 == Some('-') {
                                self.bump()?;
                                self.start_of_line = false;
                                return Ok(Token::DocumentStart);
                            }
                            // only two dashes, put back
                            self.putback('-');
                            self.putback('-');
                            self.start_of_line = false;
                            return self.scan_plain_scalar();
                        }
                    }
                    self.start_of_line = false;
                    let next = self.peek()?;
                    if matches!(next, Some(' ') | Some('\n') | None) {
                        if next.is_some() {
                            self.bump()?;
                        }
                        return Ok(Token::BlockSequencePrefix);
                    } else {
                        self.putback('-');
                        return self.scan_plain_scalar();
                    }
                }
                '.' => {
                    if self.start_of_line {
                        let next = self.peek()?;
                        if next == Some('.') {
                            self.bump()?;
                            let next2 = self.peek()?;
                            if next2 == Some('.') {
                                self.bump()?;
                                self.start_of_line = false;
                                // verify that following character is space/newline/EOF
                                let after = self.peek()?;
                                if after.map_or(true, |ch| ch == ' ' || ch == '\n' || ch == '\r') {
                                    return Ok(Token::DocumentEnd);
                                } else {
                                    return Err(self.error("unexpected character after '...'"));
                                }
                            }
                            self.putback('.');
                            self.putback('.');
                            self.start_of_line = false;
                            return self.scan_plain_scalar();
                        }
                    }
                    self.start_of_line = false;
                    self.putback('.');
                    return self.scan_plain_scalar();
                }
                ':' => {
                    self.start_of_line = false;
                    let next = self.peek()?;
                    if matches!(next, Some(' ') | Some('\n') | None) {
                        if next.is_some() {
                            self.bump()?;
                        }
                        return Ok(Token::Value);
                    } else {
                        self.putback(':');
                        return self.scan_plain_scalar();
                    }
                }
                '?' => {
                    self.start_of_line = false;
                    let next = self.peek()?;
                    if matches!(next, Some(' ') | Some('\n') | None) {
                        if next.is_some() {
                            self.bump()?;
                        }
                        return Ok(Token::BlockMappingPrefix);
                    } else {
                        self.putback('?');
                        return self.scan_plain_scalar();
                    }
                }
                '{' => { self.start_of_line = false; return Ok(Token::FlowMappingStart); }
                '}' => { self.start_of_line = false; return Ok(Token::FlowMappingEnd); }
                '[' => { self.start_of_line = false; return Ok(Token::FlowSequenceStart); }
                ']' => { self.start_of_line = false; return Ok(Token::FlowSequenceEnd); }
                ',' => { self.start_of_line = false; return Ok(Token::FlowEntrySeparator); }
                '&' => { self.start_of_line = false; return Ok(Token::AnchorPrefix); }
                '*' => { self.start_of_line = false; return Ok(Token::AliasPrefix); }
                '!' => { self.start_of_line = false; return self.scan_tag(); }
                '\'' => { self.start_of_line = false; return self.scan_single_quoted_scalar(); }
                '"' => { self.start_of_line = false; return self.scan_double_quoted_scalar(); }
                '|' => {
                    self.start_of_line = false;
                    let col = self.col.saturating_sub(1);
                    return self.scan_block_scalar(BlockStyle::Literal, col);
                }
                '>' => {
                    self.start_of_line = false;
                    let col = self.col.saturating_sub(1);
                    return self.scan_block_scalar(BlockStyle::Folded, col);
                }
                _ => {
                    self.start_of_line = false;
                    self.putback(c);
                    return self.scan_plain_scalar();
                }
            }
        }
    }

    fn skip_whitespace_and_comments(&mut self) -> Result<Option<char>, Error> {
        loop {
            let c = match self.bump()? {
                Some(c) => c,
                None => return Ok(None),
            };
            match c {
                ' ' | '\t' | '\r' => continue,
                '\n' => {
                    self.start_of_line = true;
                    continue;
                }
                '#' => {
                    while let Some(c) = self.bump()? {
                        if c == '\n' {
                            self.start_of_line = true;
                            break;
                        }
                    }
                    continue;
                }
                _ => return Ok(Some(c)),
            }
        }
    }

    fn scan_tag(&mut self) -> Result<Token, Error> {
        let mut tag = String::new();
        loop {
            match self.peek()? {
                Some(c) if c.is_ascii_alphanumeric() || c == '!' || c == '/' || c == '#' => {
                    self.bump()?;
                    tag.push(c);
                }
                _ => break,
            }
        }
        if tag.is_empty() {
            return Ok(Token::TagPrefix("!".to_string()));
        }
        Ok(Token::TagPrefix(format!("!{}", tag)))
    }

    fn scan_plain_scalar(&mut self) -> Result<Token, Error> {
        let mut scalar = String::new();
        while let Some(c) = self.peek()? {
            if c == ':' {
                self.bump()?; // consume ':'
                let next = self.peek()?;
                if next.is_none() || next == Some(' ') || next == Some('\n') || next == Some('\r') {
                    self.putback(':');
                    break;
                } else {
                    scalar.push(':');
                    continue;
                }
            }
            if matches!(c, ' ' | '\t' | '\n' | '\r' | ',' | '[' | ']' | '{' | '}' | '#' | '&' | '*' | '!' | '|' | '>' | '\'' | '"' | '@' | '`') {
                break;
            }
            self.bump()?;
            scalar.push(c);
        }
        Ok(Token::PlainScalar(scalar))
    }

    fn scan_single_quoted_scalar(&mut self) -> Result<Token, Error> {
        let mut scalar = String::new();
        loop {
            match self.bump()? {
                Some('\'') => {
                    if self.peek()? == Some('\'') {
                        self.bump()?;
                        scalar.push('\'');
                    } else {
                        return Ok(Token::SingleQuotedScalar(scalar));
                    }
                }
                Some(c) => scalar.push(c),
                None => return Err(self.error("unexpected EOF in single-quoted scalar")),
            }
        }
    }

    fn scan_double_quoted_scalar(&mut self) -> Result<Token, Error> {
        let mut scalar = String::new();
        loop {
            match self.bump()? {
                Some('"') => return Ok(Token::DoubleQuotedScalar(scalar)),
                Some('\\') => {
                    let e = self.bump()?.ok_or_else(|| self.error("unexpected EOF in escape"))?;
                    match e {
                        '"' => scalar.push('"'),
                        '\\' => scalar.push('\\'),
                        '/' => scalar.push('/'),
                        'b' => scalar.push('\x08'),
                        'f' => scalar.push('\x0C'),
                        'n' => scalar.push('\n'),
                        'r' => scalar.push('\r'),
                        't' => scalar.push('\t'),
                        'u' | 'U' => {
                            let mut hex = String::new();
                            let digits = if e == 'u' { 4 } else { 8 };
                            for _ in 0..digits {
                                let c = self.bump()?.ok_or_else(|| self.error("unexpected EOF in unicode escape"))?;
                                if !c.is_ascii_hexdigit() {
                                    return Err(self.error("invalid unicode escape"));
                                }
                                hex.push(c);
                            }
                            let code = u32::from_str_radix(&hex, 16).map_err(|_| self.error("invalid unicode escape"))?;
                            scalar.push(char::from_u32(code).ok_or_else(|| self.error("invalid unicode scalar"))?);
                        }
                        _ => return Err(self.error("invalid escape character")),
                    }
                }
                Some(c) => scalar.push(c),
                None => return Err(self.error("unexpected EOF in double-quoted scalar")),
            }
        }
    }

    fn scan_block_scalar(&mut self, style: BlockStyle, indicator_col: u32) -> Result<Token, Error> {
        let chomping = match self.peek()? {
            Some('+') => { self.bump()?; ChompIndicator::Keep }
            Some('-') => { self.bump()?; ChompIndicator::Strip }
            _ => ChompIndicator::Clip,
        };
        let mut extra_indent = 0u32;
        while let Some(d) = self.peek()?.and_then(|c| c.to_digit(10)) {
            self.bump()?;
            extra_indent = extra_indent * 10 + d;
        }
        loop {
            match self.peek()? {
                Some('#') => {
                    while let Some(c) = self.bump()? {
                        if c == '\n' { break; }
                    }
                    break;
                }
                Some(' ') | Some('\t') => { self.bump()?; }
                Some('\n') => { self.bump()?; break; }
                None => break,
                _ => { self.bump()?; }
            }
        }
        let base_indent = indicator_col + extra_indent;
        let mut lines: Vec<String> = Vec::new();
        loop {
            let mut line = String::new();
            loop {
                let c = self.bump()?;
                match c {
                    Some('\n') => break,
                    Some('\r') => {
                        if self.peek()? == Some('\n') { self.bump()?; }
                        break;
                    }
                    Some(c) => line.push(c),
                    None => break,
                }
            }
            let indent = line.chars().take_while(|&c| c == ' ').count() as u32;
            if indent < base_indent && !line.trim().is_empty() {
                self.putback('\n');
                for ch in line.chars().rev() {
                    self.putback(ch);
                }
                break;
            }
            lines.push(line);
        }

        let mut result = String::new();
        for line in lines {
            let stripped = &line[std::cmp::min(base_indent as usize, line.len())..];
            result.push_str(stripped);
            result.push('\n');
        }
        match chomping {
            ChompIndicator::Clip => {
                let trimmed = result.trim_end_matches('\n').to_string();
                result = trimmed + "\n";
            }
            ChompIndicator::Strip => {
                result = result.trim_end_matches('\n').to_string();
            }
            ChompIndicator::Keep => {}
        }

        match style {
            BlockStyle::Literal => Ok(Token::LiteralBlockScalar { content: result, chomp: chomping }),
            BlockStyle::Folded => Ok(Token::FoldedBlockScalar { content: result, chomp: chomping }),
        }
    }

    fn error(&self, msg: &str) -> Error {
        Error::ParseError {
            msg: msg.to_string(),
            line: self.line,
            col: self.col,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ParseContext {
    BlockSequence { indent: u32 },
    BlockMapping { indent: u32 },
}

pub struct Parser {
    lexer: Lexer,
    anchor_table: AnchorTable,
    tag_resolver: TagResolver,
    context_stack: Vec<ParseContext>,
    depth: usize,
    saved_token: Option<Token>,
}

impl Parser {
    pub fn new(input: Box<dyn Input>) -> Self {
        Parser {
            lexer: Lexer::new(input),
            anchor_table: AnchorTable::new(),
            tag_resolver: TagResolver,
            context_stack: Vec::new(),
            depth: 0,
            saved_token: None,
        }
    }

    pub fn next_token(&mut self) -> Result<Token, Error> {
        if let Some(tok) = self.saved_token.take() {
            return Ok(tok);
        }
        self.lexer.next_token()
    }

    fn with_depth<F, R>(&mut self, f: F) -> R
    where F: FnOnce(&mut Self) -> R
    {
        self.depth += 1;
        let res = f(self);
        self.depth -= 1;
        res
    }

    fn create_scalar_node(&self, scalar: String, explicit_tag: Option<Tag>) -> Result<Node, Error> {
        let value = match explicit_tag {
            Some(Tag::Custom(_)) | Some(Tag::NonSpecific) => {
                let implicit_tag = self.tag_resolver.resolve_scalar(&scalar)?;
                match implicit_tag {
                    Tag::Null | Tag::None => NodeValue::Null,
                    Tag::Boolean => {
                        match scalar.to_lowercase().as_str() {
                            "true" => NodeValue::Boolean(true),
                            "false" => NodeValue::Boolean(false),
                            _ => NodeValue::String(scalar.clone()),
                        }
                    }
                    Tag::Integer => {
                        match try_parse_yaml_integer(&scalar) {
                            Ok(i) => NodeValue::Integer(i),
                            Err(_) => NodeValue::String(scalar.clone()),
                        }
                    }
                    Tag::Float => {
                        match parse_yaml_float(&scalar) {
                            Some(f) => NodeValue::Float(crate::node::Float::new(f)),
                            None => NodeValue::String(scalar.clone()),
                        }
                    }
                    Tag::String => NodeValue::String(scalar.clone()),
                    _ => NodeValue::String(scalar.clone()),
                }
            }
            Some(t) => {
                let has_explicit = true;
                match t {
                    Tag::Boolean => {
                        match scalar.to_lowercase().as_str() {
                            "true" => NodeValue::Boolean(true),
                            "false" => NodeValue::Boolean(false),
                            _ => return Err(self.error("invalid boolean value")),
                        }
                    }
                    Tag::Integer => {
                        match try_parse_yaml_integer(&scalar) {
                            Ok(i) => NodeValue::Integer(i),
                            Err(_) => return Err(self.error("invalid integer value")),
                        }
                    }
                    Tag::Float => {
                        match parse_yaml_float(&scalar) {
                            Some(f) => NodeValue::Float(crate::node::Float::new(f)),
                            None => return Err(self.error("invalid float value")),
                        }
                    }
                    Tag::Null | Tag::None => NodeValue::Null,
                    Tag::String => NodeValue::String(scalar),
                    _ => NodeValue::String(scalar),
                }
            }
            None => {
                let tag = self.tag_resolver.resolve_scalar(&scalar)?;
                match tag {
                    Tag::Null | Tag::None => NodeValue::Null,
                    Tag::Boolean => {
                        match scalar.to_lowercase().as_str() {
                            "true" => NodeValue::Boolean(true),
                            "false" => NodeValue::Boolean(false),
                            _ => NodeValue::String(scalar),
                        }
                    }
                    Tag::Integer => {
                        match try_parse_yaml_integer(&scalar) {
                            Ok(i) => NodeValue::Integer(i),
                            Err(_) => NodeValue::String(scalar),
                        }
                    }
                    Tag::Float => {
                        match parse_yaml_float(&scalar) {
                            Some(f) => NodeValue::Float(crate::node::Float::new(f)),
                            None => NodeValue::String(scalar),
                        }
                    }
                    Tag::String => NodeValue::String(scalar),
                    _ => NodeValue::String(scalar),
                }
            }
        };
        Ok(Node {
            value,
            tag: None,
            anchor: None,
            alias_target: None,
            ..Default::default()
        })
    }

    pub fn parse_document(&mut self) -> Result<Option<Node>, Error> {
        // skip any leading document start markers
        loop {
            let token = self.next_token()?;
            match token {
                Token::DocumentStart => {
                    continue;
                }
                Token::EndOfBuffer => {
                    return Ok(Some(Node::default()));
                }
                Token::DocumentEnd => {
                    return Ok(Some(Node::default()));
                }
                _ => {
                    let doc = self.parse_document_token(token)?;
                    let next = self.next_token()?;
                    match next {
                        Token::EndOfBuffer | Token::DocumentEnd => {},
                        _ => return Err(self.error("extraneous tokens after document")),
                    }
                    return Ok(Some(doc));
                }
            }
        }
    }

    fn parse_document_token(&mut self, token: Token) -> Result<Node, Error> {
        match &token {
            Token::BlockSequencePrefix
            | Token::FlowSequenceStart
            | Token::FlowMappingStart
            | Token::BlockMappingPrefix
            | Token::DocumentStart
            | Token::DocumentEnd
            | Token::EndOfBuffer => self.parse_node(token),
            _ => {
                let next = self.next_token()?;
                if next == Token::Value {
                    self.saved_token = Some(next);
                    self.parse_implicit_mapping(token)
                } else {
                    self.saved_token = Some(next);
                    self.parse_node(token)
                }
            }
        }
    }

    fn parse_implicit_mapping(&mut self, first_key_token: Token) -> Result<Node, Error> {
        let mut entries: OrderedMap<Node, Node> = OrderedMap::new();
        let mut key_token = Some(first_key_token);
        loop {
            let current_key_token = match key_token.take() {
                Some(t) => t,
                None => {
                    let next = self.next_token()?;
                    if matches!(next, Token::EndOfBuffer | Token::DocumentEnd) {
                        self.saved_token = Some(next);
                        break;
                    }
                    next
                }
            };
            let key = self.parse_node(current_key_token)?;
            match self.next_token()? {
                Token::Value => {},
                other => {
                    self.saved_token = Some(other);
                    if entries.is_empty() {
                        return Ok(key);
                    } else {
                        return Err(self.error("expected ':' in mapping"));
                    }
                }
            }
            let value_token = self.next_token()?;
            if matches!(value_token, Token::EndOfBuffer | Token::DocumentEnd) {
                return Err(self.error("unexpected end of mapping"));
            }
            let value = self.parse_node(value_token)?;
            if entries.contains_key(&key) {
                return Err(self.error("detected duplicate key"));
            }
            entries.insert(key, value);
        }
        if entries.is_empty() {
            Ok(Node::default())
        } else {
            Ok(Node {
                value: NodeValue::Mapping(entries),
                ..Default::default()
            })
        }
    }

    fn parse_node(&mut self, token: Token) -> Result<Node, Error> {
        if self.depth >= MAX_DEPTH {
            return Err(self.error("Maximum recursion depth exceeded"));
        }
        match token {
            Token::AnchorPrefix => {
                let name = match self.next_token()? {
                    Token::PlainScalar(name) => name,
                    _ => return Err(self.error("expected anchor name")),
                };
                let child_token = self.next_token()?;
                let mut node = self.parse_node(child_token)?;
                if node.anchor.is_some() {
                    return Err(self.error("anchor name cannot be specified more than once"));
                }
                node.anchor = Some(name.clone());
                self.anchor_table.insert(name, node.clone());
                Ok(node)
            }
            Token::AliasPrefix => {
                let name = match self.next_token()? {
                    Token::PlainScalar(name) => name,
                    _ => return Err(self.error("expected alias name")),
                };
                let count = self.anchor_table.count(&name);
                if count == 0 {
                    return Err(self.error("undefined alias"));
                }
                let offset = count - 1;
                let rc = self.anchor_table.clone_entry(&name, offset)
                    .ok_or_else(|| self.error("internal anchor table error"))?;
                Ok(Node {
                    value: NodeValue::Null,
                    tag: None,
                    anchor: None,
                    alias_target: Some(AliasInfo { name, offset }),
                    resolved: Some(rc),
                    ..Default::default()
                })
            }
            Token::DocumentStart => {
                if self.context_stack.is_empty() {
                    let next = self.next_token()?;
                    if next == Token::EndOfBuffer || next == Token::DocumentEnd {
                        return Ok(Node {
                            value: NodeValue::Null,
                            tag: None,
                            anchor: None,
                            alias_target: None,
                            ..Default::default()
                        });
                    }
                    self.parse_node(next)
                } else {
                    Err(self.error("unexpected document start"))
                }
            }
            Token::DocumentEnd => {
                if self.context_stack.is_empty() {
                    Ok(Node {
                        value: NodeValue::Null,
                        tag: None,
                        anchor: None,
                        alias_target: None,
                        ..Default::default()
                    })
                } else {
                    Err(self.error("unexpected document end"))
                }
            }
            Token::TagPrefix(tag_str) => {
                let resolved_tag = self.tag_resolver.resolve(&tag_str)?;
                let child_token = self.next_token()?;
                match &child_token {
                    Token::PlainScalar(s)
                    | Token::SingleQuotedScalar(s)
                    | Token::DoubleQuotedScalar(s) => {
                        let s = s.clone();
                        let mut node = self.create_scalar_node(s, Some(resolved_tag))?;
                        node.tag = Some(tag_str);
                        return Ok(node);
                    }
                    Token::LiteralBlockScalar { content, .. } | Token::FoldedBlockScalar { content, .. } => {
                        let mut node = self.create_scalar_node(content.clone(), Some(resolved_tag))?;
                        node.tag = Some(tag_str);
                        return Ok(node);
                    }
                    _ => {}
                }
                let mut node = self.parse_node(child_token)?;
                node.tag = Some(tag_str);
                Ok(node)
            }
            Token::PlainScalar(s)
            | Token::SingleQuotedScalar(s)
            | Token::DoubleQuotedScalar(s) => {
                self.create_scalar_node(s, None)
            }
            Token::LiteralBlockScalar { content, .. } | Token::FoldedBlockScalar { content, .. } => {
                self.create_scalar_node(content, None)
            }
            Token::BlockSequencePrefix => {
                let indent = self.lexer.position().1;
                self.context_stack.push(ParseContext::BlockSequence { indent });
                let children = self.with_depth(|me| {
                    let mut children: Vec<Node> = Vec::new();
                    let mut indicator = Some(Token::BlockSequencePrefix);
                    loop {
                        let current_indicator = match indicator.take() {
                            Some(tok) => tok,
                            None => me.next_token()?,
                        };
                        match current_indicator {
                            Token::DocumentStart | Token::DocumentEnd | Token::EndOfBuffer => {
                                me.saved_token = Some(current_indicator);
                                break;
                            }
                            Token::BlockSequencePrefix => {
                                let item_indent = me.lexer.position().1;
                                if item_indent < indent {
                                    me.saved_token = Some(current_indicator);
                                    break;
                                } else if item_indent > indent {
                                    return Err(me.error("inconsistent indentation in block sequence"));
                                }
                                let content_token = me.next_token()?;
                                match content_token {
                                    Token::DocumentStart | Token::DocumentEnd | Token::EndOfBuffer => {
                                        me.saved_token = Some(content_token);
                                        break;
                                    }
                                    Token::BlockSequencePrefix => {
                                        let content_indent = me.lexer.position().1;
                                        if content_indent > indent {
                                            let nested = me.parse_node(content_token)?;
                                            children.push(nested);
                                        } else if content_indent == indent {
                                            children.push(Node {
                                                value: NodeValue::Null,
                                                tag: None,
                                                anchor: None,
                                                alias_target: None,
                                                ..Default::default()
                                            });
                                            indicator = Some(content_token);
                                            continue;
                                        } else {
                                            me.saved_token = Some(content_token);
                                            break;
                                        }
                                    }
                                    _ => {
                                        let node = me.parse_node(content_token)?;
                                        children.push(node);
                                    }
                                }
                            }
                            _ => {
                                me.saved_token = Some(current_indicator);
                                break;
                            }
                        }
                    }
                    Ok(children)
                })?;
                self.context_stack.pop();
                Ok(Node {
                    value: NodeValue::Sequence(children),
                    tag: None,
                    anchor: None,
                    alias_target: None,
                    ..Default::default()
                })
            }
            Token::BlockMappingPrefix => {
                let indent = self.lexer.position().1;
                self.context_stack.push(ParseContext::BlockMapping { indent });
                let entries = self.with_depth(|me| {
                    let mut entries: OrderedMap<Node, Node> = OrderedMap::new();
                    loop {
                        let key_token = me.next_token()?;
                        match key_token {
                            Token::DocumentStart | Token::DocumentEnd | Token::EndOfBuffer => {
                                me.saved_token = Some(key_token);
                                break;
                            }
                            _ => {
                                let key_indent = me.lexer.position().1;
                                if key_indent < indent {
                                    me.saved_token = Some(key_token);
                                    break;
                                } else if key_indent > indent {
                                    return Err(me.error("inconsistent indentation in block mapping"));
                                }
                                let key = me.parse_node(key_token)?;
                                match me.next_token()? {
                                    Token::Value => {}
                                    _ => return Err(me.error("expected ':'")),
                                }
                                let value_token = me.next_token()?;
                                let value_col = me.lexer.position().1;
                                if value_col <= indent {
                                    return Err(me.error("mapping value must be indented further"));
                                }
                                let value = me.parse_node(value_token)?;
                                if entries.contains_key(&key) {
                                    return Err(me.error("Detected duplication in mapping keys."));
                                }
                                entries.insert(key, value);
                            }
                        }
                    }
                    Ok(entries)
                })?;
                self.context_stack.pop();
                Ok(Node {
                    value: NodeValue::Mapping(entries),
                    tag: None,
                    anchor: None,
                    alias_target: None,
                    ..Default::default()
                })
            }
            Token::FlowSequenceStart => {
                let children = self.with_depth(|me| {
                    let mut children: Vec<Node> = Vec::new();
                    loop {
                        let token = me.next_token()?;
                        if token == Token::FlowSequenceEnd {
                            break;
                        }
                        if token == Token::FlowEntrySeparator {
                            continue;
                        }
                        let child = me.parse_node(token)?;
                        children.push(child);
                        let maybe_comma = me.next_token()?;
                        if maybe_comma == Token::FlowEntrySeparator {
                            continue;
                        } else if maybe_comma == Token::FlowSequenceEnd {
                            break;
                        } else {
                            me.saved_token = Some(maybe_comma);
                        }
                    }
                    Ok(children)
                })?;
                Ok(Node {
                    value: NodeValue::Sequence(children),
                    tag: None,
                    anchor: None,
                    alias_target: None,
                    ..Default::default()
                })
            }
            Token::FlowMappingStart => {
                let entries = self.with_depth(|me| {
                    let mut entries: OrderedMap<Node, Node> = OrderedMap::new();
                    loop {
                        let token = me.next_token()?;
                        if token == Token::FlowMappingEnd {
                            break;
                        }
                        if token == Token::FlowEntrySeparator {
                            continue;
                        }
                        let key = me.parse_node(token)?;
                        match me.next_token()? {
                            Token::Value => {}
                            _ => return Err(me.error("expected ':' in flow mapping")),
                        }
                        let next_token = me.next_token()?;
                        let value = me.parse_node(next_token)?;
                        if entries.contains_key(&key) {
                            return Err(me.error("Detected duplication in mapping keys."));
                        }
                        entries.insert(key, value);
                        let maybe_comma = me.next_token()?;
                        if maybe_comma == Token::FlowEntrySeparator {
                            continue;
                        } else if maybe_comma == Token::FlowMappingEnd {
                            break;
                        } else {
                            me.saved_token = Some(maybe_comma);
                        }
                    }
                    Ok(entries)
                })?;
                Ok(Node {
                    value: NodeValue::Mapping(entries),
                    tag: None,
                    anchor: None,
                    alias_target: None,
                    ..Default::default()
                })
            }
            Token::EndOfBuffer => {
                Err(self.error("unexpected end of buffer"))
            }
            _ => Err(self.error("unexpected token")),
        }
    }

    fn error(&self, msg: &str) -> Error {
        let (line, col) = self.lexer.position();
        Error::ParseError {
            msg: msg.to_string(),
            line,
            col,
        }
    }
}

pub fn deserialize_with_anchors(input: impl Input + 'static) -> Result<(Option<Node>, AnchorTable), Error> {
    let mut parser = Parser::new(Box::new(input));
    let doc = parser.parse_document()?;
    let table = parser.anchor_table;
    Ok((doc, table))
}

pub fn deserialize(input: impl Input + 'static) -> Result<Option<Node>, Error> {
    let mut parser = Parser::new(Box::new(input));
    parser.parse_document()
}
