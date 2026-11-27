pub use crate::*;

// 定义错误枚举和错误码映射逻辑。

// unit_id: unit.rust.error.err_code_enum
// description: 定义 RDB 错误码枚举，包含所有已知错误码变体及其 JS 错误码数值。
// BEGIN GENERATED BODY unit.rust.error.err_code_enum
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum OH_Rdb_ErrCode {
    Ok = 0,
    PermissionDenied = 201,
    InvalidArgs = 401,
    NotSupported = 801,
    InternalError = 14800000,
    InvalidArgsExt = 14800001,
    InvalidFilePath = 14800010,
    DatabaseCorrupted = 14800011,
    RowOutRange = 14800012,
    ColumnOutRange = 14800013,
    AlreadyClosed = 14800014,
    DatabaseBusy = 14800015,
    AttachedDatabaseExist = 14800016,
    ConfigInvalidChange = 14800017,
    NoRowInQuery = 14800018,
    NotSelect = 14800019,
    InvalidSecretKey = 14800020,
    GenericError = 14800021,
    SqliteAbort = 14800022,
    SqlitePerm = 14800023,
    SqliteBusy = 14800024,
    SqliteLocked = 14800025,
    SqliteNomem = 14800026,
    SqliteReadonly = 14800027,
    SqliteIoerr = 14800028,
    SqliteFull = 14800029,
    SqliteCantopen = 14800030,
    SqliteToobig = 14800031,
    SqliteConstraint = 14800032,
    SqliteMismatch = 14800033,
    SqliteMisuse = 14800034,
    WalSizeOverLimit = 14800047,
    TypeMismatch = 14800051,
    NotStageMode = 14801001,
    DataGroupIdInvalid = 14801002,
    GetDataObsMgrClientFail = 14801050,

    // Legacy variants retained for backward compatibility (not part of c++ mapping)
    NotExist = 14800102,
    DataTypeNull = 14800103,
    Corrupted = 14800104,
    E_INVALID_FILE_PATH = 14800100,
    E_INVALID_ARGS = 14800101,
}

/// Alias for DatabaseCorrupted, used in restore context.
pub const CorruptedDb: OH_Rdb_ErrCode = OH_Rdb_ErrCode::DatabaseCorrupted;
// END GENERATED BODY unit.rust.error.err_code_enum

// unit_id: unit.rust.error.code_mapping
// description: 维护从原生 RDB 错误码到 OH_Rdb_ErrCode 变体及其消息前缀的映射表，提供查找函数用于错误码转换和消息生成。
// BEGIN GENERATED BODY unit.rust.error.code_mapping
//
// Native error codes are computed as: E_BASE = 27394048 ( (13 << 21) | (2 << 16) ),
// then adding the hex offsets from rdb_errno.h.
//
const E_BASE: i32 = 27394048;

