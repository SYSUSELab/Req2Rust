pub use crate::*;

// 定义库错误枚举 UriError 和结果类型别名。


// unit_id: unit.rust.error.enum
// description: 定义库统一错误枚举 UriError，包含所有可能的错误情况。枚举变体对应 C 头文件 uriparser/UriBase.h 中的整数错误码。为枚举派生常用 trait，并手动实现 Display 和转换为 C 整数码的 trait。
// requirements_refs: requirements://uriparser/files/include_uriparser_uribase_h
// BEGIN GENERATED BODY unit.rust.error.enum
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum UriError {
    Success = 0,
    Syntax = 1,
    Null = 2,
    Malloc = 3,
    OutputTooLarge = 4,
    AddBaseRelBase = 5,
    RemoveBaseRelBase = 6,
    RemoveBaseRelSource = 7,
    MemoryManagerIncomplete = 10,
    SetHostUserInfoSet = 11,
    SetHostPortSet = 12,
    SetUserInfoHostNotSet = 13,
    SetPortHostNotSet = 14,
    RangeInvalid = 15,
    MemoryManagerFaulty = 16,
}

impl std::fmt::Display for UriError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            UriError::Success => write!(f, "success"),
            UriError::Syntax => write!(f, "syntax error"),
            UriError::Null => write!(f, "null pointer error"),
            UriError::Malloc => write!(f, "memory allocation failure"),
            UriError::MemoryManagerIncomplete => write!(f, "memory manager incomplete"),
            UriError::OutputTooLarge => write!(f, "output too large"),
            UriError::AddBaseRelBase => write!(f, "cannot add base to relative base"),
            UriError::RemoveBaseRelBase => write!(f, "cannot remove base from relative base"),
            UriError::RemoveBaseRelSource => write!(f, "cannot remove base from relative source"),
            UriError::SetHostUserInfoSet => write!(f, "cannot set host when user info is set"),
            UriError::SetHostPortSet => write!(f, "cannot set host when port is set"),
            UriError::SetUserInfoHostNotSet => write!(f, "cannot set user info when host is not set"),
            UriError::SetPortHostNotSet => write!(f, "cannot set port when host is not set"),
            UriError::RangeInvalid => write!(f, "range invalid"),
            UriError::MemoryManagerFaulty => write!(f, "memory manager faulty"),
        }
    }
}

impl From<UriError> for i32 {
    fn from(e: UriError) -> i32 {
        e as i32
    }
}
// END GENERATED BODY unit.rust.error.enum

// unit_id: unit.rust.error.result
// description: 定义类型别名 UriResult<T>，等同于 Rust 标准库的 Result<T, UriError>，用于简化函数签名中的错误类型书写。
pub type UriResult<T> = Result<T, UriError>;
