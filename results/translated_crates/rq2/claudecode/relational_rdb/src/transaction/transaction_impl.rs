//! Transaction Implementation - Scoped transaction with RDB operations.
//!
//! Equivalent to `OHOS::NativeRdb::TransactionImpl`.

use std::sync::{Arc, Mutex};

use crate::types::value_object::{ValueObject, Results};
use crate::types::values_bucket::ValuesBucket;
use crate::types::values_buckets::ValuesBuckets;
use crate::sqlite::connection::{SharedConn, exec_sql, exec_for_value};
use crate::sqlite::sql_builder::{SqliteSqlBuilder, ConflictResolution};

/// Transaction implementation wrapping a dedicated connection.
pub struct TransactionImpl {
    path: String,
    seq_id: u32,
    connection: SharedConn,
    closed: bool,
}

impl TransactionImpl {
    pub const BEGIN_SQLS: [&'static str; 3] = [
        "BEGIN DEFERRED;",
        "BEGIN IMMEDIATE;",
        "BEGIN EXCLUSIVE;",
    ];

    pub fn new(connection: SharedConn, path: impl Into<String>) -> Self {
        TransactionImpl {
            path: path.into(),
            seq_id: 0,
            connection,
            closed: false,
        }
    }

    pub fn create(
        trx_type: i32,
        connection: SharedConn,
        path: impl Into<String>,
    ) -> (i32, Arc<TransactionImpl>) {
        let tx = Arc::new(TransactionImpl::new(connection, path));
        let code = tx.begin(trx_type);
        (code, tx)
    }

    fn begin(&self, trx_type: i32) -> i32 {
        let idx = trx_type.clamp(0, 2) as usize;
        match exec_sql(&self.connection, Self::BEGIN_SQLS[idx], &[]) {
            Ok(_) => 0,
            Err(_) => -1,
        }
    }

    pub fn commit_tx(&self) -> i32 {
        if self.closed { return -1; }
        match exec_sql(&self.connection, "COMMIT;", &[]) {
            Ok(_) => 0,
            Err(_) => -1,
        }
    }

    pub fn rollback_tx(&self) -> i32 {
        if self.closed { return -1; }
        match exec_sql(&self.connection, "ROLLBACK;", &[]) {
            Ok(_) => 0,
            Err(_) => -1,
        }
    }

    pub fn close(&mut self) -> i32 {
        if !self.closed { let _ = self.rollback_tx(); }
        self.closed = true;
        0
    }

    pub fn insert(&self, table: &str, row: &ValuesBucket, resolution: ConflictResolution) -> (i32, i64) {
        if row.is_empty() { return (-804, -1); }
        let columns: Vec<String> = row.columns().cloned().collect();
        let sql = SqliteSqlBuilder::build_insert_string(table, &columns, resolution as i32);
        let args: Vec<ValueObject> = columns.iter().filter_map(|c| row.get(c).cloned()).collect();
        match exec_sql(&self.connection, &sql, &args) {
            Ok(_) => match exec_for_value(&self.connection, "SELECT last_insert_rowid()", &[]) {
                Ok(ValueObject::Int(id)) => (0, id),
                _ => (0, 0),
            }
            Err(_) => (-1, -1),
        }
    }

    pub fn execute(&self, sql: &str, args: &[ValueObject]) -> (i32, ValueObject) {
        match exec_for_value(&self.connection, sql, args) {
            Ok(v) => (0, v),
            Err(_) => (-1, ValueObject::Nil),
        }
    }
}

impl Drop for TransactionImpl {
    fn drop(&mut self) {
        if !self.closed { let _ = self.rollback_tx(); }
    }
}
