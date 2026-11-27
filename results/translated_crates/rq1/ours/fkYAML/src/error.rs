use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum Error {
    ParseError { msg: String, line: u32, col: u32 },
    TypeError { msg: String, node_type: String },
    OutOfRange { msg: String },
    InvalidEncoding { msg: String },
    Exception { msg: String },
}

impl Error {
    pub fn parse_error(msg: &str, line: u32, col: u32) -> Self {
        Error::ParseError {
            msg: format!("parse_error: {} (at line {}, column {})", msg, line, col),
            line,
            col,
        }
    }

    pub fn type_error(msg: &str, node_type: &str) -> Self {
        Error::TypeError {
            msg: format!("type_error: {} type={}", msg, node_type),
            node_type: node_type.to_owned(),
        }
    }

    pub fn exception(msg: &str) -> Self {
        Error::Exception {
            msg: msg.to_owned(),
        }
    }

    pub fn out_of_range_index(idx: i64) -> Self {
        Error::OutOfRange {
            msg: format!("out_of_range: index {} is out of range", idx),
        }
    }

    pub fn out_of_range_key(key: &str) -> Self {
        Error::OutOfRange {
            msg: format!("out_of_range: key '{}' is not found.", key),
        }
    }

    pub fn invalid_encoding(msg: &str) -> Self {
        Error::InvalidEncoding {
            msg: format!("invalid_encoding: {}", msg),
        }
    }

    pub fn what(&self) -> &str {
        match self {
            Error::ParseError { msg, .. } => msg,
            Error::TypeError { msg, .. } => msg,
            Error::OutOfRange { msg } => msg,
            Error::InvalidEncoding { msg } => msg,
            Error::Exception { msg } => msg,
        }
    }
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.what())
    }
}

impl std::error::Error for Error {}
