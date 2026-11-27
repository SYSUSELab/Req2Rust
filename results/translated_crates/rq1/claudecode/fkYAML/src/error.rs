// 异常/错误类型，对应 fkYAML 的 exception 层次结构
// 所属模块: error

use std::fmt;

use crate::node_type::NodeType;

/// fkYAML 库的基础错误类型。
#[derive(Debug)]
pub struct Error {
    message: String,
}

impl Error {
    /// 创建新的错误。
    pub fn new(msg: impl Into<String>) -> Self {
        Error {
            message: msg.into(),
        }
    }

    /// 返回错误消息。
    pub fn message(&self) -> &str {
        &self.message
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for Error {}

/// 解析错误，包含行号和列号。
#[derive(Debug)]
pub struct ParseError {
    message: String,
    line: u32,
    column: u32,
}

impl ParseError {
    /// 创建新的解析错误。
    pub fn new(msg: impl Into<String>, line: u32, column: u32) -> Self {
        ParseError {
            message: format!(
                "parse_error: {} (at line {}, column {})",
                msg.into(),
                line + 1,
                column + 1
            ),
            line,
            column,
        }
    }

    /// 返回行号。
    pub fn line(&self) -> u32 {
        self.line
    }

    /// 返回列号。
    pub fn column(&self) -> u32 {
        self.column
    }
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for ParseError {}

impl From<ParseError> for Error {
    fn from(e: ParseError) -> Self {
        Error::new(e.message)
    }
}

/// 类型错误，当对错误类型的节点执行操作时抛出。
#[derive(Debug)]
pub struct TypeError {
    message: String,
    node_type: NodeType,
}

impl TypeError {
    /// 创建新的类型错误。
    pub fn new(msg: impl Into<String>, node_type: NodeType) -> Self {
        let msg = msg.into();
        TypeError {
            message: format!("type_error: {} type={}", msg, node_type),
            node_type,
        }
    }

    /// 返回节点类型。
    pub fn node_type(&self) -> NodeType {
        self.node_type
    }
}

impl fmt::Display for TypeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for TypeError {}

impl From<TypeError> for Error {
    fn from(e: TypeError) -> Self {
        Error::new(e.message)
    }
}

/// 越界错误。
#[derive(Debug)]
pub struct OutOfRangeError {
    message: String,
}

impl OutOfRangeError {
    /// 通过索引创建越界错误。
    pub fn index(index: usize) -> Self {
        OutOfRangeError {
            message: format!("out_of_range: index {} is out of range", index),
        }
    }

    /// 通过键创建越界错误。
    pub fn key(key: &str) -> Self {
        OutOfRangeError {
            message: format!("out_of_range: key '{}' is not found.", key),
        }
    }
}

impl fmt::Display for OutOfRangeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for OutOfRangeError {}

impl From<OutOfRangeError> for Error {
    fn from(e: OutOfRangeError) -> Self {
        Error::new(e.message)
    }
}

/// 无效标签错误。
#[derive(Debug)]
pub struct InvalidTagError {
    message: String,
}

impl InvalidTagError {
    /// 创建新的无效标签错误。
    pub fn new(msg: impl Into<String>, tag: &str) -> Self {
        InvalidTagError {
            message: format!("invalid_tag: {} tag={}", msg.into(), tag),
        }
    }
}

impl fmt::Display for InvalidTagError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for InvalidTagError {}

impl From<InvalidTagError> for Error {
    fn from(e: InvalidTagError) -> Self {
        Error::new(e.message)
    }
}

/// 编码错误。
#[derive(Debug)]
pub struct InvalidEncodingError {
    message: String,
}

impl InvalidEncodingError {
    /// 创建UTF-8编码错误。
    pub fn utf8(msg: impl Into<String>, bytes: &[u8]) -> Self {
        let mut formatted = format!("invalid_encoding: {} in=[", msg.into());
        for (i, b) in bytes.iter().enumerate() {
            if i > 0 {
                formatted.push_str(", ");
            }
            formatted.push_str(&format!("0x{:02x}", b));
        }
        formatted.push(']');
        InvalidEncodingError { message: formatted }
    }
}

impl fmt::Display for InvalidEncodingError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for InvalidEncodingError {}

impl From<InvalidEncodingError> for Error {
    fn from(e: InvalidEncodingError) -> Self {
        Error::new(e.message)
    }
}
