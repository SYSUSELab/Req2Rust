// YAML 反序列化器 — 简洁的递归下降解析器
// 所属模块: parser, 依赖: lexer

use std::collections::BTreeMap;

use crate::error::{Error, ParseError};
use crate::node::YamlNode;
use crate::version::YamlVersion;

use super::lexer::{Lexer, Token, TokenType};

/// YAML 反序列化器。
/// 使用递归下降方法解析 YAML token 流为 YamlNode 树。
#[allow(dead_code)]
pub struct Deserializer<'a> {
    lexer: Lexer<'a>,
    /// 预取的 token
    current: Option<Token>,
    /// 锚点表
    anchor_table: BTreeMap<String, YamlNode>,
    /// 版本信息
    version: Option<YamlVersion>,
    version_specified: bool,
    /// 标签句柄
    primary_handle: String,
    secondary_handle: String,
    named_handles: BTreeMap<String, String>,
}

impl<'a> Deserializer<'a> {
    pub fn new(input: &'a str) -> Self {
        Deserializer {
            lexer: Lexer::new(input),
            current: None,
            anchor_table: BTreeMap::new(),
            version: None,
            version_specified: false,
            primary_handle: String::new(),
            secondary_handle: String::new(),
            named_handles: BTreeMap::new(),
        }
    }

    // ---- 公共 API ----

    /// 反序列化单个文档。
    pub fn deserialize(&mut self) -> Result<YamlNode, Error> {
        self.advance()?;
        // 跳过开头的 BOM 或空白行
        while let Some(ref token) = self.current {
            if token.token_type != TokenType::EndOfBuffer {
                break;
            }
            // 实际上这里不应该出现
        }
        self.parse_document()
    }

    /// 反序列化多个文档（简化实现，返回第一个文档的结果）。
    pub fn deserialize_docs(&mut self) -> Result<Vec<YamlNode>, Error> {
        let doc = self.deserialize()?;
        Ok(vec![doc])
    }

    // ---- 内部方法 ----

    fn advance(&mut self) -> Result<(), Error> {
        let token = self.lexer.next_token()?;
        self.current = if token.token_type == TokenType::EndOfBuffer {
            None
        } else {
            Some(token)
        };
        Ok(())
    }

    fn peek_type(&self) -> Option<TokenType> {
        self.current.as_ref().map(|t| t.token_type)
    }

    fn consume(&mut self) -> Result<Token, Error> {
        let token = self.current.take().ok_or_else(|| {
            Error::new("Unexpected end of input")
        })?;
        self.advance()?;
        Ok(token)
    }

    /// 解析一个完整的 YAML 文档。
    fn parse_document(&mut self) -> Result<YamlNode, Error> {
        // 跳过指令（%YAML, %TAG, ---）
        self.skip_directives()?;

        // 解析文档体（一个 YAML 节点）
        let node = self.parse_node(0)?;

        // 解析完成
        Ok(node)
    }

    /// 跳过 YAML 指令。
    fn skip_directives(&mut self) -> Result<(), Error> {
        self.lexer.set_document_state(true);
        loop {
            match self.peek_type() {
                Some(TokenType::YamlVersionDirective) => {
                    let _token = self.consume()?;
                    let ver = self.lexer.yaml_version().to_string();
                    self.version = Some(match ver.as_str() {
                        "1.1" => YamlVersion::Version1_1,
                        _ => YamlVersion::Version1_2,
                    });
                    self.version_specified = true;
                }
                Some(TokenType::TagDirective) => {
                    let _token = self.consume()?;
                    let handle = self.lexer.tag_handle().to_string();
                    let prefix = self.lexer.tag_prefix().to_string();
                    self.named_handles.insert(handle, prefix);
                }
                Some(TokenType::EndOfDocument) => {
                    // "---" 作为文档分隔符
                    self.consume()?;
                    self.lexer.set_document_state(false);
                    return Ok(());
                }
                _ => {
                    self.lexer.set_document_state(false);
                    return Ok(());
                }
            }
        }
    }

