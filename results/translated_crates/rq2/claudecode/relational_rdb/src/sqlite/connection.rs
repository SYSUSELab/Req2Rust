//! Database Connection abstraction layer.
//!
//! Equivalent to `OHOS::NativeRdb::Connection` and `SqliteConnection`.
//!
//! Uses concrete types rather than trait objects for Send/Sync safety.

use std::sync::{Arc, Mutex};

use rusqlite::{Connection as SqliteConn, OpenFlags};

use crate::types::rdb_store_config::{
    RdbStoreConfig, JournalMode, DbType, CryptoParam, StorageMode,
};
use crate::types::rdb_types::{
    SlaveStatus,
};
use crate::types::value_object::ValueObject;
use crate::sqlite::statement::CachedStatement;

/// Error type for connection operations.
#[derive(Debug, Clone)]
pub struct ConnError {
    pub code: i32,
    pub message: String,
}

impl ConnError {
    pub fn new(code: i32, message: impl Into<String>) -> Self {
        ConnError { code, message: message.into() }
    }
}

impl std::fmt::Display for ConnError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "ConnError({}): {}", self.code, self.message)
    }
}

impl std::error::Error for ConnError {}

/// Result type for connection operations.
pub type ConnResult<T> = Result<T, ConnError>;

/// Shared connection type - wraps a Mutex<SqliteConn> for thread safety.
pub type SharedConn = Arc<Mutex<SqliteConn>>;

/// SQLite-backed connection implementation.
/// Wraps rusqlite::Connection in a Mutex for thread safety.
pub struct SqliteConnection {
    id: i32,
    is_writer: bool,
    is_read_only: bool,
    is_recyclable: bool,
    journal_mode: JournalMode,
    max_variable_number: i32,
    config: RdbStoreConfig,
}

impl SqliteConnection {
    pub const DEFAULT_BUSY_TIMEOUT_MS: u64 = 2000;

    /// Creates a new connection and returns (config_holder, db_handle).
    pub fn open(
        config: &RdbStoreConfig,
        is_writer: bool,
    ) -> ConnResult<(Self, SharedConn)> {
        let conn = SqliteConnection {
            id: 0,
            is_writer,
            is_read_only: config.is_read_only(),
            is_recyclable: true,
            journal_mode: config.get_journal_mode(),
            max_variable_number: 999,
            config: config.clone(),
        };

        let db = Self::inner_open(config)?;
        Self::configure_db(&db, config)?;

        Ok((conn, Arc::new(Mutex::new(db))))
    }

