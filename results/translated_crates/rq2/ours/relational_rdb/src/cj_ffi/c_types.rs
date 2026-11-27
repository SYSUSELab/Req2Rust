use std::ffi::c_char;

#[repr(C)]
pub struct CArrStr {
    pub head: *mut *mut c_char,
    pub size: i64,
}

#[repr(C)]
pub struct CArrRetChangeInfo {
    pub head: *mut RetChangeInfo,
    pub size: i64,
}

#[repr(C)]
pub struct RetChangeInfo {
    pub table: *mut c_char,
    pub r#type: i32,
    pub inserted: CArrPRIKeyType,
    pub updated: CArrPRIKeyType,
    pub deleted: CArrPRIKeyType,
}

#[repr(C)]
pub struct CArrPRIKeyType {
    pub head: *mut RetPRIKeyType,
    pub size: i64,
}

#[repr(C)]
#[derive(Clone)]
pub struct RetPRIKeyType {
    pub integer: i64,
    pub dou: f64,
    pub string: *mut c_char,
    pub tag: u8,
}

#[repr(C)]
pub struct CStatistic {
    pub total: u32,
    pub successful: u32,
    pub failed: u32,
    pub remained: u32,
}

#[repr(C)]
pub struct CTableDetails {
    pub upload: CStatistic,
    pub download: CStatistic,
}

#[repr(C)]
pub struct CDetails {
    pub key: *mut *mut c_char,
    pub value: *mut CTableDetails,
    pub size: i64,
}

#[repr(C)]
pub struct CProgressDetails {
    pub schedule: i32,
    pub code: i32,
    pub details: CDetails,
}

// Additional types for ValueType conversion

#[repr(C)]
pub struct Asset {
    pub name: *const c_char,
    pub uri: *const c_char,
    pub path: *const c_char,
    pub create_time: *const c_char,
    pub modify_time: *const c_char,
    pub size: *const c_char,
    pub status: i32,
}

#[repr(C)]
pub struct CArrUI8 {
    pub head: *mut u8,
    pub size: i64,
}

#[repr(C)]
pub struct Assets {
    pub head: *mut Asset,
    pub size: i64,
}

// C-compatible StoreConfig
#[repr(C)]
pub struct CStoreConfig {
    pub name: *const c_char,
    pub security_level: i32,
    pub encrypt: bool,
    pub data_group_id: *const c_char,
    pub custom_dir: *const c_char,
    pub is_searchable: bool,
    pub auto_clean_dirty_data: bool,
}

// C-compatible ValuesBucket
#[repr(C)]
pub struct CValuesBucket {
    pub key: *mut *mut c_char,
    pub value: *mut ValueType,
    pub size: i64,
}

// ValueType tag constants
pub const TYPE_NULL: u8 = 0;
pub const TYPE_INT: u8 = 1;
pub const TYPE_DOU: u8 = 2;
pub const TYPE_STR: u8 = 3;
pub const TYPE_BOOL: u8 = 4;
pub const TYPE_BLOB: u8 = 5;
pub const TYPE_ASSET: u8 = 6;
pub const TYPE_ASSETS: u8 = 7;
pub const TYPE_FLOATARR: u8 = 8;
pub const TYPE_BIGINT: u8 = 9;

/// C-compatible ValueType union from relational_store_utils.h
#[repr(C)]
pub struct ValueType {
    pub integer: i64,
    pub dou: f64,
    pub string: *mut c_char,
    pub boolean: bool,
    pub uint8array: CArrUI8,
    pub asset: Asset,
    pub assets: Assets,
    pub tag: u8,
}
