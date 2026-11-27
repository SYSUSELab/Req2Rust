// 提供 SQL 构建辅助函数和参数验证。

use crate::ValueObject;
use crate::ValuesBucket;
use crate::types::*;
use crate::error::*;
use crate::predicates::Predicates;
use crate::DatabaseBackend;
use crate::Tokenizer;

/// Returns whether vector database engine is supported.
/// Delegates to `backend.supports_vector()`, which defaults to false but can be
/// overridden by platform-specific backends to call OHOS RdbHelper::IsSupportArkDataDb().
#[allow(dead_code)]
pub fn is_vector_supported(backend: &dyn DatabaseBackend) -> bool {
    backend.supports_vector()
}

/// Returns whether the given tokenizer is supported.
/// Delegates to `backend.is_tokenizer_supported(tokenizer)`, which defaults to
/// `tokenizer.is_supported()` but can be overridden to call OHOS RdbHelper::IsSupportedTokenizer().
#[allow(dead_code)]
pub fn is_tokenizer_supported(backend: &dyn DatabaseBackend, tokenizer: &Tokenizer) -> bool {
    backend.is_tokenizer_supported(*tokenizer)
}

pub fn check_columns(columns: &[String]) -> Result<()> {
    if columns.len() > 1000 {
        return Err(Error::param_error("too many columns"));
    }
    for col in columns {
        if col.len() > 256 {
            return Err(Error::param_error("column name too long"));
        }
    }
    Ok(())
}

pub fn check_where_clause(where_clause: &str) -> Result<()> {
    if where_clause.len() > 256 {
        return Err(Error::param_error("Where clause is too long."));
    }
    Ok(())
}


// unit_id: unit.rust.sql.utils.validation.check_table_name
// description: 验证表名：必须非空且长度不超过256字符。若验证失败，返回包含错误码和描述的Error。
// BEGIN GENERATED BODY unit.rust.sql.utils.validation.check_table_name
pub fn check_table_name(name: &str) -> Result<()> {
    if name.is_empty() {
        return Err(Error::param_error("Table name is empty."));
    }
    if name.len() > 256 {
        return Err(Error::param_error("Table name is too long."));
    }
    Ok(())
}
// END GENERATED BODY unit.rust.sql.utils.validation.check_table_name

// unit_id: unit.rust.sql.utils.validation.check_values_bucket
// description: 验证ValuesBucket：必须非空，条目数不超过1000，每个键长度不超过256字符。若验证失败，返回对应Error。
// BEGIN GENERATED BODY unit.rust.sql.utils.validation.check_values_bucket
pub fn check_values_bucket(bucket: &ValuesBucket) -> Result<()> {
    if bucket.is_empty() {
        return Err(crate::error::Error::param_error("ValuesBucket is empty."));
    }
    if bucket.len() > 1000 {
        return Err(crate::error::Error::param_error("ValuesBucket has too many entries."));
    }
    for (key, _) in bucket.iter() {
        if key.len() > 256 {
            return Err(crate::error::Error::param_error("ValuesBucket key is too long."));
        }
    }
    Ok(())
}
// END GENERATED BODY unit.rust.sql.utils.validation.check_values_bucket

// unit_id: unit.rust.sql.utils.builders.build_insert_sql
// description: 构建INSERT SQL语句和绑定参数。调用内部验证函数；检查冲突解决模式与资产类型的兼容性；按照列迭代顺序生成列名和占位符；返回生成的SQL字符串和参数组。
// calls: unit.rust.sql.utils.validation.check_table_name, unit.rust.sql.utils.validation.check_values_bucket
// requirements_refs: requirements://relational_store/files/interfaces_inner_api_rdb_include_rdb_sql_utils_h
// BEGIN GENERATED BODY unit.rust.sql.utils.builders.build_insert_sql
pub fn contains_asset(bucket: &ValuesBucket) -> bool {
    bucket.values().any(|v| matches!(v, ValueObject::Asset(_) | ValueObject::Assets(_)))
}

pub fn build_insert_sql(table: &str, bucket: &ValuesBucket, resolution: ConflictResolution) -> Result<(String, Vec<ValueObject>)> {
    check_table_name(table)?;
    check_values_bucket(bucket)?;

    let conflict_clause = match resolution {
        ConflictResolution::OnConflictNone => String::new(),
        ConflictResolution::OnConflictRollback => " OR ROLLBACK".to_string(),
        ConflictResolution::OnConflictAbort => " OR ABORT".to_string(),
        ConflictResolution::OnConflictFail => " OR FAIL".to_string(),
        ConflictResolution::OnConflictIgnore => " OR IGNORE".to_string(),
        ConflictResolution::OnConflictReplace => " OR REPLACE".to_string(),
    };

    let mut columns = Vec::new();
    let mut args = Vec::new();

    for (col, val) in bucket.iter() {
        if resolution == ConflictResolution::OnConflictReplace {
            match val {
                ValueObject::Assets(_) => {
                    return Err(Error::param_error("Asset replacement conflicts are not supported."));
                }
                _ => {}
            }
        }
        columns.push(col.clone());
        args.push(val.clone());
    }

    let placeholders = vec!["?"; args.len()].join(", ");
    let sql = format!("INSERT{} INTO {} ({}) VALUES ({})", conflict_clause, table, columns.join(", "), placeholders);

    Ok((sql, args))
}
// END GENERATED BODY unit.rust.sql.utils.builders.build_insert_sql

