//! SQLite Error Code Mapping - Maps SQLite error codes to RDB error codes.
//!
//! Equivalent to `OHOS::NativeRdb::SqliteErrno`.

/// Maps a SQLite extended error code to an RDB error code.
pub fn map_sqlite_errno(sqlite_err: i32) -> i32 {
    use rusqlite::ErrorCode;

    // Define a sorted table for binary search (compile-time optimization)
    const ERRNO_MAP: &[(i32, i32)] = &[
        // SQLite error              RDB error
        (0, 0),                      // SQLITE_OK -> E_OK
        (1, -1),                     // SQLITE_ERROR -> E_ERROR
        (2, -2),                     // SQLITE_INTERNAL -> E_ERROR
        (3, -3),                     // SQLITE_PERM -> E_PERMISSION
        (4, -4),                     // SQLITE_ABORT -> E_ABORT
        (5, -5),                     // SQLITE_BUSY -> E_BUSY
        (6, -6),                     // SQLITE_LOCKED -> E_LOCKED
        (7, -7),                     // SQLITE_NOMEM -> E_NOMEM
        (8, -8),                     // SQLITE_READONLY -> E_READONLY
        (10, -10),                   // SQLITE_IOERR -> E_IOERR
        (11, -11),                   // SQLITE_CORRUPT -> E_CORRUPT
        (13, -13),                   // SQLITE_FULL -> E_FULL
        (14, -14),                   // SQLITE_CANTOPEN -> E_CANTOPEN
        (19, -19),                   // SQLITE_CONSTRAINT -> E_CONSTRAINT
        (20, -20),                   // SQLITE_MISMATCH -> E_TYPE_MISMATCH
        (21, -21),                   // SQLITE_MISUSE -> E_MISUSE
        (25, -25),                   // SQLITE_RANGE -> E_RANGE
        (26, -26),                   // SQLITE_NOTADB -> E_NOTADB
    ];

    // Binary search in sorted table
    match ERRNO_MAP.binary_search_by_key(&sqlite_err, |&(k, _)| k) {
        Ok(idx) => ERRNO_MAP[idx].1,
        Err(_) => -1, // Default to generic error
    }
}

/// RDB error code constants.
pub mod rdb_errno {
    pub const E_OK: i32 = 0;
    pub const E_ERROR: i32 = -1;
    pub const E_PERMISSION: i32 = -3;
    pub const E_ABORT: i32 = -4;
    pub const E_BUSY: i32 = -5;
    pub const E_LOCKED: i32 = -6;
    pub const E_NOMEM: i32 = -7;
    pub const E_READONLY: i32 = -8;
    pub const E_IOERR: i32 = -10;
    pub const E_CORRUPT: i32 = -11;
    pub const E_FULL: i32 = -13;
    pub const E_CANTOPEN: i32 = -14;
    pub const E_CONSTRAINT: i32 = -19;
    pub const E_TYPE_MISMATCH: i32 = -20;
    pub const E_MISUSE: i32 = -21;
    pub const E_RANGE: i32 = -25;
    pub const E_NOTADB: i32 = -26;
    pub const E_NOT_SUPPORT: i32 = -801;
    pub const E_INVALID_ARGS: i32 = -802;
    pub const E_DB_NOT_EXIST: i32 = -803;
    pub const E_EMPTY_VALUES_BUCKET: i32 = -804;
    pub const E_EXECUTE_RESULT_INCORRECT: i32 = -805;
    pub const E_DB_NOT_OPEN: i32 = -806;
    pub const E_INVALID_FILE_PATH: i32 = -807;
    pub const E_ENCRYPT_FAIL: i32 = -808;
    pub const E_KEY_FILE_OPEN_FAIL: i32 = -809;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_map_common_errors() {
        assert_eq!(map_sqlite_errno(0), rdb_errno::E_OK);
        assert_eq!(map_sqlite_errno(5), rdb_errno::E_BUSY);
        assert_eq!(map_sqlite_errno(6), rdb_errno::E_LOCKED);
        assert_eq!(map_sqlite_errno(11), rdb_errno::E_CORRUPT);
        assert_eq!(map_sqlite_errno(19), rdb_errno::E_CONSTRAINT);
        assert_eq!(map_sqlite_errno(999), -1); // unknown
    }
}