const MAPPING_TABLE: &[(i32, OH_Rdb_ErrCode, &str)] = &[
    (0, OH_Rdb_ErrCode::Ok, ""),
    (401, OH_Rdb_ErrCode::InvalidArgs, "Invalid args."),
    (801, OH_Rdb_ErrCode::NotSupported, "Capability not support."),
    (14801001, OH_Rdb_ErrCode::NotStageMode, "The operation is supported in the stage model only."),
    (14801002, OH_Rdb_ErrCode::DataGroupIdInvalid, "Invalid data ground ID."),
    (E_BASE + 0x7, OH_Rdb_ErrCode::NotSelect, "The SQL must be a query statement."),                                                       // 27394055
    (E_BASE + 0x8, OH_Rdb_ErrCode::ColumnOutRange, "Resultset is empty or column index is out of bounds."),                           // 27394056
    (E_BASE + 0xb, OH_Rdb_ErrCode::InvalidFilePath, "Failed to open or delete the database by an invalid database path."),              // 27394059
    (E_BASE + 0xd, OH_Rdb_ErrCode::RowOutRange, "ResultSet is empty or pointer index is out of bounds."),                               // 27394061
    (E_BASE + 0x12, OH_Rdb_ErrCode::NoRowInQuery, "No data meets the condition."),                                                     // 27394066
    (E_BASE + 0x1e, OH_Rdb_ErrCode::AlreadyClosed, "The RdbStore or ResultSet is already closed."),                                    // 27394078
    (E_BASE + 0x22, OH_Rdb_ErrCode::DatabaseBusy, "The database does not respond."),                                                   // 27394082
    (E_BASE + 0x2f, OH_Rdb_ErrCode::WalSizeOverLimit, "The WAL file size over default limit."),                                        // 27394095
    (E_BASE + 0x32, OH_Rdb_ErrCode::GetDataObsMgrClientFail, "Failed to get DataObsMgrClient."),                                      // 27394098
    (E_BASE + 0x33, OH_Rdb_ErrCode::TypeMismatch, "The type of the distributed table does not match."),                                // 27394099
    (E_BASE + 0x34, OH_Rdb_ErrCode::SqliteFull, "SQLite: The database is full."),                                                       // 27394100
    (E_BASE + 0x35, OH_Rdb_ErrCode::GenericError, "SQLite: Generic error. Executed SQL statement is not supported."),                   // 27394101
    (E_BASE + 0x36, OH_Rdb_ErrCode::AttachedDatabaseExist, "The database alias already exists."),                                      // 27394102
    (E_BASE + 0x37, OH_Rdb_ErrCode::GenericError, "SQLite: Generic error. Possible causes: Insert failed or the updated data does not exist."), // 27394103
    (E_BASE + 0x38, OH_Rdb_ErrCode::DatabaseCorrupted, "Failed to open the database because it is corrupted."),                         // 27394104
    (E_BASE + 0x3a, OH_Rdb_ErrCode::SqliteAbort, "SQLite: Callback routine requested an abort."),                                      // 27394106
    (E_BASE + 0x3b, OH_Rdb_ErrCode::SqlitePerm, "SQLite: Access permission denied."),                                                  // 27394107
    (E_BASE + 0x3c, OH_Rdb_ErrCode::SqliteBusy, "SQLite: The database file is locked."),                                               // 27394108
    (E_BASE + 0x3d, OH_Rdb_ErrCode::SqliteLocked, "SQLite: A table in the database is locked."),                                       // 27394109
    (E_BASE + 0x3e, OH_Rdb_ErrCode::SqliteNomem, "SQLite: The database is out of memory."),                                            // 27394110
    (E_BASE + 0x3f, OH_Rdb_ErrCode::SqliteReadonly, "SQLite: Attempt to write a readonly database."),                                  // 27394111
    (E_BASE + 0x40, OH_Rdb_ErrCode::SqliteIoerr, "SQLite: Some kind of disk I/O error occurred."),                                     // 27394112
    (E_BASE + 0x41, OH_Rdb_ErrCode::SqliteCantopen, "SQLite: Unable to open the database file."),                                      // 27394113
    (E_BASE + 0x42, OH_Rdb_ErrCode::SqliteToobig, "SQLite: TEXT or BLOB exceeds size limit."),                                         // 27394114
    (E_BASE + 0x43, OH_Rdb_ErrCode::SqliteConstraint, "SQLite: Abort due to constraint violation."),                                   // 27394115
    (E_BASE + 0x44, OH_Rdb_ErrCode::SqliteMismatch, "SQLite: Data type mismatch."),                                                    // 27394116
    (E_BASE + 0x45, OH_Rdb_ErrCode::SqliteMisuse, "SQLite: Library used incorrectly."),                                                // 27394117
    (E_BASE + 0x46, OH_Rdb_ErrCode::ConfigInvalidChange, "StoreConfig is changed."),                                                   // 27394118
    (E_BASE + 0x4a, OH_Rdb_ErrCode::InvalidSecretKey, "The secret key is corrupted or lost."),                                         // 27394122
    (E_BASE + 0x4b, OH_Rdb_ErrCode::SqliteIoerr, "SQLite: Some kind of disk I/O error occurred."),                                     // 27394123
    (E_BASE + 0x58, OH_Rdb_ErrCode::InvalidArgsExt, "Invalid args."),                                                                  // 27394136
    (E_BASE + 801, OH_Rdb_ErrCode::NotSupported, "Capability not support."),                                                           // 27394849
];