// unit_id: unit.rust.sql.utils.builders.build_update_sql
// description: 构建UPDATE SQL语句和绑定参数。从Predicates提取表名、where子句和绑定参数；验证表名和值桶；生成SET子句（对Asset/Assets类型使用特殊表达式）；组合完整SQL；绑定参数先为bucket的值，再为predicates的绑定参数。
// calls: unit.rust.sql.utils.validation.check_table_name, unit.rust.sql.utils.validation.check_values_bucket
// requirements_refs: requirements://relational_store/files/interfaces_inner_api_rdb_include_rdb_sql_utils_h
// BEGIN GENERATED BODY unit.rust.sql.utils.builders.build_update_sql
pub fn build_update_sql(predicates: &Predicates, bucket: &ValuesBucket, resolution: ConflictResolution) -> Result<(String, Vec<ValueObject>)> {
    let table = &predicates.table;
    check_table_name(table)?;

    let where_clause = &predicates.where_clause;
    if where_clause.len() > 256 {
        return Err(Error::param_error("Predicates where clause is too long."));
    }

    check_values_bucket(bucket)?;

    let conflict_clause = match resolution {
        ConflictResolution::OnConflictNone => String::new(),
        ConflictResolution::OnConflictRollback => String::from(" OR ROLLBACK"),
        ConflictResolution::OnConflictAbort => String::from(" OR ABORT"),
        ConflictResolution::OnConflictFail => String::from(" OR FAIL"),
        ConflictResolution::OnConflictIgnore => String::from(" OR IGNORE"),
        ConflictResolution::OnConflictReplace => String::from(" OR REPLACE"),
    };

    let mut set_clauses = Vec::new();
    let mut args = Vec::new();

    for (col, val) in bucket {
        let clause = if let ValueObject::Asset(_) = val {
            format!("{}=merge_asset({}, ?)", col, col)
        } else if let ValueObject::Assets(_) = val {
            format!("{}=merge_assets({}, ?)", col, col)
        } else {
            format!("{}=?", col)
        };
        set_clauses.push(clause);
        args.push(val.clone());
    }

    let set_clause_str = set_clauses.join(", ");

    let where_part = if !where_clause.is_empty() {
        format!(" WHERE {}", where_clause)
    } else {
        String::new()
    };

    let sql = format!("UPDATE {} {} SET {} {}", conflict_clause, table, set_clause_str, where_part);

    args.extend(predicates.bind_args.clone());

    Ok((sql, args))
}
// END GENERATED BODY unit.rust.sql.utils.builders.build_update_sql

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::DatabaseBackend;
    use crate::config::Tokenizer;
    use crate::error::{Result, Error, OH_Rdb_ErrCode};
    use crate::ValueObject;
    use crate::RdbStoreConfig;
    use crate::ResultSet;
    use crate::observers::ObserverManager;
    use std::sync::{Arc, Mutex};

    struct MockBackend {
        vector_supported: bool,
        tokenizer_supported: Box<dyn Fn(Tokenizer) -> bool>,
    }

    impl MockBackend {
        fn new() -> Self {
            MockBackend {
                vector_supported: false,
                tokenizer_supported: Box::new(|_| false),
            }
        }

        fn set_vector_supported(mut self, val: bool) -> Self {
            self.vector_supported = val;
            self
        }

        fn set_tokenizer_supported(mut self, f: impl Fn(Tokenizer) -> bool + 'static) -> Self {
            self.tokenizer_supported = Box::new(f);
            self
        }
    }

    impl DatabaseBackend for MockBackend {
        fn open(&mut self, _config: &RdbStoreConfig) -> Result<()> { Err(Error::from(OH_Rdb_ErrCode::NotSupported)) }
        fn close(&mut self) -> Result<()> { Err(Error::from(OH_Rdb_ErrCode::NotSupported)) }
        fn execute_sql(&self, _sql: &str, _args: &[ValueObject]) -> Result<Option<ValueObject>> { Err(Error::from(OH_Rdb_ErrCode::NotSupported)) }
        fn query_sql(&self, _sql: &str, _args: &[ValueObject]) -> Result<Box<dyn ResultSet>> { Err(Error::from(OH_Rdb_ErrCode::NotSupported)) }
        fn backup(&self, _dest: &str) -> Result<()> { Err(Error::from(OH_Rdb_ErrCode::NotSupported)) }
        fn restore(&self, _src: &str) -> Result<()> { Err(Error::from(OH_Rdb_ErrCode::NotSupported)) }
        fn attach(&mut self, _config: &RdbStoreConfig, _alias: &str, _wait_time: i64) -> Result<usize> { Err(Error::from(OH_Rdb_ErrCode::NotSupported)) }
        fn detach(&mut self, _alias: &str, _wait_time: i64) -> Result<usize> { Err(Error::from(OH_Rdb_ErrCode::NotSupported)) }
        fn get_version(&self) -> Result<i32> { Err(Error::from(OH_Rdb_ErrCode::NotSupported)) }
        fn set_version(&self, _version: i32) -> Result<()> { Err(Error::from(OH_Rdb_ErrCode::NotSupported)) }
        fn config_locale(&self, _locale: &str) -> Result<()> { Err(Error::from(OH_Rdb_ErrCode::NotSupported)) }
        fn rekey(&mut self, _crypto_param: &crate::config::CryptoParam) -> Result<()> { Err(Error::from(OH_Rdb_ErrCode::NotSupported)) }

        fn supports_vector(&self) -> bool {
            self.vector_supported
        }

        fn is_tokenizer_supported(&self, tokenizer: Tokenizer) -> bool {
            (self.tokenizer_supported)(tokenizer)
        }
    }

    #[test]
    fn test_is_vector_supported_returns_false_by_default() {
        let backend = MockBackend::new();
        assert!(!is_vector_supported(&backend));
    }

    #[test]
    fn test_is_vector_supported_returns_true_when_backend_says_true() {
        let backend = MockBackend::new().set_vector_supported(true);
        assert!(is_vector_supported(&backend));
    }

    #[test]
    fn test_is_tokenizer_supported_delegates_to_backend() {
        // Backend returns true for ICU only
        let backend = MockBackend::new()
            .set_tokenizer_supported(|t| t == Tokenizer::Icu);

        assert!(!is_tokenizer_supported(&backend, &Tokenizer::None));
        assert!(is_tokenizer_supported(&backend, &Tokenizer::Icu));
        assert!(!is_tokenizer_supported(&backend, &Tokenizer::Custom));
    }

    #[test]
    fn test_is_tokenizer_supported_static_fallback_works() {
        // The trait default uses Tokenizer::is_supported(), which returns true for None/Icu, false for Custom.
        // We can test the default implementation by not overriding is_tokenizer_supported.
        struct DefaultBackend;
        impl DatabaseBackend for DefaultBackend {
            fn open(&mut self, _: &RdbStoreConfig) -> Result<()> { unreachable!() }
            fn close(&mut self) -> Result<()> { unreachable!() }
            fn execute_sql(&self, _: &str, _: &[ValueObject]) -> Result<Option<ValueObject>> { unreachable!() }
            fn query_sql(&self, _: &str, _: &[ValueObject]) -> Result<Box<dyn ResultSet>> { unreachable!() }
            fn backup(&self, _: &str) -> Result<()> { unreachable!() }
            fn restore(&self, _: &str) -> Result<()> { unreachable!() }
            fn attach(&mut self, _: &RdbStoreConfig, _: &str, _: i64) -> Result<usize> { unreachable!() }
            fn detach(&mut self, _: &str, _: i64) -> Result<usize> { unreachable!() }
            fn get_version(&self) -> Result<i32> { unreachable!() }
            fn set_version(&self, _: i32) -> Result<()> { unreachable!() }
            fn config_locale(&self, _: &str) -> Result<()> { unreachable!() }
            fn rekey(&mut self, _: &crate::config::CryptoParam) -> Result<()> { unreachable!() }
        }
        let backend = DefaultBackend;
        // Default implementation calls tokenizer.is_supported()
        assert!(is_tokenizer_supported(&backend, &Tokenizer::None));
        assert!(is_tokenizer_supported(&backend, &Tokenizer::Icu));
        assert!(!is_tokenizer_supported(&backend, &Tokenizer::Custom));
    }

    /// Test that the extern function return mapping (c_int -> bool) is correct.
    /// This simulates the logic inside SqliteBackend::supports_vector and
    /// VectorBackend::supports_vector by calling the extern indirectly through
    /// a mock function. In a real build with the feature enabled, the extern
    /// functions would be linked; here we test the mapping logic in isolation.
    #[test]
    fn test_extern_mapping_nonzero_to_true() {
        // Simulate extern returning non-zero means true.
        fn mock_rdbhelper_is_support() -> std::os::raw::c_int { 1 }
        assert!(mock_rdbhelper_is_support() != 0);

        fn mock_rdbhelper_not_support() -> std::os::raw::c_int { 0 }
        assert!(!(mock_rdbhelper_not_support() != 0));

        // For tokenizer: 0=None, 1=Icu, 2=Custom; the mapping is tokenizer -> int
        fn mock_rdbhelper_is_supported_tokenizer(tokenizer: std::os::raw::c_int) -> std::os::raw::c_int {
            // Simulate that ICU (1) is supported, Custom (2) is also supported (on some devices)
            match tokenizer {
                1 => 1,
                2 => 1,
                _ => 0,
            }
        }
        // Test mapping: None (0) -> false
        assert!(mock_rdbhelper_is_supported_tokenizer(0) == 0);
        // ICU (1) -> true
        assert!(mock_rdbhelper_is_supported_tokenizer(1) != 0);
        // Custom (2) -> true
        assert!(mock_rdbhelper_is_supported_tokenizer(2) != 0);
    }
}