    /// 递归解析一个节点。
    fn parse_node(&mut self, indent: u32) -> Result<YamlNode, Error> {
        // 解析节点属性（锚点、标签）
        let mut anchor: Option<String> = None;
        let mut tag: Option<String> = None;
        let mut alias_target: Option<YamlNode> = None;

        while let Some(tt) = self.peek_type() {
            match tt {
                TokenType::AnchorPrefix => {
                    let token = self.consume()?;
                    anchor = Some(token.value);
                }
                TokenType::TagPrefix => {
                    let token = self.consume()?;
                    tag = Some(token.value);
                }
                TokenType::AliasPrefix => {
                    let token = self.consume()?;
                    let alias_name = &token.value;
                    alias_target = self.anchor_table.get(alias_name).cloned();
                    if alias_target.is_none() {
                        return Err(ParseError::new(
                            "The given anchor name must appear prior to the alias node.",
                            token.line, token.column,
                        ).into());
                    }
                }
                _ => break,
            }
        }

        // 如果有别名目标，直接返回
        if let Some(target) = alias_target {
            return Ok(target);
        }

        // 解析节点值
        let mut node = match self.peek_type() {
            Some(TokenType::SequenceBlockPrefix) => {
                self.parse_block_sequence(indent)?
            }
            Some(TokenType::SequenceFlowBegin) => {
                self.parse_flow_sequence()?
            }
            Some(TokenType::MappingFlowBegin) => {
                self.parse_flow_mapping()?
            }
            Some(TokenType::BlockLiteralScalar) => {
                self.parse_block_scalar(indent, TokenType::BlockLiteralScalar)?
            }
            Some(TokenType::BlockFoldedScalar) => {
                self.parse_block_scalar(indent, TokenType::BlockFoldedScalar)?
            }
            Some(TokenType::PlainScalar)
            | Some(TokenType::SingleQuotedScalar)
            | Some(TokenType::DoubleQuotedScalar) => {
                self.parse_plain_or_key(indent)?
            }
            Some(TokenType::ExplicitKeyPrefix) => {
                self.consume()?; // consume '?'
                self.parse_mapping_with_explicit_key(indent)?
            }
            _ => {
                // 空文档
                YamlNode::new()
            }
        };

        // 应用锚点和标签
        if let Some(a) = anchor {
            let anchor_name = a.clone();
            node.set_anchor(a);
            self.anchor_table.insert(anchor_name, node.clone());
        }
        if let Some(t) = tag {
            node.set_tag(t);
        }

        // 应用版本
        if self.version_specified {
            if let Some(ver) = self.version {
                node.set_yaml_version(ver);
            }
        }

        Ok(node)
    }

    /// 解析块序列。
    fn parse_block_sequence(&mut self, parent_indent: u32) -> Result<YamlNode, Error> {
        let mut items = Vec::new();
        let seq_indent = parent_indent;

        loop {
            match self.peek_type() {
                Some(TokenType::SequenceBlockPrefix) => {
                    let token = self.consume()?;
                    let item_indent = token.column;

                    // 检查缩进
                    if item_indent < seq_indent && !items.is_empty() {
                        // 缩进减少，结束当前序列
                        break;
                    }

                    // 解析序列元素
                    let item = self.parse_node(item_indent + 2)?;
                    items.push(item);

                    // 检查后续是否还有元素
                    match self.peek_type() {
                        Some(TokenType::SequenceBlockPrefix) => continue,
                        _ => break,
                    }
                }
                _ => break,
            }
        }

        Ok(YamlNode::sequence_from(items))
    }

    /// 解析流序列 [a, b, c]。
    fn parse_flow_sequence(&mut self) -> Result<YamlNode, Error> {
        self.consume()?; // consume '['

        let mut items = Vec::new();

        loop {
            match self.peek_type() {
                Some(TokenType::SequenceFlowEnd) => {
                    self.consume()?;
                    break;
                }
                Some(TokenType::ValueSeparator) => {
                    self.consume()?; // consume ','
                }
                Some(TokenType::EndOfBuffer) => {
                    return Err(Error::new("Unterminated flow sequence"));
                }
                _ => {
                    let item = self.parse_node(0)?;
                    items.push(item);
                }
            }
        }

        Ok(YamlNode::sequence_from(items))
    }

