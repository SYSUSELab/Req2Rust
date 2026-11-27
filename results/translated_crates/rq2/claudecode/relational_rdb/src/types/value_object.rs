//! ValueObject - A variant type representing all possible column values in the database.
//!
//! Equivalent to `OHOS::NativeRdb::ValueObject`.

use std::fmt;
use serde::{Serialize, Deserialize};

/// A single value that can be stored in or retrieved from a database column.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ValueObject {
    /// NULL value
    Nil,
    /// 64-bit signed integer
    Int(i64),
    /// 64-bit floating point
    Double(f64),
    /// UTF-8 string
    String(String),
    /// Boolean
    Bool(bool),
    /// Binary blob
    Blob(Vec<u8>),
    /// Single asset (file reference)
    Asset(AssetValue),
    /// Multiple assets
    Assets(Vec<AssetValue>),
    /// Vector of 32-bit floats
    FloatVector(Vec<f32>),
    /// Arbitrary-precision integer
    BigInt(BigInteger),
}

/// Represents the column type of a ValueObject.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum ValueObjectType {
    Null = 0,
    Int = 1,
    Double = 2,
    String = 3,
    Bool = 4,
    Blob = 5,
    Asset = 6,
    Assets = 7,
    Floats = 8,
    BigInt = 9,
}

/// An asset value representing a file reference with metadata.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AssetValue {
    pub name: String,
    pub uri: String,
    pub path: String,
    pub create_time: String,
    pub modify_time: String,
    pub size: String,
    pub status: Option<i32>,
    pub hash: Option<String>,
}

/// An arbitrary-precision integer type.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct BigInteger {
    pub sign: bool, // true = negative
    pub value: Vec<u8>, // big-endian bytes
}

impl Default for ValueObject {
    fn default() -> Self {
        ValueObject::Nil
    }
}

impl ValueObject {
    /// Returns the type identifier for this value.
    pub fn get_type(&self) -> ValueObjectType {
        match self {
            ValueObject::Nil => ValueObjectType::Null,
            ValueObject::Int(_) => ValueObjectType::Int,
            ValueObject::Double(_) => ValueObjectType::Double,
            ValueObject::String(_) => ValueObjectType::String,
            ValueObject::Bool(_) => ValueObjectType::Bool,
            ValueObject::Blob(_) => ValueObjectType::Blob,
            ValueObject::Asset(_) => ValueObjectType::Asset,
            ValueObject::Assets(_) => ValueObjectType::Assets,
            ValueObject::FloatVector(_) => ValueObjectType::Floats,
            ValueObject::BigInt(_) => ValueObjectType::BigInt,
        }
    }

    /// Returns the SQLite type declaration string for this value type.
    pub fn decl_type(&self) -> &'static str {
        match self {
            ValueObject::Nil => "",
            ValueObject::Int(_) => "INT",
            ValueObject::Double(_) => "REAL",
            ValueObject::String(_) => "TEXT",
            ValueObject::Bool(_) => "BOOL",
            ValueObject::Blob(_) => "BLOB",
            ValueObject::Asset(_) => "ASSET",
            ValueObject::Assets(_) => "ASSETS",
            ValueObject::FloatVector(_) => "FLOATVECTOR",
            ValueObject::BigInt(_) => "UNLIMITED INT",
        }
    }

    /// Returns true if this is a Nil value.
    pub fn is_nil(&self) -> bool {
        matches!(self, ValueObject::Nil)
    }

    /// Attempts to extract an i64 from this value.
    pub fn as_int(&self) -> Option<i64> {
        match self {
            ValueObject::Int(v) => Some(*v),
            _ => None,
        }
    }

    /// Attempts to extract an f64 from this value.
    pub fn as_double(&self) -> Option<f64> {
        match self {
            ValueObject::Double(v) => Some(*v),
            _ => None,
        }
    }

    /// Attempts to extract a string reference from this value.
    pub fn as_str(&self) -> Option<&str> {
        match self {
            ValueObject::String(s) => Some(s.as_str()),
            _ => None,
        }
    }

    /// Attempts to extract a bool from this value.
    pub fn as_bool(&self) -> Option<bool> {
        match self {
            ValueObject::Bool(v) => Some(*v),
            _ => None,
        }
    }

    /// Attempts to extract a blob reference from this value.
    pub fn as_blob(&self) -> Option<&[u8]> {
        match self {
            ValueObject::Blob(v) => Some(v.as_slice()),
            _ => None,
        }
    }

    /// Attempts to extract float vector reference from this value.
    pub fn as_floats(&self) -> Option<&[f32]> {
        match self {
            ValueObject::FloatVector(v) => Some(v.as_slice()),
            _ => None,
        }
    }
}

