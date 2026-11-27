//! RdbStore - Abstract base trait for relational database stores.
//!
//! Equivalent to `OHOS::NativeRdb::RdbStore`.

use crate::types::value_object::ValueObject;
use crate::types::values_bucket::ValuesBucket;
use crate::types::values_buckets::ValuesBuckets;
use crate::types::rdb_types::{
    SyncOption, SubscribeOption, DistributedConfig, Details, Briefs,
    DetailProgressObserver, RdbStoreObserver, PrimaryKey, Date,
    RdbKnowledgeSchema, ClusterAlgoFunc, ClusterAlgoParams,
    RebuiltType,
};
use crate::types::value_object::Results;
use crate::types::rdb_store_config::{RdbStoreConfig, CryptoParam};
use crate::sqlite::sql_builder::ConflictResolution;

/// Modifies time information for tracking data changes.
#[derive(Default)]
pub struct ModifyTime {
    pub result: Option<Box<dyn crate::result_set::ResultSetTrait>>,
    pub hash_keys: std::collections::HashMap<Vec<u8>, PrimaryKey>,
    pub max_origin_key_size: usize,
    pub is_from_row_id: bool,
}

impl ModifyTime {
    pub fn new(
        result: Option<Box<dyn crate::result_set::ResultSetTrait>>,
        hash_keys: std::collections::HashMap<Vec<u8>, PrimaryKey>,
        is_from_row_id: bool,
    ) -> Self {
        ModifyTime {
            result,
            hash_keys,
            max_origin_key_size: std::mem::size_of::<i64>(),
            is_from_row_id,
        }
    }

    pub fn need_convert(&self) -> bool {
        self.is_from_row_id
    }
}

/// Abstract RdbStore trait - defines the complete RDB store interface.
///
/// This is the main public API for interacting with relational databases in the OHOS system.
pub trait RdbStore: Send + Sync {
    // ========================================================================
    // CRUD Operations
    // ========================================================================

    /// Inserts a row of data into the target table.
    fn insert(
        &self,
        table: &str,
        row: &ValuesBucket,
        resolution: ConflictResolution,
    ) -> (i32, i64);

    /// Batch inserts rows into the target table.
    fn batch_insert(&self, table: &str, rows: &ValuesBuckets) -> (i32, i64);

    /// Batch inserts with returning fields.
    fn batch_insert_returning(
        &self,
        table: &str,
        rows: &ValuesBuckets,
        returning_fields: &[String],
        resolution: ConflictResolution,
    ) -> (i32, Results);

    /// Updates data based on a predicate.
    fn update(
        &self,
        row: &ValuesBucket,
        predicates: &dyn AbsRdbPredicates,
        returning_fields: &[String],
        resolution: ConflictResolution,
    ) -> (i32, Results);

    /// Deletes data based on a predicate.
    fn delete(
        &self,
        predicates: &dyn AbsRdbPredicates,
        returning_fields: &[String],
    ) -> (i32, Results);

    // ========================================================================
    // Query Operations
    // ========================================================================

    /// Queries data using SQL.
    fn query_sql(&self, sql: &str, args: &[ValueObject]) -> Box<dyn crate::result_set::ResultSetTrait>;

    /// Queries data by step (cursor-based).
    fn query_by_step(
        &self,
        sql: &str,
        args: &[ValueObject],
        pre_count: bool,
    ) -> Box<dyn crate::result_set::ResultSetTrait>;

    // ========================================================================
    // Execute Operations
    // ========================================================================

    /// Executes an SQL statement.
    fn execute_sql(&self, sql: &str, args: &[ValueObject]) -> i32;

    /// Executes SQL and returns a single value.
    fn execute(&self, sql: &str, args: &[ValueObject], trx_id: i64) -> (i32, ValueObject);

    /// Executes SQL with returning fields.
    fn execute_ext(&self, sql: &str, args: &[ValueObject]) -> (i32, Results);

    /// Executes SQL and retrieves a long value.
    fn execute_and_get_long(&self, sql: &str, args: &[ValueObject]) -> (i32, i64);

    /// Executes SQL and retrieves a string value.
    fn execute_and_get_string(&self, sql: &str, args: &[ValueObject]) -> (i32, String);

    /// Executes SQL for the last inserted row ID.
    fn execute_for_last_inserted_row_id(&self, sql: &str, args: &[ValueObject]) -> (i32, i64);

    /// Executes SQL for the changed row count.
    fn execute_for_changed_row_count(&self, sql: &str, args: &[ValueObject]) -> (i32, i64);