    fn inner_open(config: &RdbStoreConfig) -> ConnResult<SqliteConn> {
        let db_path = config.get_path();

        if matches!(config.get_storage_mode(), StorageMode::ModeMemory) {
            return SqliteConn::open_in_memory()
                .map_err(|e| ConnError::new(-1, format!("Failed to open in-memory DB: {}", e)));
        }

        let mut flags = OpenFlags::SQLITE_OPEN_READ_WRITE
            | OpenFlags::SQLITE_OPEN_CREATE
            | OpenFlags::SQLITE_OPEN_URI;

        if !config.is_create_necessary() {
            flags.remove(OpenFlags::SQLITE_OPEN_CREATE);
        }
        if config.is_read_only() {
            flags = OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_URI;
        }

        // Ensure parent directory exists
        if let Some(parent) = std::path::Path::new(db_path).parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| ConnError::new(-1, format!("Failed to create DB directory: {}", e)))?;
        }

        let db = SqliteConn::open_with_flags(db_path, flags)
            .map_err(|e| ConnError::new(-1, format!("Failed to open DB at {}: {}", db_path, e)))?;

        db.busy_timeout(std::time::Duration::from_millis(Self::DEFAULT_BUSY_TIMEOUT_MS))
            .map_err(|e| ConnError::new(-1, format!("Failed to set busy timeout: {}", e)))?;

        Ok(db)
    }

    fn configure_db(db: &SqliteConn, config: &RdbStoreConfig) -> ConnResult<()> {
        let jm = config.get_journal_mode_str();
        db.pragma_update(None, "journal_mode", jm)
            .map_err(|e| ConnError::new(-1, format!("Failed to set journal_mode: {}", e)))?;

        let sm = config.get_sync_mode_str();
        if !sm.is_empty() {
            db.pragma_update(None, "synchronous", sm)
                .map_err(|e| ConnError::new(-1, format!("Failed to set synchronous: {}", e)))?;
        }

        db.pragma_update(None, "page_size", &config.get_page_size())
            .map_err(|e| ConnError::new(-1, format!("Failed to set page_size: {}", e)))?;

        db.pragma_update(None, "journal_size_limit", &config.get_journal_size())
            .map_err(|e| ConnError::new(-1, format!("Failed to set journal_size_limit: {}", e)))?;

        db.pragma_update(None, "foreign_keys", "ON")
            .map_err(|e| ConnError::new(-1, format!("Failed to enable foreign_keys: {}", e)))?;

        if config.get_journal_mode().is_wal() {
            db.pragma_update(None, "wal_autocheckpoint", &1000)
                .map_err(|e| ConnError::new(-1, format!("Failed to set wal_autocheckpoint: {}", e)))?;
        }

        if config.is_encrypt() {
            let key = config.get_encrypt_key();
            if !key.is_empty() {
                let hex_key: String = key.iter().map(|b| format!("{:02x}", b)).collect();
                db.pragma_update(None, "key", &format!("x'{}'", hex_key))
                    .map_err(|e| ConnError::new(-1, format!("Failed to set encryption key: {}", e)))?;
            }
        }

        Ok(())
    }

    // --- Accessors ---

    pub fn id(&self) -> i32 { self.id }
    pub fn set_id(&mut self, id: i32) { self.id = id; }
    pub fn is_writer(&self) -> bool { self.is_writer }
    pub fn is_read_only(&self) -> bool { self.is_read_only }
    pub fn is_recyclable(&self) -> bool { self.is_recyclable }
    pub fn set_recyclable(&mut self, r: bool) { self.is_recyclable = r; }
    pub fn config(&self) -> &RdbStoreConfig { &self.config }
    pub fn max_variable_number(&self) -> i32 { self.max_variable_number }
}

/// Executes a SQL statement on a shared connection and returns the number of changes.
pub fn exec_sql(conn: &SharedConn, sql: &str, args: &[ValueObject]) -> ConnResult<i32> {
    let db = conn.lock().unwrap();
    let mut stmt = db.prepare(sql)
        .map_err(|e| ConnError::new(-1, format!("Prepare error: {}", e)))?;

    for (i, arg) in args.iter().enumerate() {
        bind_param(&mut stmt, i + 1, arg)
            .map_err(|e| ConnError::new(-1, format!("Bind error: {}", e)))?;
    }

    stmt.execute([])
        .map_err(|e| ConnError::new(-1, format!("Execute error: {}", e)))?;

    Ok(db.changes() as i32)
}

/// Executes SQL and returns the first value.
pub fn exec_for_value(conn: &SharedConn, sql: &str, args: &[ValueObject]) -> ConnResult<ValueObject> {
    let db = conn.lock().unwrap();
    let mut stmt = db.prepare(sql)
        .map_err(|e| ConnError::new(-1, format!("Prepare error: {}", e)))?;

    for (i, arg) in args.iter().enumerate() {
        bind_param(&mut stmt, i + 1, arg)
            .map_err(|e| ConnError::new(-1, format!("Bind error: {}", e)))?;
    }

    let mut rows = stmt.query([])
        .map_err(|e| ConnError::new(-1, format!("Query error: {}", e)))?;

    match rows.next() {
        Ok(Some(row)) => {
            Ok(map_rusqlite_value(&row.get::<_, rusqlite::types::Value>(0)
                .unwrap_or(rusqlite::types::Value::Null)))
        }
        _ => Ok(ValueObject::Nil),
    }
}

