// 定义共享的值类型和辅助数据结构。

use crate::error::{Error, OH_Rdb_ErrCode, Result};

// unit_id: unit.rust.types.asset
// description: 定义 Asset 结构体和 AssetStatus 枚举，代表数据库中的资产数据和状态。
// requirements_refs: requirements://relational_store/files/interfaces_inner_api_rdb_include_asset_value_h
// BEGIN GENERATED BODY unit.rust.types.asset
#[derive(Debug, Clone, PartialEq)]
pub enum AssetStatus {
    StatusInsert,
    StatusDelete,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Asset {
    pub name: String,
    pub uri: String,
    pub path: String,
    pub create_time: i64,
    pub modify_time: i64,
    pub size: u64,
    pub status: AssetStatus,
}
// END GENERATED BODY unit.rust.types.asset

// unit_id: unit.rust.types.bucket
// description: 定义 ValuesBucket 结构体和 ConflictResolution 枚举，并提供操作 ValuesBucket 的辅助函数。
// requirements_refs: requirements://relational_store/files/interfaces_inner_api_rdb_include_value_object_h
// BEGIN GENERATED BODY unit.rust.types.bucket
#[derive(Debug, Clone)]
pub struct ValuesBucket(Vec<(String, ValueObject)>);

impl ValuesBucket {
    pub fn new() -> Self { ValuesBucket(Vec::new()) }
    pub fn is_empty(&self) -> bool { self.0.is_empty() }
    pub fn len(&self) -> usize { self.0.len() }
    pub fn insert(&mut self, key: String, value: ValueObject) {
        self.0.push((key, value));
    }
    pub fn iter(&self) -> std::slice::Iter<'_, (String, ValueObject)> {
        self.0.iter()
    }
    pub fn values(&self) -> impl Iterator<Item = &ValueObject> {
        self.0.iter().map(|(_, v)| v)
    }
    pub fn contains_key(&self, target: &str) -> bool {
        self.0.iter().any(|(k, _)| k == target)
    }
}

impl<'a> IntoIterator for &'a ValuesBucket {
    type Item = (&'a String, &'a ValueObject);
    type IntoIter = std::iter::Map<std::slice::Iter<'a, (String, ValueObject)>, fn(&(String, ValueObject)) -> (&String, &ValueObject)>;
    fn into_iter(self) -> Self::IntoIter {
        self.0.iter().map(|pair| (&pair.0, &pair.1))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum ConflictResolution {
    OnConflictNone = 0,
    OnConflictRollback = 1,
    OnConflictAbort = 2,
    OnConflictFail = 3,
    OnConflictIgnore = 4,
    OnConflictReplace = 5,
}

pub fn is_empty(bucket: &ValuesBucket) -> bool {
    bucket.is_empty()
}
// END GENERATED BODY unit.rust.types.bucket

// unit_id: unit.rust.types.value_object
// description: 定义 ValueObject 枚举、ColumnType 枚举、BigInt 结构体，并实现 ValueObject 的 get_type 方法，返回当前值对应的 ColumnType。
// requirements_refs: requirements://relational_store/files/interfaces_inner_api_rdb_include_value_object_h
// BEGIN GENERATED BODY unit.rust.types.value_object
#[derive(Debug, Clone, PartialEq)]
pub enum ValueObject {
    Null,
    Int(i64),
    Double(f64),
    String(String),
    Blob(Vec<u8>),
    FloatVector(Vec<f32>),
    Asset(Asset),
    Assets(Vec<Asset>),
    BigInt(BigInt),
}

#[derive(Debug, Clone, PartialEq)]
pub enum ColumnType {
    Int,
    Double,
    String,
    Blob,
    FloatVector,
    Asset,
    Assets,
    BigInt,
    Null,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BigInt {
    pub sign: i32,
    pub true_form: Vec<u64>,
}

impl ValueObject {
    pub fn get_type(&self) -> ColumnType {
        match self {
            ValueObject::Null => ColumnType::Null,
            ValueObject::Int(_) => ColumnType::Int,
            ValueObject::Double(_) => ColumnType::Double,
            ValueObject::String(_) => ColumnType::String,
            ValueObject::Blob(_) => ColumnType::Blob,
            ValueObject::FloatVector(_) => ColumnType::FloatVector,
            ValueObject::Asset(_) => ColumnType::Asset,
            ValueObject::Assets(_) => ColumnType::Assets,
            ValueObject::BigInt(_) => ColumnType::BigInt,
        }
    }
}
// END GENERATED BODY unit.rust.types.value_object