    // ========================================================================
    // Transaction Operations
    // ========================================================================

    /// Gets the database version.
    fn get_version(&self) -> i32;

    /// Sets the database version.
    fn set_version(&self, version: i32) -> i32;

    /// Begins a transaction.
    fn begin_transaction(&self) -> i32;

    /// Begins a transaction and returns the transaction ID.
    fn begin_trans(&self) -> (i32, i64);

    /// Rolls back a transaction.
    fn rollback(&self) -> i32;

    /// Rolls back a transaction by ID.
    fn rollback_by_id(&self, trx_id: i64) -> i32;

    /// Commits a transaction.
    fn commit(&self) -> i32;

    /// Commits a transaction by ID.
    fn commit_by_id(&self, trx_id: i64) -> i32;

    /// Returns true if currently in a transaction.
    fn is_in_transaction(&self) -> bool;

    // ========================================================================
    // Database State
    // ========================================================================

    /// Returns true if the database is open.
    fn is_open(&self) -> bool;

    /// Returns the database path.
    fn get_path(&self) -> String;

    /// Returns true if the database is read-only.
    fn is_read_only(&self) -> bool;

    /// Returns true if this is an in-memory database.
    fn is_memory_rdb(&self) -> bool;

    /// Returns true if holding a connection.
    fn is_holding_connection(&self) -> bool;

    // ========================================================================
    // Backup / Restore
    // ========================================================================

    /// Backs up the database to the specified path.
    fn backup(&self, database_path: &str, encrypt_key: &[u8], verify_db: bool) -> i32;

    /// Restores the database from a backup file.
    fn restore(&self, backup_path: &str, new_key: &[u8]) -> i32;

    /// Interrupts an ongoing backup.
    fn interrupt_backup(&self) -> i32;

    /// Returns the backup status.
    fn get_backup_status(&self) -> i32;

    // ========================================================================
    // Distributed / Sync Operations
    // ========================================================================

    /// Sets distributed tables for synchronization.
    fn set_distributed_tables(
        &self,
        tables: &[String],
        dist_type: i32,
        distributed_config: &DistributedConfig,
    ) -> i32;

    /// Rekeys the database encryption.
    fn rekey(&self, crypto_param: &CryptoParam) -> i32;

    /// Gets the distributed table name for a device.
    fn obtain_distributed_table_name(&self, device: &str, table: &str) -> (String, i32);

    /// Syncs data between devices or cloud.
    fn sync_brief(
        &self,
        option: &SyncOption,
        tables: &[String],
        callback: &dyn Fn(&Briefs),
    ) -> i32;

    /// Syncs data with detailed progress.
    fn sync_detail(
        &self,
        option: &SyncOption,
        tables: &[String],
        callback: &dyn Fn(Details),
    ) -> i32;

    // ========================================================================
    // Observer / Notification
    // ========================================================================

    /// Subscribes to data changes.
    fn subscribe(
        &self,
        option: &SubscribeOption,
        observer: std::sync::Arc<dyn RdbStoreObserver>,
    ) -> i32;

    /// Unsubscribes from data changes.
    fn unsubscribe(
        &self,
        option: &SubscribeOption,
        observer: std::sync::Arc<dyn RdbStoreObserver>,
    ) -> i32;

    /// Registers an auto-sync progress observer.
    fn register_auto_sync_callback(
        &self,
        observer: std::sync::Arc<dyn DetailProgressObserver>,
    ) -> i32;

    /// Unregisters an auto-sync progress observer.
    fn unregister_auto_sync_callback(
        &self,
        observer: std::sync::Arc<dyn DetailProgressObserver>,
    ) -> i32;

    /// Triggers a local notification.
    fn notify(&self, event: &str) -> i32;

    // ========================================================================
    // Misc Operations
    // ========================================================================

    /// Counts records matching a predicate.
    fn count(&self, predicates: &dyn AbsRdbPredicates) -> (i32, i64);

    /// Gets the modify time for specified keys.
    fn get_modify_time(
        &self,
        table: &str,
        column_name: &str,
        keys: &[PrimaryKey],
    ) -> ModifyTime;

    /// Gets the rebuilt status.
    fn get_rebuilt(&self) -> RebuiltType;

    /// Cleans dirty data from the cloud.
    fn clean_dirty_data(&self, table: &str, cursor: u64) -> i32;

    /// Attaches another database.
    fn attach(
        &self,
        config: &RdbStoreConfig,
        attach_name: &str,
        wait_time: i32,
    ) -> (i32, i32);