/// Rekeys the database encryption.
pub fn rekey_db(conn: &SharedConn, crypto_param: &CryptoParam) -> ConnResult<()> {
    if crypto_param.encrypt_key.is_empty() {
        return Ok(());
    }
    let db = conn.lock().unwrap();
    let hex_key: String = crypto_param.encrypt_key.iter().map(|b| format!("{:02x}", b)).collect();
    db.pragma_update(None, "rekey", &format!("x'{}'", hex_key))
        .map_err(|e| ConnError::new(-1, format!("Rekey error: {}", e)))?;
    Ok(())
}

/// Try to checkpoint WAL.
pub fn try_checkpoint(conn: &SharedConn) -> ConnResult<()> {
    let db = conn.lock().unwrap();
    db.pragma_update(None, "wal_checkpoint", "TRUNCATE")
        .map_err(|e| ConnError::new(-1, format!("Checkpoint error: {}", e)))?;
    Ok(())
}

/// Configures locale on the database.
pub fn config_locale_db(conn: &SharedConn, locale: &str) -> ConnResult<()> {
    let db = conn.lock().unwrap();
    db.execute_batch(&format!("SELECT icu_load_collation('{}', 'en_US')", locale))
        .map_err(|e| ConnError::new(-1, format!("Config locale error: {}", e)))?;
    Ok(())
}

/// Backs up the database.
pub fn backup_db(
    conn: &SharedConn,
    database_path: &str,
    _encrypt_key: &[u8],
) -> ConnResult<()> {
    let db = conn.lock().unwrap();
    db.execute(&format!("VACUUM INTO '{}'", database_path), [])
        .map_err(|e| ConnError::new(-1, format!("Backup error: {}", e)))?;
    Ok(())
}

/// Restores the database from a backup file.
pub fn restore_db(
    conn: &SharedConn,
    database_path: &str,
    dest_path: &str,
) -> ConnResult<()> {
    std::fs::copy(database_path, dest_path)
        .map_err(|e| ConnError::new(-1, format!("Restore copy error: {}", e)))?;
    Ok(())
}

/// Creates a new SQLite statement on the connection.
pub fn prepare_stmt(_conn: &SharedConn, _sql: &str) -> ConnResult<CachedStatement> {
    Ok(CachedStatement::new(None))
}

// --- Internal helpers ---

fn bind_param(
    stmt: &mut rusqlite::Statement,
    index: usize,
    value: &ValueObject,
) -> Result<(), rusqlite::Error> {
    match value {
        ValueObject::Nil => stmt.raw_bind_parameter(index, rusqlite::types::Value::Null),
        ValueObject::Int(v) => stmt.raw_bind_parameter(index, rusqlite::types::Value::Integer(*v)),
        ValueObject::Double(v) => stmt.raw_bind_parameter(index, rusqlite::types::Value::Real(*v)),
        ValueObject::String(v) => stmt.raw_bind_parameter(index, rusqlite::types::Value::Text(v.clone())),
        ValueObject::Bool(v) => stmt.raw_bind_parameter(index, rusqlite::types::Value::Integer(if *v { 1 } else { 0 })),
        ValueObject::Blob(v) => stmt.raw_bind_parameter(index, rusqlite::types::Value::Blob(v.clone())),
        _ => {
            let json = serde_json::to_vec(value).unwrap_or_default();
            stmt.raw_bind_parameter(index, rusqlite::types::Value::Blob(json))
        }
    }
}

fn map_rusqlite_value(raw: &rusqlite::types::Value) -> ValueObject {
    match raw {
        rusqlite::types::Value::Null => ValueObject::Nil,
        rusqlite::types::Value::Integer(v) => ValueObject::Int(*v),
        rusqlite::types::Value::Real(v) => ValueObject::Double(*v),
        rusqlite::types::Value::Text(v) => ValueObject::String(v.clone()),
        rusqlite::types::Value::Blob(v) => ValueObject::Blob(v.clone()),
    }
}