// Verify at compile time that the table is sorted by native error code.
const _MAPPING_SORTED: () = {
    let mut i = 1;
    while i < MAPPING_TABLE.len() {
        if MAPPING_TABLE[i - 1].0 >= MAPPING_TABLE[i].0 {
            panic!("MAPPING_TABLE is not sorted by native error code");
        }
        i += 1;
    }
};

pub fn lookup_error_entry(native_code: i32) -> Option<(OH_Rdb_ErrCode, &'static str)> {
    MAPPING_TABLE
        .binary_search_by_key(&native_code, |&(code, _, _)| code)
        .ok()
        .map(|idx| {
            let (_, variant, msg) = MAPPING_TABLE[idx];
            (variant, msg)
        })
}
// END GENERATED BODY unit.rust.error.code_mapping

// unit_id: unit.rust.error.err_code_impl
// description: 为 OH_Rdb_ErrCode 枚举实现从原生错误码转换、获取 JS 错误码和默认消息前缀。
// calls: unit.rust.error.code_mapping
// requirements_refs: requirements://relational_store/files/interfaces_inner_api_rdb_include_rdb_errno_h, requirements://relational_store/files/frameworks_js_napi_relationalstore_include_napi_rdb_error_h
// BEGIN GENERATED BODY unit.rust.error.err_code_impl
impl OH_Rdb_ErrCode {
    pub fn from_native_code(code: i32) -> Self {
        match crate::error::lookup_error_entry(code) {
            Some((variant, _)) => variant,
            None => OH_Rdb_ErrCode::InternalError,
        }
    }

    pub fn to_js_code(self) -> i32 {
        self as i32
    }

