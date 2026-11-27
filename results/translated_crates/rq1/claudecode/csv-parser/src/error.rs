use std::fmt;
use std::io;

/// CSV 解析和操作中的错误类型。
#[derive(Debug)]
pub enum CsvError {
    /// IO 错误
    Io(io::Error),
    /// 无法打开文件
    CannotOpenFile(String),
    /// 分隔符与引号或空白字符冲突
    CharOverlap(String),
    /// 列名未找到
    ColumnNotFound(String),
    /// 列索引越界
    ColumnIndexOutOfBounds,
    /// 索引越界
    IndexOutOfBounds,
    /// 行太短
    RowTooShort,
    /// 行太长
    RowTooLong,
    /// 不是数值
    NotANumber,
    /// 数值溢出
    Overflow,
    /// 浮点数转换为整数
    FloatToInt,
    /// 负数转换为无符号类型
    NegativeToUnsigned,
    /// 块大小无效
    InvalidChunkSize(String),
    /// 格式错误
    Format(String),
    /// 读取错误（通用）
    ReadError(String),
    /// 写入错误
    WriteError(String),
    /// 不支持的编码
    UnsupportedEncoding(String),
}

pub type CsvResult<T> = Result<T, CsvError>;

impl fmt::Display for CsvError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CsvError::Io(e) => write!(f, "IO error: {}", e),
            CsvError::CannotOpenFile(name) => write!(f, "Cannot open file: {}", name),
            CsvError::CharOverlap(msg) => write!(f, "Character overlap: {}", msg),
            CsvError::ColumnNotFound(name) => write!(f, "Column not found: {}", name),
            CsvError::ColumnIndexOutOfBounds => write!(f, "Column index out of bounds"),
            CsvError::IndexOutOfBounds => write!(f, "Index out of bounds"),
            CsvError::RowTooShort => write!(f, "Line too short"),
            CsvError::RowTooLong => write!(f, "Line too long"),
            CsvError::NotANumber => write!(f, "Not a number"),
            CsvError::Overflow => write!(f, "Overflow error"),
            CsvError::FloatToInt => write!(f, "Cannot convert floating point to integer"),
            CsvError::NegativeToUnsigned => write!(f, "Negative number cannot be converted to unsigned"),
            CsvError::InvalidChunkSize(msg) => write!(f, "Invalid chunk size: {}", msg),
            CsvError::Format(msg) => write!(f, "Format error: {}", msg),
            CsvError::ReadError(msg) => write!(f, "Read error: {}", msg),
            CsvError::WriteError(msg) => write!(f, "Write error: {}", msg),
            CsvError::UnsupportedEncoding(enc) => write!(f, "Unsupported encoding: {}", enc),
        }
    }
}

impl std::error::Error for CsvError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            CsvError::Io(e) => Some(e),
            _ => None,
        }
    }
}

impl From<io::Error> for CsvError {
    fn from(e: io::Error) -> Self {
        CsvError::Io(e)
    }
}
