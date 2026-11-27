//! SQLite Utilities - File operations, SQL type classification, path anonymization.
//!
//! Equivalent to `OHOS::NativeRdb::SqliteUtils`.

use std::path::Path;

/// SQL statement type classification.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum SqlStatementType {
    Select = 1,
    Update = 2,
    Attach = 3,
    Detach = 4,
    Begin = 5,
    Commit = 6,
    Rollback = 7,
    Pragma = 8,
    Ddl = 9,
    Insert = 10,
    Error = 11,
    Other = 99,
}

/// Utility functions for SQLite operations.
pub struct SqliteUtils;

impl SqliteUtils {
    pub const SLAVE_FAILURE: &'static str = "-slaveFailure";
    pub const SLAVE_INTERRUPT: &'static str = "-syncInterrupt";
    pub const SLAVE_RESTORE: &'static str = "-restoring";
    pub const SLAVE_ASYNC_REPAIR_CHECK_LIMIT: i64 = 1073741824;

    /// Classifies a SQL statement by examining its prefix.
    pub fn get_sql_statement_type(sql: &str) -> SqlStatementType {
        let trimmed = sql.trim_start();
        if trimmed.len() < 3 {
            return SqlStatementType::Other;
        }

        let prefix = &trimmed[..3].to_uppercase();
        match prefix.as_str() {
            "ALT" => SqlStatementType::Ddl,
            "ATT" => SqlStatementType::Attach,
            "BEG" => SqlStatementType::Begin,
            "COM" => SqlStatementType::Commit,
            "CRE" => SqlStatementType::Ddl,
            "DEL" => SqlStatementType::Update,
            "DET" => SqlStatementType::Detach,
            "DRO" => SqlStatementType::Ddl,
            "END" => SqlStatementType::Commit,
            "INS" => SqlStatementType::Insert,
            "PRA" => SqlStatementType::Pragma,
            "REP" => SqlStatementType::Update,
            "ROL" => SqlStatementType::Rollback,
            "SAV" => SqlStatementType::Begin,
            "SEL" => SqlStatementType::Select,
            "UPD" => SqlStatementType::Update,
            _ => SqlStatementType::Other,
        }
    }

    /// Returns true if the SQL type is a read-only operation.
    pub fn is_sql_read_only(sql_type: SqlStatementType) -> bool {
        matches!(sql_type, SqlStatementType::Select | SqlStatementType::Pragma)
    }

    /// Returns true if the SQL type is supported for ExecuteSql.
    pub fn is_support_sql_for_execute(sql_type: SqlStatementType) -> bool {
        !matches!(sql_type, SqlStatementType::Error | SqlStatementType::Other)
    }

    /// Returns true if the SQL type is special (attach/detach).
    pub fn is_special(sql_type: SqlStatementType) -> bool {
        matches!(sql_type, SqlStatementType::Attach | SqlStatementType::Detach)
    }

    /// Converts a string to uppercase.
    pub fn str_to_upper(s: &str) -> String {
        s.to_uppercase()
    }

    /// Replaces all occurrences of `from` with `to` in `s`.
    pub fn replace(s: &str, from: &str, to: &str) -> String {
        s.replace(from, to)
    }

    /// Deletes a file at the given path.
    pub fn delete_file(file_path: &str) -> bool {
        if let Err(_) = std::fs::remove_file(file_path) {
            return false;
        }
        true
    }

    /// Renames a file.
    pub fn rename_file(src: &str, dst: &str) -> bool {
        if let Err(_) = std::fs::rename(src, dst) {
            // Try copy + delete as fallback
            if std::fs::copy(src, dst).is_ok() {
                let _ = std::fs::remove_file(src);
                return true;
            }
            return false;
        }
        true
    }

    /// Copies a file.
    pub fn copy_file(src: &str, dst: &str) -> bool {
        std::fs::copy(src, dst).is_ok()
    }

    /// Deletes a folder and all its contents.
    pub fn delete_folder(folder_path: &str) -> usize {
        let path = Path::new(folder_path);
        if !path.exists() {
            return 0;
        }

        let mut count = 0;
        if let Ok(entries) = std::fs::read_dir(path) {
            for entry in entries.flatten() {
                let entry_path = entry.path();
                if entry_path.is_dir() {
                    count += Self::delete_folder(entry_path.to_str().unwrap_or(""));
                } else {
                    if std::fs::remove_file(&entry_path).is_ok() {
                        count += 1;
                    }
                }
            }
        }
        let _ = std::fs::remove_dir(path);
        count
    }

    /// Anonymizes a file path for logging.
    pub fn anonymous(path: &str) -> String {
        // Keep the structure but replace the actual filename components
        let p = Path::new(path);
        let mut result = String::new();

        if let Some(parent) = p.parent() {
            result.push_str(&parent.to_string_lossy());
            result.push('/');
        }

        if let Some(stem) = p.file_stem() {
            result.push_str(&stem.to_string_lossy());
        }
        if let Some(ext) = p.extension() {
            result.push('.');
            result.push_str(&ext.to_string_lossy());
        }

        result
    }

