pub use crate::*;

// Define all CSV error types (CsvError, CsvConversionError) and error message formatting.

use std::fmt;
use std::error::Error;


// unit_id: unit.rust.error.types
// description: 定义所有 CSV 操作可能返回的统一错误类型 CsvError 以及字段转换专用错误 CsvConversionError。为 CsvError 实现 Error 和 Display trait，依据语义文档生成具体的错误消息，其中 Conversion 变体委托给 unit.rust.error.conversion 提供的 Display 实现。
// calls: unit.rust.error.conversion
// requirements_refs: requirements://csv-parser/files/include_internal_csv_exceptions_hpp, requirements://csv-parser/files/include_internal_csv_row_hpp
// BEGIN GENERATED BODY unit.rust.error.types
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CsvConversionError {
    NotANumber,
    Overflow,
    FloatToInt,
    NegativeToUnsigned,
}

#[derive(Debug)]
pub enum CsvError {
    CannotOpenFile(String),
    RowTooShort(String),
    RowTooLong(String),
    ColumnNotFound(String),
    InvalidChunkSize { min: usize, max: usize, got: usize },
    MultipleDelimiters,
    RowLargerThanChunk { chunk_size: usize },
    MmapFailure { source: std::io::Error, file: String, offset: u64, length: usize },
    Conversion(CsvConversionError),
    CharOverlap { offending: Vec<char> },
    InvalidArgument(String),
    Io(std::io::Error),
    DuplicateKey(String),
    Other(String),
    NotKeyed(String),
    KeyNotFound(String),
    OutOfRange(String),
    UnsupportedEncoding(String),
    NullStream,
    StreamParserReadFailure(std::io::Error),
}

impl std::fmt::Display for CsvError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CsvError::CannotOpenFile(file) => write!(f, "Cannot open file {}", file),
            CsvError::RowTooShort(content) => write!(f, "Line too short {}", content),
            CsvError::RowTooLong(content) => write!(f, "Line too long {}", content),
            CsvError::ColumnNotFound(name) => write!(f, "Column not found: {}", name),
            CsvError::InvalidChunkSize { min, max, got } => {
                write!(f, "Invalid chunk size. Min: {}, Max: {}, Got: {}", min, max, got)
            }
            CsvError::MultipleDelimiters => {
                write!(f, "There is more than one possible delimiter.")
            }
            CsvError::RowLargerThanChunk { chunk_size } => {
                write!(f, "End of file not reached and no more records parsed. This likely indicates a CSV row larger than the chunk size of {} bytes. Use CSVFormat::chunk_size() to increase the chunk size.", chunk_size)
            }
            CsvError::MmapFailure { source: _, file, offset, length } => {
                write!(f, "Memory mapping failed during CSV parsing: file='{}' offset={} length={}", file, offset, length)
            }
            CsvError::Conversion(e) => write!(f, "{}", e),
            CsvError::CharOverlap { offending } => write!(f, "Character overlap: {:?}", offending),
            CsvError::InvalidArgument(msg) => write!(f, "Invalid argument: {}", msg),
            CsvError::Io(ref e) => write!(f, "IO error: {}", e),
            CsvError::DuplicateKey(key) => write!(f, "Duplicate key: {}", key),
            CsvError::Other(msg) => write!(f, "{}", msg),
            CsvError::NotKeyed(msg) => write!(f, "DataFrame not keyed: {}", msg),
            CsvError::KeyNotFound(key) => write!(f, "Key not found: {}", key),
            CsvError::OutOfRange(msg) => write!(f, "Out of range: {}", msg),
            CsvError::UnsupportedEncoding(msg) => write!(f, "Unsupported encoding: {}", msg),
            CsvError::NullStream => write!(f, "Null stream passed to CSV reader."),
            CsvError::StreamParserReadFailure(_) => write!(f, "StreamParser read failure"),
        }
    }
}

impl std::error::Error for CsvError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            CsvError::MmapFailure { source, .. } => Some(source),
            CsvError::Io(ref e) => Some(e),
            CsvError::StreamParserReadFailure(ref e) => Some(e),
            _ => None,
        }
    }
}

impl PartialEq for CsvError {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (CsvError::CannotOpenFile(a), CsvError::CannotOpenFile(b)) => a == b,
            (CsvError::RowTooShort(a), CsvError::RowTooShort(b)) => a == b,
            (CsvError::RowTooLong(a), CsvError::RowTooLong(b)) => a == b,
            (CsvError::ColumnNotFound(a), CsvError::ColumnNotFound(b)) => a == b,
            (CsvError::InvalidChunkSize { min: m1, max: mx1, got: g1 }, CsvError::InvalidChunkSize { min: m2, max: mx2, got: g2 }) => m1 == m2 && mx1 == mx2 && g1 == g2,
            (CsvError::MultipleDelimiters, CsvError::MultipleDelimiters) => true,
            (CsvError::RowLargerThanChunk { chunk_size: c1 }, CsvError::RowLargerThanChunk { chunk_size: c2 }) => c1 == c2,
            (CsvError::MmapFailure { file: f1, offset: o1, length: l1, .. }, CsvError::MmapFailure { file: f2, offset: o2, length: l2, .. }) => f1 == f2 && o1 == o2 && l1 == l2,
            (CsvError::Conversion(e1), CsvError::Conversion(e2)) => e1 == e2,
            (CsvError::CharOverlap { offending: o1 }, CsvError::CharOverlap { offending: o2 }) => o1 == o2,
            (CsvError::InvalidArgument(a), CsvError::InvalidArgument(b)) => a == b,
            (CsvError::Io(e1), CsvError::Io(e2)) => format!("{:?}", e1) == format!("{:?}", e2),
            (CsvError::DuplicateKey(k1), CsvError::DuplicateKey(k2)) => k1 == k2,
            (CsvError::Other(m1), CsvError::Other(m2)) => m1 == m2,
            (CsvError::NotKeyed(a), CsvError::NotKeyed(b)) => a == b,
            (CsvError::KeyNotFound(a), CsvError::KeyNotFound(b)) => a == b,
            (CsvError::OutOfRange(a), CsvError::OutOfRange(b)) => a == b,
            (CsvError::UnsupportedEncoding(a), CsvError::UnsupportedEncoding(b)) => a == b,
            (CsvError::NullStream, CsvError::NullStream) => true,
            (CsvError::StreamParserReadFailure(_), CsvError::StreamParserReadFailure(_)) => true,
            _ => false,
        }
    }
}

impl Eq for CsvError {}
// END GENERATED BODY unit.rust.error.types

// unit_id: unit.rust.error.conversion
// description: 实现 CsvConversionError 到用户可读消息的映射，用于在 CsvError::Conversion 变体或其他需要转换错误上下文中生成消息。消息字符串严格按照语义文档定义。
// BEGIN GENERATED BODY unit.rust.error.conversion
impl std::fmt::Display for CsvConversionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CsvConversionError::NotANumber => write!(f, "Not a number."),
            CsvConversionError::Overflow => write!(f, "Overflow error."),
            CsvConversionError::FloatToInt => write!(f, "Attempted to convert a floating point value to an integral type."),
            CsvConversionError::NegativeToUnsigned => write!(f, "Negative numbers cannot be converted to unsigned types."),
        }
    }
}
// END GENERATED BODY unit.rust.error.conversion
