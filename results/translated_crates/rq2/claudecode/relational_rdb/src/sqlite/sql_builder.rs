//! SQL Query Builder - Builds SQL statements from predicates and configuration.
//!
//! Equivalent to `OHOS::NativeRdb::SqliteSqlBuilder`.

use crate::types::value_object::ValueObject;

/// Builds SQL query strings from predicates and parameters.
pub struct SqliteSqlBuilder;

impl SqliteSqlBuilder {
    /// Builds a SELECT query string.
    pub fn build_query_string(
        distinct: bool,
        table: &str,
        join_clause: &str,
        columns: &[String],
        where_clause: &str,
        group_by: &str,
        index_name: &str,
        order_by: &str,
        limit: i32,
        offset: i32,
    ) -> String {
        let mut sql = String::from("SELECT ");

        if distinct {
            sql.push_str("DISTINCT ");
        }

        if columns.is_empty() {
            sql.push('*');
        } else {
            sql.push_str(&columns.join(", "));
        }

        sql.push_str(" FROM ");
        sql.push_str(table);

        if !join_clause.is_empty() {
            sql.push(' ');
            sql.push_str(join_clause);
        }

        if !where_clause.is_empty() {
            sql.push_str(" WHERE ");
            sql.push_str(where_clause);
        }

        if !group_by.is_empty() {
            sql.push_str(" GROUP BY ");
            sql.push_str(group_by);
        }

        if !order_by.is_empty() {
            sql.push_str(" ORDER BY ");
            sql.push_str(order_by);
        }

        if limit > 0 || offset > 0 {
            sql.push_str(" LIMIT ?");
            if offset > 0 {
                sql.push_str(" OFFSET ?");
            }
        }

        sql
    }

    /// Builds a COUNT query string.
    pub fn build_count_string(
        table: &str,
        where_clause: &str,
        distinct: bool,
        column: Option<&str>,
    ) -> String {
        if distinct && column.is_some() {
            format!("SELECT COUNT(DISTINCT {}) FROM {} WHERE {}", column.unwrap(), table, where_clause)
        } else {
            format!("SELECT COUNT(*) FROM {} WHERE {}", table, where_clause)
        }
    }

    /// Builds a DELETE statement.
    pub fn build_delete_string(table: &str, where_clause: &str) -> String {
        if where_clause.is_empty() {
            format!("DELETE FROM {}", table)
        } else {
            format!("DELETE FROM {} WHERE {}", table, where_clause)
        }
    }

    /// Builds an INSERT statement.
    pub fn build_insert_string(
        table: &str,
        columns: &[String],
        conflict_resolution: i32,
    ) -> String {
        let conflict = Self::get_conflict_clause(conflict_resolution);
        let cols = columns.join(", ");
        let placeholders: Vec<&str> = (0..columns.len()).map(|_| "?").collect();
        let vals = placeholders.join(", ");
        format!("INSERT{} INTO {} ({}) VALUES ({})", conflict, table, cols, vals)
    }

    /// Builds an UPDATE statement.
    pub fn build_update_string(
        table: &str,
        set_columns: &[String],
        where_clause: &str,
        conflict_resolution: i32,
    ) -> String {
        let conflict = Self::get_conflict_clause(conflict_resolution);
        let sets: Vec<String> = set_columns.iter().map(|c| format!("{}=?", c)).collect();
        let set_clause = sets.join(", ");

        if where_clause.is_empty() {
            format!("UPDATE{} {} SET {}", conflict, table, set_clause)
        } else {
            format!("UPDATE{} {} SET {} WHERE {}", conflict, table, set_clause, where_clause)
        }
    }

    /// Builds SQL parameter placeholders.
    pub fn get_sql_args(size: usize) -> String {
        if size == 0 {
            return String::new();
        }
        let placeholders: Vec<&str> = (0..size).map(|_| "?").collect();
        placeholders.join(", ")
    }

    /// Appends RETURNING clause to SQL.
    pub fn append_returning(sql: &mut String, fields: &[String]) {
        if !fields.is_empty() {
            sql.push_str(" RETURNING ");
            sql.push_str(&fields.join(", "));
        }
    }

    /// Helper to build a cursor query string.
    pub fn build_cursor_query_string(
        table: &str,
        columns: &[String],
        log_table: &str,
        where_clause: &str,
        order_by: &str,
    ) -> String {
        let cols = if columns.is_empty() {
            "*".to_string()
        } else {
            columns.join(", ")
        };

        let mut sql = format!("SELECT {} FROM {}", cols, table);

        if !where_clause.is_empty() {
            sql.push_str(" WHERE ");
            sql.push_str(where_clause);
        }

        if !order_by.is_empty() {
            sql.push_str(" ORDER BY ");
            sql.push_str(order_by);
        }

        sql
    }

    /// Builds a lock row query string.
    pub fn build_lock_row_query_string(
        table: &str,
        columns: &[String],
        where_clause: &str,
    ) -> String {
        let cols = if columns.is_empty() {
            "ROWID".to_string()
        } else {
            columns.join(", ")
        };

        format!("SELECT {} FROM {} WHERE {}", cols, table, where_clause)
    }

    /// Returns the ON CONFLICT clause for the given resolution.
    pub fn get_conflict_clause(resolution: i32) -> &'static str {
        match resolution {
            0 => "",              // ON_CONFLICT_NONE
            1 => " OR ROLLBACK",  // ON_CONFLICT_ROLLBACK
            2 => " OR ABORT",     // ON_CONFLICT_ABORT
            3 => " OR FAIL",      // ON_CONFLICT_FAIL
            4 => " OR IGNORE",    // ON_CONFLICT_IGNORE
            5 => " OR REPLACE",   // ON_CONFLICT_REPLACE
            _ => "",
        }
    }
}

/// Conflict resolution enum matching OHOS conventions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum ConflictResolution {
    OnConflictNone = 0,
    OnConflictRollback = 1,
    OnConflictAbort = 2,
    OnConflictFail = 3,
    OnConflictIgnore = 4,
    OnConflictReplace = 5,
}

impl Default for ConflictResolution {
    fn default() -> Self {
        ConflictResolution::OnConflictNone
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_build_query() {
        let sql = SqliteSqlBuilder::build_query_string(
            false,
            "users",
            "",
            &["id".into(), "name".into()],
            "age > 18",
            "",
            "",
            "",
            0,
            0,
        );
        assert_eq!(sql, "SELECT id, name FROM users WHERE age > 18");
    }

    #[test]
    fn test_build_insert() {
        let sql = SqliteSqlBuilder::build_insert_string(
            "users",
            &["name".into(), "age".into()],
            0,
        );
        assert_eq!(sql, "INSERT INTO users (name, age) VALUES (?, ?)");
    }

    #[test]
    fn test_conflict_clause() {
        assert_eq!(SqliteSqlBuilder::get_conflict_clause(0), "");
        assert_eq!(SqliteSqlBuilder::get_conflict_clause(5), " OR REPLACE");
    }
}