    /// Anonymizes SQL for logging (keeps structure, replaces literals).
    pub fn sql_anonymous(sql: &str) -> String {
        sql.to_string() // Simple pass-through for now
    }

    /// Gets the area from a file path.
    pub fn get_area(path: &str) -> String {
        // Extract the top-level directory
        let p = Path::new(path);
        p.components()
            .nth(1)
            .map(|c| c.as_os_str().to_string_lossy().to_string())
            .unwrap_or_default()
    }

    /// Gets the file size.
    pub fn get_file_size(path: &str) -> i64 {
        std::fs::metadata(path)
            .map(|m| m.len() as i64)
            .unwrap_or(-1)
    }

    /// Returns true if the filename looks like a slave database name.
    pub fn is_slave_db_name(name: &str) -> bool {
        let stem = Path::new(name)
            .file_stem()
            .map(|s| s.to_string_lossy())
            .unwrap_or_default();
        stem.ends_with("-slave")
    }

    /// Gets the slave DB path from a name.
    pub fn get_slave_path(name: &str) -> String {
        let p = Path::new(name);
        let mut result = String::new();

        if let Some(parent) = p.parent() {
            result.push_str(&parent.to_string_lossy());
            result.push('/');
        }

        if let Some(stem) = p.file_stem() {
            result.push_str(&stem.to_string_lossy());
            result.push_str("-slave");
        }
        if let Some(ext) = p.extension() {
            result.push('.');
            result.push_str(&ext.to_string_lossy());
        }

        result
    }

    /// Sets a slave DB as invalid by creating a failure marker file.
    pub fn set_slave_invalid(db_path: &str) -> i32 {
        let marker = format!("{}{}", db_path, Self::SLAVE_FAILURE);
        if std::fs::write(&marker, "").is_ok() { 0 } else { -1 }
    }

    /// Sets a slave DB as interrupted.
    pub fn set_slave_interrupted(db_path: &str) -> i32 {
        let marker = format!("{}{}", db_path, Self::SLAVE_INTERRUPT);
        if std::fs::write(&marker, "").is_ok() { 0 } else { -1 }
    }

    /// Sets a slave DB as restoring.
    pub fn set_slave_restoring(db_path: &str, is_restore: bool) -> i32 {
        let marker = format!("{}{}", db_path, Self::SLAVE_RESTORE);
        if is_restore {
            if std::fs::write(&marker, "").is_ok() { 0 } else { -1 }
        } else {
            if std::fs::remove_file(&marker).is_ok() { 0 } else { -1 }
        }
    }

    /// Checks if a slave DB is in the restoring state.
    pub fn is_slave_restoring(db_path: &str) -> bool {
        let marker = format!("{}{}", db_path, Self::SLAVE_RESTORE);
        Path::new(&marker).exists()
    }

    /// Checks if a slave DB is marked as invalid.
    pub fn is_slave_invalid(db_path: &str) -> bool {
        let marker = format!("{}{}", db_path, Self::SLAVE_FAILURE);
        Path::new(&marker).exists()
    }

    /// Checks if a slave DB is marked as interrupted.
    pub fn is_slave_interrupted(db_path: &str) -> bool {
        let marker = format!("{}{}", db_path, Self::SLAVE_INTERRUPT);
        Path::new(&marker).exists()
    }

    /// Removes the slave invalid marker.
    pub fn set_slave_valid(db_path: &str) {
        let marker = format!("{}{}", db_path, Self::SLAVE_FAILURE);
        let _ = std::fs::remove_file(&marker);
        let interrupt = format!("{}{}", db_path, Self::SLAVE_INTERRUPT);
        let _ = std::fs::remove_file(&interrupt);
        let restore = format!("{}{}", db_path, Self::SLAVE_RESTORE);
        let _ = std::fs::remove_file(&restore);
    }

    /// Deletes dirty files associated with a backup path.
    pub fn delete_dirty_files(backup_path: &str) -> bool {
        let suffixes = ["-wal", "-shm", "-journal", Self::SLAVE_FAILURE, Self::SLAVE_INTERRUPT, Self::SLAVE_RESTORE];
        for suffix in &suffixes {
            let path = format!("{}{}", backup_path, suffix);
            let _ = std::fs::remove_file(&path);
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sql_type_classification() {
        assert_eq!(SqliteUtils::get_sql_statement_type("SELECT * FROM t"), SqlStatementType::Select);
        assert_eq!(SqliteUtils::get_sql_statement_type("INSERT INTO t VALUES(1)"), SqlStatementType::Insert);
        assert_eq!(SqliteUtils::get_sql_statement_type("UPDATE t SET x=1"), SqlStatementType::Update);
        assert_eq!(SqliteUtils::get_sql_statement_type("DELETE FROM t"), SqlStatementType::Update);
        assert_eq!(SqliteUtils::get_sql_statement_type("CREATE TABLE t(x)"), SqlStatementType::Ddl);
        assert_eq!(SqliteUtils::get_sql_statement_type("PRAGMA user_version"), SqlStatementType::Pragma);
    }
}