    pub fn default_message(self) -> &'static str {
        match self {
            OH_Rdb_ErrCode::Ok => "Ok.",
            OH_Rdb_ErrCode::InvalidArgs | OH_Rdb_ErrCode::InvalidArgsExt => "Parameter error. Invalid args.",
            OH_Rdb_ErrCode::NotSupported => "Capability not support.",
            OH_Rdb_ErrCode::AlreadyClosed => "The RdbStore or ResultSet is already closed.",
            OH_Rdb_ErrCode::DatabaseBusy => "The database does not respond.",
            OH_Rdb_ErrCode::DatabaseCorrupted => "Failed to open the database because it is corrupted.",
            OH_Rdb_ErrCode::InvalidFilePath => "Failed to open or delete the database by an invalid database path.",
            OH_Rdb_ErrCode::RowOutRange => "ResultSet is empty or pointer index is out of bounds.",
            OH_Rdb_ErrCode::ColumnOutRange => "Resultset is empty or column index is out of bounds.",
            OH_Rdb_ErrCode::AttachedDatabaseExist => "The database alias already exists.",
            OH_Rdb_ErrCode::ConfigInvalidChange => "StoreConfig is changed.",
            OH_Rdb_ErrCode::NoRowInQuery => "No data meets the condition.",
            OH_Rdb_ErrCode::NotSelect => "The SQL must be a query statement.",
            OH_Rdb_ErrCode::GenericError => "SQLite: Generic error.",
            OH_Rdb_ErrCode::SqliteAbort => "SQLite: Callback routine requested an abort.",
            OH_Rdb_ErrCode::SqlitePerm => "SQLite: Access permission denied.",
            OH_Rdb_ErrCode::SqliteBusy => "SQLite: The database file is locked.",
            OH_Rdb_ErrCode::SqliteLocked => "SQLite: A table in the database is locked.",
            OH_Rdb_ErrCode::SqliteNomem => "SQLite: The database is out of memory.",
            OH_Rdb_ErrCode::SqliteReadonly => "SQLite: Attempt to write a readonly database.",
            OH_Rdb_ErrCode::SqliteIoerr => "SQLite: Some kind of disk I/O error occurred.",
            OH_Rdb_ErrCode::SqliteFull => "SQLite: The database is full.",
            OH_Rdb_ErrCode::SqliteCantopen => "SQLite: Unable to open the database file.",
            OH_Rdb_ErrCode::SqliteToobig => "SQLite: TEXT or BLOB exceeds size limit.",
            OH_Rdb_ErrCode::SqliteConstraint => "SQLite: Abort due to constraint violation.",
            OH_Rdb_ErrCode::SqliteMismatch => "SQLite: Data type mismatch.",
            OH_Rdb_ErrCode::SqliteMisuse => "SQLite: Library used incorrectly.",
            OH_Rdb_ErrCode::WalSizeOverLimit => "The WAL file size over default limit.",
            OH_Rdb_ErrCode::TypeMismatch => "The type of the distributed table does not match.",
            OH_Rdb_ErrCode::NotStageMode => "The operation is supported in the stage model only.",
            OH_Rdb_ErrCode::DataGroupIdInvalid => "Invalid data ground ID.",
            OH_Rdb_ErrCode::GetDataObsMgrClientFail => "Failed to get DataObsMgrClient.",
            OH_Rdb_ErrCode::InternalError | OH_Rdb_ErrCode::NotExist | OH_Rdb_ErrCode::DataTypeNull
            | OH_Rdb_ErrCode::Corrupted | OH_Rdb_ErrCode::E_INVALID_FILE_PATH | OH_Rdb_ErrCode::E_INVALID_ARGS => "Inner error.",
            _ => "Inner error.",
        }
    }
}
// END GENERATED BODY unit.rust.error.err_code_impl

// unit_id: unit.rust.error.version_remap
// description: 根据宿主 API 版本对特定错误码进行重映射（如旧版 API 下将 E_INVALID_SECRET_KEY 转为 E_INVALID_ARGS）。
// BEGIN GENERATED BODY unit.rust.error.version_remap
const E_INVALID_SECRET_KEY: i32 = 14800020;
const E_INVALID_ARGS: i32 = 14800001;
const API_VERSION_THRESHOLD: i32 = 14;

pub fn remap_error_for_api_version(original_code: i32, api_version: i32) -> i32 {
    if original_code == E_INVALID_SECRET_KEY && api_version < API_VERSION_THRESHOLD {
        E_INVALID_ARGS
    } else {
        original_code
    }
}
// END GENERATED BODY unit.rust.error.version_remap

// unit_id: unit.rust.error.error_struct
// description: 错误结构体，包含错误码和人类可读消息。
// BEGIN GENERATED BODY unit.rust.error.error_struct
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error {
    pub code: crate::error::OH_Rdb_ErrCode,
    pub message: String,
}
// END GENERATED BODY unit.rust.error.error_struct

// unit_id: unit.rust.error.error_impl
// description: 提供构造 Error 实例的方法，支持从原生错误码映射、版本适配和自定义消息。
// calls: unit.rust.error.code_mapping, unit.rust.error.version_remap
// requirements_refs: requirements://relational_store/files/interfaces_inner_api_rdb_include_rdb_errno_h, requirements://relational_store/files/frameworks_js_napi_relationalstore_include_napi_rdb_error_h
// BEGIN GENERATED BODY unit.rust.error.error_impl
impl Error {
    /// Create an Error with the given code and message.
    /// Note: For InvalidArgs errors, use `param_error` instead to ensure the standard prefix.
    #[allow(dead_code)]
    pub(crate) fn new(code: crate::error::OH_Rdb_ErrCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }

