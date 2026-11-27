//! Statement abstraction - SQL statement execution wrapper.
//!
//! Equivalent to `OHOS::NativeRdb::Statement` and `SqliteStatement`.

use crate::types::value_object::ValueObject;
use crate::types::values_bucket::ValuesBucket;
use crate::types::rdb_store_config::RdbStoreConfig;

/// Result type for statement operations.
pub type StmtResult<T> = Result<T, StmtError>;

/// Error type for statement operations.
#[derive(Debug, Clone)]
pub struct StmtError {
    pub code: i32,
    pub message: String,
}

impl StmtError {
    pub fn new(code: i32, message: impl Into<String>) -> Self {
        StmtError { code, message: message.into() }
    }
}

impl std::fmt::Display for StmtError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "StmtError({}): {}", self.code, self.message)
    }
}

impl std::error::Error for StmtError {}

/// Cached query result - stores rows after execution for step-based access.
#[derive(Debug, Clone)]
pub struct CachedStatement {
    /// The SQL that produced this result
    sql: String,
    /// Bind arguments used
    args: Vec<ValueObject>,
    /// Cached rows
    rows: Vec<Vec<ValueObject>>,
    /// Column names
    columns: Vec<String>,
    /// Column count
    column_count: i32,
    /// Current position
    position: i32,
    /// Number of changes (for DML)
    changes: i32,
    /// Last insert row ID
    last_insert_id: i64,
    /// Whether this is a read-only query
    is_read_only: bool,
    /// Configuration reference
    config: Option<RdbStoreConfig>,
}

impl CachedStatement {
    /// Creates a new empty cached statement.
    pub fn new(config: Option<RdbStoreConfig>) -> Self {
        CachedStatement {
            sql: String::new(),
            args: Vec::new(),
            rows: Vec::new(),
            columns: Vec::new(),
            column_count: 0,
            position: -1,
            changes: 0,
            last_insert_id: 0,
            is_read_only: false,
            config,
        }
    }

    /// Creates a cached statement from query results.
    pub fn from_query(
        sql: String,
        args: Vec<ValueObject>,
        rows: Vec<Vec<ValueObject>>,
        columns: Vec<String>,
        is_read_only: bool,
        config: Option<RdbStoreConfig>,
    ) -> Self {
        let col_count = columns.len() as i32;
        CachedStatement {
            sql,
            args,
            rows,
            columns,
            column_count: col_count,
            position: -1,
            changes: 0,
            last_insert_id: 0,
            is_read_only,
            config,
        }
    }

    /// Creates a cached statement for DML (insert/update/delete).
    pub fn from_dml(
        sql: String,
        args: Vec<ValueObject>,
        changes: i32,
        last_insert_id: i64,
        config: Option<RdbStoreConfig>,
    ) -> Self {
        CachedStatement {
            sql,
            args,
            rows: Vec::new(),
            columns: Vec::new(),
            column_count: 0,
            position: -1,
            changes,
            last_insert_id,
            is_read_only: false,
            config,
        }
    }

    pub fn prepare(&mut self, sql: &str) -> StmtResult<()> {
        self.sql = sql.to_string();
        Ok(())
    }

    pub fn bind(&mut self, args: &[ValueObject]) -> StmtResult<()> {
        self.args = args.to_vec();
        Ok(())
    }

    pub fn count(&self) -> StmtResult<i32> {
        Ok(self.rows.len() as i32)
    }

    pub fn step(&mut self) -> StmtResult<()> {
        self.position += 1;
        if self.position >= self.rows.len() as i32 {
            Err(StmtError::new(101, "No more rows"))
        } else {
            Ok(())
        }
    }

    pub fn reset(&mut self) -> StmtResult<()> {
        self.position = -1;
        Ok(())
    }

    pub fn finalize(&mut self) -> StmtResult<()> {
        self.rows.clear();
        self.position = -1;
        Ok(())
    }

    pub fn changes(&self) -> i32 {
        self.changes
    }

    pub fn last_insert_row_id(&self) -> i64 {
        self.last_insert_id
    }

    pub fn get_column_count(&self) -> i32 {
        self.column_count
    }

    pub fn get_column_name(&self, index: i32) -> StmtResult<String> {
        if index >= 0 && (index as usize) < self.columns.len() {
            Ok(self.columns[index as usize].clone())
        } else {
            Err(StmtError::new(-1, "Invalid column index"))
        }
    }

    pub fn get_column_type(&self, _index: i32) -> StmtResult<i32> {
        Ok(0)
    }

    pub fn get_size(&self, _index: i32) -> StmtResult<usize> {
        if self.position >= 0 && (self.position as usize) < self.rows.len() {
            let row = &self.rows[self.position as usize];
            Ok(row.len())
        } else {
            Ok(0)
        }
    }