    /// Detaches a database.
    fn detach(&self, attach_name: &str, wait_time: i32) -> (i32, i32);

    /// Modifies lock status on rows.
    fn modify_lock_status(&self, predicates: &dyn AbsRdbPredicates, is_lock: bool) -> i32;

    /// Returns the database type.
    fn get_db_type(&self) -> i32;

    /// Locks the cloud container.
    fn lock_cloud_container(&self) -> (i32, u32);

    /// Unlocks the cloud container.
    fn unlock_cloud_container(&self) -> i32;

    /// Checks if the slave DB differs from the master.
    fn is_slave_diff_from_master(&self) -> bool;

    /// Cleans dirty log entries.
    fn clean_dirty_log(&self, table: &str, cursor: u64) -> i32;

    /// Initializes the knowledge schema.
    fn init_knowledge_schema(&self, schema: &RdbKnowledgeSchema) -> i32;

    /// Registers a cluster algorithm.
    fn register_algo(&self, name: &str, func: ClusterAlgoFunc) -> i32;

    /// Configures locale for collation.
    fn config_locale(&self, locale: &str) -> i32;

    /// Sets searchable flag.
    fn set_searchable(&self, is_searchable: bool) -> i32;
}

/// Abstract predicate interface for building query conditions.
pub trait AbsRdbPredicates: Send + Sync {
    /// Returns the table name.
    fn get_table_name(&self) -> &str;
    /// Returns the WHERE clause.
    fn get_where_clause(&self) -> String;
    /// Returns the bind arguments for the WHERE clause.
    fn get_where_args(&self) -> Vec<ValueObject>;
    /// Returns the ORDER BY clause.
    fn get_order(&self) -> String;
    /// Returns the GROUP BY clause.
    fn get_group(&self) -> String;
    /// Returns the LIMIT value.
    fn get_limit(&self) -> i32;
    /// Returns the OFFSET value.
    fn get_offset(&self) -> i32;
    /// Returns whether DISTINCT is set.
    fn is_distinct(&self) -> bool;
    /// Returns the index name.
    fn get_index(&self) -> String;
    /// Returns the join clause.
    fn get_join_clause(&self) -> String;
}

/// A simple predicate implementation.
#[derive(Debug, Clone, Default)]
pub struct RdbPredicates {
    table_name: String,
    where_clauses: Vec<String>,
    where_args: Vec<ValueObject>,
    order_by: String,
    group_by: String,
    limit: i32,
    offset: i32,
    distinct: bool,
    index_name: String,
    join_clause: String,
}

impl RdbPredicates {
    pub fn new(table: impl Into<String>) -> Self {
        RdbPredicates {
            table_name: table.into(),
            ..Default::default()
        }
    }

    pub fn equal_to(mut self, field: &str, value: impl Into<ValueObject>) -> Self {
        self.where_clauses.push(format!("{} = ?", field));
        self.where_args.push(value.into());
        self
    }

    pub fn not_equal_to(mut self, field: &str, value: impl Into<ValueObject>) -> Self {
        self.where_clauses.push(format!("{} != ?", field));
        self.where_args.push(value.into());
        self
    }

    pub fn greater_than(mut self, field: &str, value: impl Into<ValueObject>) -> Self {
        self.where_clauses.push(format!("{} > ?", field));
        self.where_args.push(value.into());
        self
    }

    pub fn less_than(mut self, field: &str, value: impl Into<ValueObject>) -> Self {
        self.where_clauses.push(format!("{} < ?", field));
        self.where_args.push(value.into());
        self
    }

    pub fn like(mut self, field: &str, pattern: &str) -> Self {
        self.where_clauses.push(format!("{} LIKE ?", field));
        self.where_args.push(ValueObject::String(pattern.to_string()));
        self
    }

    pub fn is_null(mut self, field: &str) -> Self {
        self.where_clauses.push(format!("{} IS NULL", field));
        self
    }

    pub fn is_not_null(mut self, field: &str) -> Self {
        self.where_clauses.push(format!("{} IS NOT NULL", field));
        self
    }

    pub fn in_values(mut self, field: &str, values: Vec<ValueObject>) -> Self {
        let placeholders: Vec<&str> = values.iter().map(|_| "?").collect();
        self.where_clauses.push(format!("{} IN ({})", field, placeholders.join(", ")));
        self.where_args.extend(values);
        self
    }

    pub fn between(mut self, field: &str, low: impl Into<ValueObject>, high: impl Into<ValueObject>) -> Self {
        self.where_clauses.push(format!("{} BETWEEN ? AND ?", field));
        self.where_args.push(low.into());
        self.where_args.push(high.into());
        self
    }