    /// Create a parameter error with standard 'Parameter error.' prefix.
    pub fn param_error(msg: impl Into<String>) -> Self {
        Self::new(OH_Rdb_ErrCode::InvalidArgs, format!("Parameter error. {}", msg.into()))
    }
    pub fn from_native_error(original_code: i32, additional_msg: &str, api_version: Option<i32>) -> Self {
        let effective_code = if let Some(ver) = api_version {
            crate::error::remap_error_for_api_version(original_code, ver)
        } else {
            original_code
        };
        if let Some((variant, prefix)) = crate::error::lookup_error_entry(effective_code) {
            let message = if additional_msg.is_empty() {
                prefix.to_string()
            } else {
                format!("{} {}", prefix, additional_msg)
            };
            Self {
                code: variant,
                message,
            }
        } else {
            let message = "Inner error.".to_string();
            Self {
                code: crate::error::OH_Rdb_ErrCode::InternalError,
                message,
            }
        }
    }
    pub fn from_native_code_simple(native_code: i32) -> Self {
        Self::from_native_error(native_code, "", None)
    }
}
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[{}] {}", self.code as i32, self.message)
    }
}
// END GENERATED BODY unit.rust.error.error_impl

// unit_id: unit.rust.error.result_alias
// description: 便捷类型别名，使用 crate 定义的 Error 作为错误类型。
// BEGIN GENERATED BODY unit.rust.error.result_alias
pub type Result<T> = std::result::Result<T, Error>;

impl From<OH_Rdb_ErrCode> for Error {
    fn from(code: OH_Rdb_ErrCode) -> Self {
        Error::new(code, code.default_message())
    }
}
// END GENERATED BODY unit.rust.error.result_alias

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lookup_error_entry_for_all_mapped_codes() {
        for &(native, expected_variant, expected_msg) in MAPPING_TABLE {
            let entry = lookup_error_entry(native);
            assert!(
                entry.is_some(),
                "Missing entry for native code {}",
                native
            );
            let (variant, msg) = entry.unwrap();
            assert_eq!(
                variant, expected_variant,
                "Wrong variant for native code {} ({}), expected {:?} got {:?}",
                native, native - E_BASE, expected_variant, variant
            );
            assert_eq!(
                msg, expected_msg,
                "Wrong message for native code {}",
                native
            );
        }
    }

    #[test]
    fn test_from_native_error_uses_correct_code_and_message() {
        for &(native, expected_variant, expected_msg) in MAPPING_TABLE {
            if native == 0 {
                continue;
            }
            let err = Error::from_native_code_simple(native);
            assert_eq!(err.code, expected_variant);
            assert_eq!(err.message, expected_msg);
        }
    }

    #[test]
    fn test_unmapped_code_falls_back_to_internal_error() {
        let unmapped = 999999;
        let err = Error::from_native_code_simple(unmapped);
        assert_eq!(err.code, OH_Rdb_ErrCode::InternalError);
        assert_eq!(err.message, "Inner error.");
    }

    #[test]
    fn test_param_error_prefix() {
        let err = Error::param_error("field cannot be empty");
        assert_eq!(err.code, OH_Rdb_ErrCode::InvalidArgs);
        assert!(err.message.starts_with("Parameter error."));
        assert!(err.message.contains("field cannot be empty"));
    }

    #[test]
    fn test_all_invalid_args_errors_start_with_param_error_prefix() {
        // This test ensures that all commonly-used InvalidArgs messages
        // begin with 'Parameter error.' as required.
        let cases = vec![
            Error::param_error("field cannot be empty"),
            Error::param_error("mode is required for dataChange"),
            Error::param_error("missing database path"),
            Error::param_error("too many columns"),
            Error::param_error("start_row cannot be negative"),
            Error::param_error("device or local_table is empty"),
        ];
        for err in cases {
            assert_eq!(err.code, OH_Rdb_ErrCode::InvalidArgs);
            assert!(
                err.message.starts_with("Parameter error."),
                "Expected 'Parameter error.' prefix, got: '{}'",
                err.message
            );
        }
    }
}