    /// 解析流映射 {key: value}。
    fn parse_flow_mapping(&mut self) -> Result<YamlNode, Error> {
        self.consume()?; // consume '{'

        let mut map = BTreeMap::new();

        loop {
            match self.peek_type() {
                Some(TokenType::MappingFlowEnd) => {
                    self.consume()?;
                    break;
                }
                Some(TokenType::ValueSeparator) => {
                    self.consume()?; // consume ','
                }
                Some(TokenType::EndOfBuffer) => {
                    return Err(Error::new("Unterminated flow mapping"));
                }
                _ => {
                    // 在流映射中，键必须是普通标量或流集合，不能触发块映射解析
                    let key = self.parse_flow_key()?;

                    // 期望冒号
                    match self.peek_type() {
                        Some(TokenType::KeySeparator) => {
                            self.consume()?; // consume ':'
                        }
                        _ => {
                            return Err(ParseError::new(
                                "Expected ':' in flow mapping",
                                self.lexer.lines_processed(),
                                self.lexer.last_token_begin_pos(),
                            ).into());
                        }
                    }

                    // 值可以是任何节点
                    let value = self.parse_node(0)?;
                    map.insert(key, value);
                }
            }
        }

        Ok(YamlNode::mapping_from(map))
    }

    /// 解析流上下文中的键（不触发块映射）。
    fn parse_flow_key(&mut self) -> Result<YamlNode, Error> {
        match self.peek_type() {
            Some(TokenType::PlainScalar)
            | Some(TokenType::SingleQuotedScalar)
            | Some(TokenType::DoubleQuotedScalar) => {
                // 流键作为纯标量解析，不检查后续冒号
                self.parse_scalar()
            }
            Some(TokenType::SequenceFlowBegin) => {
                self.parse_flow_sequence()
            }
            Some(TokenType::MappingFlowBegin) => {
                self.parse_flow_mapping()
            }
            _ => {
                Err(ParseError::new(
                    "Invalid key in flow mapping",
                    self.lexer.lines_processed(),
                    self.lexer.last_token_begin_pos(),
                ).into())
            }
        }
    }

    /// 解析普通标量或隐式键值对。
    fn parse_plain_or_key(&mut self, indent: u32) -> Result<YamlNode, Error> {
        let scalar = self.parse_scalar()?;

        // 检查后面是否跟冒号（是映射键）
        match self.peek_type() {
            Some(TokenType::KeySeparator) => {
                self.consume()?; // consume ':'

                // 检查值是否在同一行
                let value = self.parse_node(indent + 2)?;

                // 检查是否还有更多键值对（同一缩进级别）
                let mut map = BTreeMap::new();
                map.insert(scalar, value);

                self.parse_mapping_rest(indent, &mut map)?;

                Ok(YamlNode::mapping_from(map))
            }
            _ => {
                // 单独的标量值
                Ok(scalar)
            }
        }
    }

    /// 解析映射中剩余的键值对。
    fn parse_mapping_rest(&mut self, indent: u32, map: &mut BTreeMap<YamlNode, YamlNode>) -> Result<(), Error> {
        loop {
            // 检查下一个 token 是否在同一缩进级别
            match self.peek_type() {
                Some(TokenType::PlainScalar)
                | Some(TokenType::SingleQuotedScalar)
                | Some(TokenType::DoubleQuotedScalar)
                | Some(TokenType::AnchorPrefix)
                | Some(TokenType::TagPrefix) => {
                    let key = self.parse_node(indent)?;

                    match self.peek_type() {
                        Some(TokenType::KeySeparator) => {
                            self.consume()?; // consume ':'
                        }
                        _ => {
                            // 不是键值对，回退（这比较复杂）
                            break;
                        }
                    }

                    let value = self.parse_node(indent + 2)?;
                    map.insert(key, value);
                }
                _ => break,
            }
        }
        Ok(())
    }