    pub fn and(mut self) -> Self {
        if let Some(last) = self.where_clauses.last_mut() {
            *last = format!("({}) AND", last);
        }
        self
    }

    pub fn or(mut self) -> Self {
        if let Some(last) = self.where_clauses.last_mut() {
            *last = format!("({}) OR", last);
        }
        self
    }

    pub fn order_by_asc(mut self, field: &str) -> Self {
        if !self.order_by.is_empty() {
            self.order_by.push_str(", ");
        }
        self.order_by.push_str(&format!("{} ASC", field));
        self
    }

    pub fn order_by_desc(mut self, field: &str) -> Self {
        if !self.order_by.is_empty() {
            self.order_by.push_str(", ");
        }
        self.order_by.push_str(&format!("{} DESC", field));
        self
    }

    pub fn limit(mut self, limit: i32) -> Self {
        self.limit = limit;
        self
    }

    pub fn offset(mut self, offset: i32) -> Self {
        self.offset = offset;
        self
    }

    pub fn distinct(mut self) -> Self {
        self.distinct = true;
        self
    }

    pub fn group_by(mut self, field: &str) -> Self {
        self.group_by = field.to_string();
        self
    }

    pub fn indexed_by(mut self, index: &str) -> Self {
        self.index_name = index.to_string();
        self
    }

    pub fn begin_group(mut self) -> Self {
        self.where_clauses.push("(".to_string());
        self
    }

    pub fn end_group(mut self) -> Self {
        self.where_clauses.push(")".to_string());
        self
    }
}

impl AbsRdbPredicates for RdbPredicates {
    fn get_table_name(&self) -> &str {
        &self.table_name
    }

    fn get_where_clause(&self) -> String {
        if self.where_clauses.is_empty() {
            String::new()
        } else {
            self.where_clauses.join(" ")
        }
    }

    fn get_where_args(&self) -> Vec<ValueObject> {
        self.where_args.clone()
    }

    fn get_order(&self) -> String {
        self.order_by.clone()
    }

    fn get_group(&self) -> String {
        self.group_by.clone()
    }

    fn get_limit(&self) -> i32 {
        self.limit
    }

    fn get_offset(&self) -> i32 {
        self.offset
    }

    fn is_distinct(&self) -> bool {
        self.distinct
    }

    fn get_index(&self) -> String {
        self.index_name.clone()
    }

    fn get_join_clause(&self) -> String {
        self.join_clause.clone()
    }
}

// Default RdbStore implementation returning E_NOT_SUPPORT for optional methods.
// This allows implementors to only override the methods they need.
pub struct DefaultRdbStore;