    pub fn get_column(&self, index: i32) -> StmtResult<ValueObject> {
        if self.position < 0 {
            return Err(StmtError::new(-1, "Not on a valid row"));
        }
        let row_idx = self.position as usize;
        if row_idx >= self.rows.len() {
            return Err(StmtError::new(-1, "Row out of bounds"));
        }
        let col_idx = index as usize;
        if col_idx >= self.rows[row_idx].len() {
            return Err(StmtError::new(-1, "Column out of bounds"));
        }
        Ok(self.rows[row_idx][col_idx].clone())
    }

    pub fn get_rows(&self, max_count: u32) -> StmtResult<Vec<ValuesBucket>> {
        let start = if self.position >= 0 {
            (self.position as usize).min(self.rows.len())
        } else {
            0
        };
        let end = (start + max_count as usize).min(self.rows.len());

        let mut result = Vec::new();
        for row_idx in start..end {
            let mut bucket = ValuesBucket::with_capacity(self.column_count as usize);
            for (col_idx, col_name) in self.columns.iter().enumerate() {
                if col_idx < self.rows[row_idx].len() {
                    bucket.put_value(col_name, self.rows[row_idx][col_idx].clone());
                }
            }
            result.push(bucket);
        }
        Ok(result)
    }

    pub fn read_only(&self) -> bool {
        self.is_read_only
    }

    pub fn config(&self) -> Option<&RdbStoreConfig> {
        self.config.as_ref()
    }

    pub fn sql(&self) -> &str {
        &self.sql
    }

    pub fn args(&self) -> &[ValueObject] {
        &self.args
    }
}

/// Re-export CachedStatement as the primary statement type.
pub type SqliteStatement = CachedStatement;

/// Trait for statements (used in result sets).
pub trait Statement: Send + Sync {
    fn prepare(&mut self, sql: &str) -> StmtResult<()>;
    fn bind(&mut self, args: &[ValueObject]) -> StmtResult<()>;
    fn count(&self) -> StmtResult<i32>;
    fn step(&mut self) -> StmtResult<()>;
    fn reset(&mut self) -> StmtResult<()>;
    fn finalize(&mut self) -> StmtResult<()>;
    fn execute(&mut self, args: &[ValueObject]) -> StmtResult<()>;
    fn execute_for_value(&mut self, args: &[ValueObject]) -> StmtResult<ValueObject>;
    fn changes(&self) -> i32;
    fn last_insert_row_id(&self) -> i64;
    fn get_column_count(&self) -> i32;
    fn get_column_name(&self, index: i32) -> StmtResult<String>;
    fn get_column_type(&self, index: i32) -> StmtResult<i32>;
    fn get_size(&self, index: i32) -> StmtResult<usize>;
    fn get_column(&self, index: i32) -> StmtResult<ValueObject>;
    fn get_rows(&self, max_count: u32) -> StmtResult<Vec<ValuesBucket>>;
    fn read_only(&self) -> bool;
}

impl Statement for CachedStatement {
    fn prepare(&mut self, sql: &str) -> StmtResult<()> { self.prepare(sql) }
    fn bind(&mut self, args: &[ValueObject]) -> StmtResult<()> { self.bind(args) }
    fn count(&self) -> StmtResult<i32> { self.count() }
    fn step(&mut self) -> StmtResult<()> { self.step() }
    fn reset(&mut self) -> StmtResult<()> { self.reset() }
    fn finalize(&mut self) -> StmtResult<()> { self.finalize() }
    fn execute(&mut self, _args: &[ValueObject]) -> StmtResult<()> {
        // Already executed - results are cached
        Ok(())
    }
    fn execute_for_value(&mut self, _args: &[ValueObject]) -> StmtResult<ValueObject> {
        if self.rows.is_empty() || self.rows[0].is_empty() {
            Ok(ValueObject::Nil)
        } else {
            Ok(self.rows[0][0].clone())
        }
    }
    fn changes(&self) -> i32 { self.changes() }
    fn last_insert_row_id(&self) -> i64 { self.last_insert_row_id() }
    fn get_column_count(&self) -> i32 { self.get_column_count() }
    fn get_column_name(&self, idx: i32) -> StmtResult<String> { self.get_column_name(idx) }
    fn get_column_type(&self, idx: i32) -> StmtResult<i32> { self.get_column_type(idx) }
    fn get_size(&self, idx: i32) -> StmtResult<usize> { self.get_size(idx) }
    fn get_column(&self, idx: i32) -> StmtResult<ValueObject> { self.get_column(idx) }
    fn get_rows(&self, max: u32) -> StmtResult<Vec<ValuesBucket>> { self.get_rows(max) }
    fn read_only(&self) -> bool { self.read_only() }
}