impl fmt::Display for ValueObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ValueObject::Nil => write!(f, "null"),
            ValueObject::Int(v) => write!(f, "{}", v),
            ValueObject::Double(v) => write!(f, "{}", v),
            ValueObject::String(v) => write!(f, "{}", v),
            ValueObject::Bool(v) => write!(f, "{}", v),
            ValueObject::Blob(v) => write!(f, "blob[{}]", v.len()),
            ValueObject::Asset(v) => write!(f, "asset({})", v.name),
            ValueObject::Assets(v) => write!(f, "assets[{}]", v.len()),
            ValueObject::FloatVector(v) => write!(f, "floats[{}]", v.len()),
            ValueObject::BigInt(v) => {
                let neg = if v.sign { "-" } else { "" };
                write!(f, "{}bigint[{}]", neg, v.value.len())
            }
        }
    }
}

// --- Conversions from Rust primitives ---

impl From<i32> for ValueObject {
    fn from(v: i32) -> Self {
        ValueObject::Int(v as i64)
    }
}

impl From<i64> for ValueObject {
    fn from(v: i64) -> Self {
        ValueObject::Int(v)
    }
}

impl From<f64> for ValueObject {
    fn from(v: f64) -> Self {
        ValueObject::Double(v)
    }
}

impl From<bool> for ValueObject {
    fn from(v: bool) -> Self {
        ValueObject::Bool(v)
    }
}

impl From<String> for ValueObject {
    fn from(v: String) -> Self {
        ValueObject::String(v)
    }
}

impl From<&str> for ValueObject {
    fn from(v: &str) -> Self {
        ValueObject::String(v.to_string())
    }
}

impl From<Vec<u8>> for ValueObject {
    fn from(v: Vec<u8>) -> Self {
        ValueObject::Blob(v)
    }
}

impl From<&[u8]> for ValueObject {
    fn from(v: &[u8]) -> Self {
        ValueObject::Blob(v.to_vec())
    }
}

impl From<Vec<f32>> for ValueObject {
    fn from(v: Vec<f32>) -> Self {
        ValueObject::FloatVector(v)
    }
}

impl From<AssetValue> for ValueObject {
    fn from(v: AssetValue) -> Self {
        ValueObject::Asset(v)
    }
}

impl From<Vec<AssetValue>> for ValueObject {
    fn from(v: Vec<AssetValue>) -> Self {
        ValueObject::Assets(v)
    }
}

impl Default for AssetValue {
    fn default() -> Self {
        AssetValue {
            name: String::new(),
            uri: String::new(),
            path: String::new(),
            create_time: String::new(),
            modify_time: String::new(),
            size: String::new(),
            status: None,
            hash: None,
        }
    }
}

impl Default for BigInteger {
    fn default() -> Self {
        BigInteger {
            sign: false,
            value: Vec::new(),
        }
    }
}

impl BigInteger {
    pub const ZERO: BigInteger = BigInteger { sign: false, value: Vec::new() };

    pub fn new(sign: bool, value: Vec<u8>) -> Self {
        BigInteger { sign, value }
    }

    pub fn is_zero(&self) -> bool {
        self.value.is_empty() || self.value.iter().all(|&b| b == 0)
    }
}

/// Results returned from execute operations with returning fields.
pub struct Results {
    pub changed: i32,
    pub results: Option<Box<dyn crate::result_set::ResultSetTrait>>,
}

impl Results {
    pub fn new(count: i32) -> Self {
        Results {
            changed: count,
            results: None,
        }
    }
}

impl Default for Results {
    fn default() -> Self {
        Results {
            changed: -1,
            results: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_value_object_types() {
        assert_eq!(ValueObject::Nil.get_type(), ValueObjectType::Null);
        assert_eq!(ValueObject::Int(42).get_type(), ValueObjectType::Int);
        assert_eq!(ValueObject::Double(3.14).get_type(), ValueObjectType::Double);
        assert_eq!(ValueObject::String("hello".into()).get_type(), ValueObjectType::String);
        assert_eq!(ValueObject::Bool(true).get_type(), ValueObjectType::Bool);
        assert_eq!(ValueObject::Blob(vec![1, 2, 3]).get_type(), ValueObjectType::Blob);
    }

    #[test]
    fn test_value_object_conversions() {
        let v: ValueObject = 42i64.into();
        assert_eq!(v, ValueObject::Int(42));

        let v: ValueObject = "hello".into();
        assert_eq!(v, ValueObject::String("hello".into()));
    }
}