    /// 解析显式键标记 (?) 后的映射。
    fn parse_mapping_with_explicit_key(&mut self, indent: u32) -> Result<YamlNode, Error> {
        let key = self.parse_node(indent + 2)?;

        // 期望冒号
        match self.peek_type() {
            Some(TokenType::KeySeparator) => {
                self.consume()?;
            }
            _ => {
                return Err(ParseError::new(
                    "Expected ':' after explicit mapping key",
                    self.lexer.lines_processed(),
                    self.lexer.last_token_begin_pos(),
                ).into());
            }
        }

        let value = self.parse_node(indent + 2)?;
        let mut map = BTreeMap::new();
        map.insert(key, value);

        self.parse_mapping_rest(indent, &mut map)?;

        Ok(YamlNode::mapping_from(map))
    }

    /// 解析块标量（| 或 >）。
    #[allow(unused_variables)]
    fn parse_block_scalar(&mut self, indent: u32, scalar_type: TokenType) -> Result<YamlNode, Error> {
        let token = self.consume()?; // consume | or >
        let header = self.lexer.block_scalar_header();
        let _content_indent = if header.indent > 0 {
            header.indent
        } else {
            indent + 1
        };

        // 读取块标量内容（缩进后的行）
        let _lines: Vec<String> = Vec::new();
        let _base_indent: Option<u32> = None;

        // 收集行直到缩进恢复
        // 注意：这部分需要访问原始输入，但 lexer 已经封装了
        // 简化处理：将 token 值作为内容

        let value = match scalar_type {
            TokenType::BlockLiteralScalar => {
                // 字面量：保留换行
                token.value
            }
            TokenType::BlockFoldedScalar => {
                // 折叠：将换行转为空格
                token.value.replace('\n', " ")
            }
            _ => token.value,
        };

        Ok(YamlNode::from(value))
    }

    /// 解析标量值。
    fn parse_scalar(&mut self) -> Result<YamlNode, Error> {
        let token = self.consume()?;
        self.scalar_token_to_node(&token)
    }

    /// 将标量 token 转换为 YamlNode。
    fn scalar_token_to_node(&self, token: &Token) -> Result<YamlNode, Error> {
        let value = &token.value;

        match token.token_type {
            TokenType::DoubleQuotedScalar | TokenType::BlockLiteralScalar | TokenType::BlockFoldedScalar => {
                Ok(YamlNode::from(value.as_str()))
            }
            TokenType::SingleQuotedScalar | TokenType::PlainScalar => {
                // 尝试推断类型
                match value.as_str() {
                    "null" | "NULL" | "Null" | "~" => Ok(YamlNode::new()),
                    "true" | "True" | "TRUE" | "yes" | "Yes" | "YES" | "on" | "On" | "ON" => {
                        Ok(YamlNode::from(true))
                    }
                    "false" | "False" | "FALSE" | "no" | "No" | "NO" | "off" | "Off" | "OFF" => {
                        Ok(YamlNode::from(false))
                    }
                    ".inf" | ".Inf" | ".INF" | "+.inf" | "+.Inf" | "+.INF" => {
                        Ok(YamlNode::from(f64::INFINITY))
                    }
                    "-.inf" | "-.Inf" | "-.INF" => {
                        Ok(YamlNode::from(f64::NEG_INFINITY))
                    }
                    ".nan" | ".NaN" | ".NAN" => {
                        Ok(YamlNode::from(f64::NAN))
                    }
                    _ => {
                        // 尝试解析为整数
                        if let Ok(i) = value.parse::<i64>() {
                            if !value.starts_with('0') || value == "0" {
                                return Ok(YamlNode::from(i));
                            }
                        }
                        // 尝试解析为浮点数
                        if let Ok(f) = value.parse::<f64>() {
                            if value.contains('.') || value.contains('e') || value.contains('E') {
                                return Ok(YamlNode::from(f));
                            }
                        }
                        // 默认字符串
                        Ok(YamlNode::from(value.as_str()))
                    }
                }
            }
            _ => {
                Err(Error::new(format!("Unexpected token type for scalar: {:?}", token.token_type)))
            }
        }
    }
}
