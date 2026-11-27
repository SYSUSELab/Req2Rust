//! # relational_rdb
//!
//! Rust translation of the OHOS `foundation/distributeddatamgr/relational_store/frameworks/native/rdb` module.
//!
//! This crate provides a relational database abstraction layer supporting SQLite and GRD/Vector backends,
//! with encryption, connection pooling, transaction management, result sets, and master/slave replication.

pub mod types;
pub mod sqlite;
pub mod store;
pub mod security;
pub mod result_set;
pub mod transaction;
pub mod util;

// Re-export key types at crate level
pub use types::value_object::ValueObject;
pub use types::values_bucket::ValuesBucket;
pub use types::values_buckets::ValuesBuckets;
pub use types::rdb_types::*;
pub use types::rdb_store_config::RdbStoreConfig;
pub use store::rdb_store::RdbStore;
pub use store::rdb_store_impl::RdbStoreImpl;
pub use security::security_manager::RdbSecurityManager;