impl RdbStore for DefaultRdbStore {
    fn insert(&self, _table: &str, _row: &ValuesBucket, _resolution: ConflictResolution) -> (i32, i64) {
        (-801, 0)
    }
    fn batch_insert(&self, _table: &str, _rows: &ValuesBuckets) -> (i32, i64) {
        (-801, 0)
    }
    fn batch_insert_returning(&self, _table: &str, _rows: &ValuesBuckets, _fields: &[String], _r: ConflictResolution) -> (i32, Results) {
        (-801, Results::default())
    }
    fn update(&self, _row: &ValuesBucket, _predicates: &dyn AbsRdbPredicates, _fields: &[String], _r: ConflictResolution) -> (i32, Results) {
        (-801, Results::default())
    }
    fn delete(&self, _predicates: &dyn AbsRdbPredicates, _fields: &[String]) -> (i32, Results) {
        (-801, Results::default())
    }
    fn query_sql(&self, _sql: &str, _args: &[ValueObject]) -> Box<dyn crate::result_set::ResultSetTrait> {
        Box::new(crate::result_set::EmptyResultSet)
    }
    fn query_by_step(&self, _sql: &str, _args: &[ValueObject], _pre_count: bool) -> Box<dyn crate::result_set::ResultSetTrait> {
        Box::new(crate::result_set::EmptyResultSet)
    }
    fn execute_sql(&self, _sql: &str, _args: &[ValueObject]) -> i32 { -801 }
    fn execute(&self, _sql: &str, _args: &[ValueObject], _trx_id: i64) -> (i32, ValueObject) { (-801, ValueObject::Nil) }
    fn execute_ext(&self, _sql: &str, _args: &[ValueObject]) -> (i32, Results) { (-801, Results::default()) }
    fn execute_and_get_long(&self, _sql: &str, _args: &[ValueObject]) -> (i32, i64) { (-801, 0) }
    fn execute_and_get_string(&self, _sql: &str, _args: &[ValueObject]) -> (i32, String) { (-801, String::new()) }
    fn execute_for_last_inserted_row_id(&self, _sql: &str, _args: &[ValueObject]) -> (i32, i64) { (-801, 0) }
    fn execute_for_changed_row_count(&self, _sql: &str, _args: &[ValueObject]) -> (i32, i64) { (-801, 0) }
    fn get_version(&self) -> i32 { 0 }
    fn set_version(&self, _version: i32) -> i32 { -801 }
    fn begin_transaction(&self) -> i32 { -801 }
    fn begin_trans(&self) -> (i32, i64) { (-801, 0) }
    fn rollback(&self) -> i32 { -801 }
    fn rollback_by_id(&self, _trx_id: i64) -> i32 { -801 }
    fn commit(&self) -> i32 { -801 }
    fn commit_by_id(&self, _trx_id: i64) -> i32 { -801 }
    fn is_in_transaction(&self) -> bool { false }
    fn is_open(&self) -> bool { false }
    fn get_path(&self) -> String { String::new() }
    fn is_read_only(&self) -> bool { false }
    fn is_memory_rdb(&self) -> bool { false }
    fn is_holding_connection(&self) -> bool { false }
    fn backup(&self, _path: &str, _key: &[u8], _verify: bool) -> i32 { -801 }
    fn restore(&self, _path: &str, _key: &[u8]) -> i32 { -801 }
    fn interrupt_backup(&self) -> i32 { -801 }
    fn get_backup_status(&self) -> i32 { -801 }
    fn set_distributed_tables(&self, _tables: &[String], _type: i32, _cfg: &DistributedConfig) -> i32 { -801 }
    fn rekey(&self, _param: &CryptoParam) -> i32 { -801 }
    fn obtain_distributed_table_name(&self, _device: &str, _table: &str) -> (String, i32) { (String::new(), -801) }
    fn sync_brief(&self, _opt: &SyncOption, _tables: &[String], _cb: &dyn Fn(&Briefs)) -> i32 { -801 }
    fn sync_detail(&self, _opt: &SyncOption, _tables: &[String], _cb: &dyn Fn(Details)) -> i32 { -801 }
    fn subscribe(&self, _opt: &SubscribeOption, _obs: std::sync::Arc<dyn RdbStoreObserver>) -> i32 { -801 }
    fn unsubscribe(&self, _opt: &SubscribeOption, _obs: std::sync::Arc<dyn RdbStoreObserver>) -> i32 { -801 }
    fn register_auto_sync_callback(&self, _obs: std::sync::Arc<dyn DetailProgressObserver>) -> i32 { -801 }
    fn unregister_auto_sync_callback(&self, _obs: std::sync::Arc<dyn DetailProgressObserver>) -> i32 { -801 }
    fn notify(&self, _event: &str) -> i32 { -801 }
    fn count(&self, _predicates: &dyn AbsRdbPredicates) -> (i32, i64) { (-801, 0) }
    fn get_modify_time(&self, _table: &str, _col: &str, _keys: &[PrimaryKey]) -> ModifyTime { ModifyTime::default() }
    fn get_rebuilt(&self) -> RebuiltType { RebuiltType::None }
    fn clean_dirty_data(&self, _table: &str, _cursor: u64) -> i32 { -801 }
    fn attach(&self, _cfg: &RdbStoreConfig, _name: &str, _wait: i32) -> (i32, i32) { (-801, -1) }
    fn detach(&self, _name: &str, _wait: i32) -> (i32, i32) { (-801, -1) }
    fn modify_lock_status(&self, _predicates: &dyn AbsRdbPredicates, _lock: bool) -> i32 { -801 }
    fn get_db_type(&self) -> i32 { 0 }
    fn lock_cloud_container(&self) -> (i32, u32) { (-801, 0) }
    fn unlock_cloud_container(&self) -> i32 { -801 }
    fn is_slave_diff_from_master(&self) -> bool { false }
    fn clean_dirty_log(&self, _table: &str, _cursor: u64) -> i32 { -801 }
    fn init_knowledge_schema(&self, _schema: &RdbKnowledgeSchema) -> i32 { -801 }
    fn register_algo(&self, _name: &str, _func: ClusterAlgoFunc) -> i32 { -801 }
    fn config_locale(&self, _locale: &str) -> i32 { -801 }
    fn set_searchable(&self, _searchable: bool) -> i32 { -801 }
}
