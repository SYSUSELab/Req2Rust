// Copyright (c) 2024-2025 Huawei Device Co., Ltd.
// Translated from: persistenceadapter/rdbadapter/irdb_adapter.h
//
// IRdbAdapter trait for RDB (RDBMS) store operations.

use std::collections::HashMap;

use crate::common::errors::{DpError, DpResult};

/// Trait defining the interface for RDB (SQL database) adapters.
/// All RDB implementations must implement this trait.
pub trait IRdbAdapter: Send + Sync {
    /// Initialize the RDB store.
    fn init(&self) -> DpResult<()>;

    /// Uninitialize the RDB store.
    fn uninit(&self) -> DpResult<()>;

    /// Insert a row into the specified table. Returns the new row ID.
    fn put(&self, table: &str, values: &HashMap<String, String>) -> DpResult<i64>;

    /// Delete rows from the specified table matching where clause.
    fn delete(&self, table: &str, where_clause: &str, bind_args: &[String]) -> DpResult<i32>;

    /// Update rows in the specified table matching where clause.
    fn update(&self, table: &str, values: &HashMap<String, String>, where_clause: &str, bind_args: &[String]) -> DpResult<i32>;

    /// Execute a SQL query and return results as a vector of hashmaps.
    fn get(&self, sql: &str, bind_args: &[String]) -> DpResult<Vec<HashMap<String, String>>>;

    /// Create a table using the given SQL statement.
    fn create_table(&self, sql: &str) -> DpResult<()>;

    /// Check if the RDB adapter has been initialized.
    fn is_init(&self) -> bool;
}
