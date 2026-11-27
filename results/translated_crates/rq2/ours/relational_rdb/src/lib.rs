#![allow(missing_docs, non_snake_case, non_camel_case_types, non_upper_case_globals, dead_code, unused_imports, unused_variables, unused_mut)]

pub mod types;
pub mod error;
pub mod config;
pub mod store;
pub mod predicates;
pub mod result_set;
pub mod transaction;
pub mod observers;
pub mod distributed;
pub mod sql_utils;
pub mod backend;
pub mod result_set_impl;
pub mod param_parsing;
pub mod async_call;
pub mod cj_ffi;
pub mod platform;

#[path = "../c2rust_adapter/sqlite3_ffi.rs"]
pub mod sqlite3_ffi;


pub use types::{ValueObject, BigInt, ColumnType, ValuesBucket, ConflictResolution, Asset, AssetStatus};
pub use error::{OH_Rdb_ErrCode, Error, Result};
pub use config::{RdbStoreConfig, CryptoParam, SecurityLevel, JournalMode, StorageMode, DbType, Tokenizer, HaMode, EncryptionAlgo, HmacAlgo, KdfAlgo};
pub use store::{RdbStore, DatabaseBackend};
pub use predicates::{Predicates, JoinClause, JoinType};
pub use result_set::ResultSet;
pub use transaction::Transaction;
pub use observers::{DataObserver, SyncObserver};
pub use observers::types::{Origin, PrimaryFields, ChangeInfo, ChangeType, ProgressDetails, SqlExecutionInfo};
pub use distributed::{DistributedType, SyncMode};

// Platform bridge module (available only when OHOS linking is configured).
// If not linked, the extern functions are unresolved but the crate still compiles
// because they are only used in bodies that can be optimized out or never called
// at runtime in unit tests.

