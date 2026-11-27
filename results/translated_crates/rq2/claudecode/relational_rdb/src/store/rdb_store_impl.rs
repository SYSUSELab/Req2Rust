//! RdbStoreImpl - Main RDB store implementation.
//!
//! Equivalent to `OHOS::NativeRdb::RdbStoreImpl`.

use std::sync::{Arc, Mutex, RwLock};

use crate::types::value_object::{ValueObject, Results};
use crate::types::values_bucket::ValuesBucket;
use crate::types::values_buckets::ValuesBuckets;
use crate::types::rdb_types::{
    SyncOption, SubscribeOption, DistributedConfig, Details, Briefs,
    DetailProgressObserver, RdbStoreObserver, PrimaryKey,
    RdbKnowledgeSchema, ClusterAlgoFunc,
    RebuiltType, RdbSyncerParam, RdbStatEvent, SlaveStatus,
};
use crate::types::rdb_store_config::{RdbStoreConfig, CryptoParam};
use crate::sqlite::connection_pool::ConnectionPool;
use crate::sqlite::connection::{
    SharedConn, ConnError, exec_sql, exec_for_value, rekey_db, try_checkpoint,
    config_locale_db, backup_db,
};
use crate::sqlite::statement::CachedStatement;
use crate::sqlite::sql_builder::{SqliteSqlBuilder, ConflictResolution};
use crate::store::rdb_store::{RdbStore, ModifyTime, AbsRdbPredicates};

/// Internal state for the RDB store.
struct StoreState {
    is_open: bool,
    is_read_only: bool,
    is_memory_rdb: bool,
    rebuild: RebuiltType,
    path: String,
    name: String,
    syncer_param: RdbSyncerParam,
    connection_pool: Option<Arc<ConnectionPool>>,
    version: i32,
}

/// Main RDB store implementation.
pub struct RdbStoreImpl {
    config: RdbStoreConfig,
    state: RwLock<StoreState>,
}

impl RdbStoreImpl {
    pub fn new(config: &RdbStoreConfig) -> Self {
        let name = config.get_name().to_string();
        let path = config.get_path().to_string();

        let mut syncer_param = RdbSyncerParam::default();
        syncer_param.bundle_name = config.get_bundle_name().to_string();
        syncer_param.store_name = name.clone();
        syncer_param.area = config.get_area();
        syncer_param.is_encrypt = config.is_encrypt();
        syncer_param.is_auto_clean = config.get_auto_clean();
        syncer_param.is_searchable = config.is_searchable();

        RdbStoreImpl {
            config: config.clone(),
            state: RwLock::new(StoreState {
                is_open: false,
                is_read_only: config.is_read_only(),
                is_memory_rdb: config.is_memory_rdb(),
                rebuild: RebuiltType::None,
                path,
                name,
                syncer_param,
                connection_pool: None,
                version: 0,
            }),
        }
    }

    pub fn init(&self, version: i32) -> i32 {
        let pool = match ConnectionPool::create(&self.config) {
            Ok(p) => p,
            Err(_) => return -1,
        };

        {
            let mut state = self.state.write().unwrap();
            state.connection_pool = Some(pool.clone());
        }

        // Verify DB is accessible
        let conn = pool.acquire_connection(false);
        if conn.is_err() {
            return -1;
        }
        pool.release_connection(&conn.unwrap());

        // Set version
        let conn = pool.acquire_connection(false).ok();
        if let Some(ref c) = conn {
            let sql = format!("PRAGMA user_version = {}", version);
            let _ = exec_sql(c, &sql, &[]);
            pool.release_connection(c);
        }

        {
            let mut state = self.state.write().unwrap();
            state.is_open = true;
            state.version = version;
        }
        0
    }

    pub fn get_config(&self) -> RdbStoreConfig {
        self.config.clone()
    }

    pub fn get_name(&self) -> String {
        self.state.read().unwrap().name.clone()
    }

    pub fn close(&self) {
        let mut state = self.state.write().unwrap();
        if let Some(ref pool) = state.connection_pool {
            pool.close_all_connections();
        }
        state.connection_pool = None;
        state.is_open = false;
    }

    fn get_conn(&self, is_read: bool) -> Result<SharedConn, String> {
        let state = self.state.read().unwrap();
        state.connection_pool.as_ref()
            .ok_or_else(|| String::from("Pool not initialized"))?
            .acquire_connection(is_read)
            .map_err(|e| format!("{}", e))
    }

    /// Executes a query and returns a CachedStatement.
    fn do_query(&self, sql: &str, args: &[ValueObject]) -> Result<CachedStatement, String> {
        let conn = self.get_conn(true)?;
        let db = conn.lock().unwrap();

        let mut stmt = db.prepare(sql).map_err(|e| format!("Prepare: {}", e))?;

        for (i, arg) in args.iter().enumerate() {
            Self::bind_rusqlite(&mut stmt, i + 1, arg)?;
        }

        let cols = stmt.column_count();
        let col_names: Vec<String> = (0..cols)
            .map(|i| stmt.column_name(i).unwrap_or("?").to_string())
            .collect();

        let mut rows: Vec<Vec<ValueObject>> = Vec::new();
        let mut query = stmt.query([]).map_err(|e| format!("Query: {}", e))?;

        loop {
            match query.next() {
                Ok(Some(row)) => {
                    let mut row_vals = Vec::with_capacity(cols);
                    for i in 0..cols {
                        let v = row.get::<_, rusqlite::types::Value>(i)
                            .map(|v| Self::map_value(&v))
                            .unwrap_or(ValueObject::Nil);
                        row_vals.push(v);
                    }
                    rows.push(row_vals);
                }
                Ok(None) => break,
                Err(e) => return Err(format!("Row error: {}", e)),
            }
        }

        Ok(CachedStatement::from_query(
            sql.to_string(),
            args.to_vec(),
            rows,
            col_names,
            true,
            Some(self.config.clone()),
        ))
    }

    fn bind_rusqlite(
        stmt: &mut rusqlite::Statement,
        idx: usize,
        val: &ValueObject,
    ) -> Result<(), String> {
        let result = match val {
            ValueObject::Nil => stmt.raw_bind_parameter(idx, rusqlite::types::Value::Null),
            ValueObject::Int(v) => stmt.raw_bind_parameter(idx, rusqlite::types::Value::Integer(*v)),
            ValueObject::Double(v) => stmt.raw_bind_parameter(idx, rusqlite::types::Value::Real(*v)),
            ValueObject::String(v) => stmt.raw_bind_parameter(idx, rusqlite::types::Value::Text(v.clone())),
            ValueObject::Bool(v) => stmt.raw_bind_parameter(idx, rusqlite::types::Value::Integer(if *v { 1 } else { 0 })),
            ValueObject::Blob(v) => stmt.raw_bind_parameter(idx, rusqlite::types::Value::Blob(v.clone())),
            _ => stmt.raw_bind_parameter(idx, rusqlite::types::Value::Blob(serde_json::to_vec(val).unwrap_or_default())),
        };
        result.map_err(|e| format!("Bind: {}", e))
    }

    fn map_value(v: &rusqlite::types::Value) -> ValueObject {
        use rusqlite::types::Value as Rv;
        match v {
            Rv::Null => ValueObject::Nil,
            Rv::Integer(i) => ValueObject::Int(*i),
            Rv::Real(f) => ValueObject::Double(*f),
            Rv::Text(s) => ValueObject::String(s.clone()),
            Rv::Blob(b) => ValueObject::Blob(b.clone()),
        }
    }
}

impl RdbStore for RdbStoreImpl {
    fn insert(&self, table: &str, row: &ValuesBucket, resolution: ConflictResolution) -> (i32, i64) {
        if row.is_empty() {
            return (-804, -1);
        }
        let columns: Vec<String> = row.columns().cloned().collect();
        let sql = SqliteSqlBuilder::build_insert_string(table, &columns, resolution as i32);
        let args: Vec<ValueObject> = columns.iter().filter_map(|c| row.get(c).cloned()).collect();

        let conn = match self.get_conn(false) { Ok(c) => c, Err(_) => return (-1, -1) };
        match exec_sql(&conn, &sql, &args) {
            Ok(changes) => {
                let id = exec_for_value(&conn, "SELECT last_insert_rowid()", &[])
                    .and_then(|v| match v { ValueObject::Int(id) => Ok(id), _ => Ok(0) })
                    .unwrap_or(0);
                (0, id)
            }
            Err(_) => (-1, -1),
        }
    }

    fn batch_insert(&self, table: &str, rows: &ValuesBuckets) -> (i32, i64) {
        if rows.is_empty() { return (0, 0); }
        let conn = match self.get_conn(false) { Ok(c) => c, Err(_) => return (-1, 0) };
        let row_list = rows.to_rows();
        let mut inserted = 0i64;

        for row in &row_list {
            let columns: Vec<String> = row.columns().cloned().collect();
            let sql = SqliteSqlBuilder::build_insert_string(table, &columns, ConflictResolution::OnConflictReplace as i32);
            let args: Vec<ValueObject> = columns.iter().filter_map(|c| row.get(c).cloned()).collect();
            if exec_sql(&conn, &sql, &args).is_ok() {
                inserted += 1;
            }
        }
        (0, inserted)
    }

    fn batch_insert_returning(&self, table: &str, rows: &ValuesBuckets, _fields: &[String], _r: ConflictResolution) -> (i32, Results) {
        let (code, count) = self.batch_insert(table, rows);
        (code, Results::new(count as i32))
    }

    fn update(&self, row: &ValuesBucket, predicates: &dyn AbsRdbPredicates, _fields: &[String], resolution: ConflictResolution) -> (i32, Results) {
        let set_columns: Vec<String> = row.columns().cloned().collect();
        if set_columns.is_empty() { return (-1, Results::default()); }
        let table = predicates.get_table_name();
        let where_clause = predicates.get_where_clause();
        let sql = SqliteSqlBuilder::build_update_string(table, &set_columns, &where_clause, resolution as i32);

        let mut args: Vec<ValueObject> = set_columns.iter().filter_map(|c| row.get(c).cloned()).collect();
        args.extend(predicates.get_where_args());

        let conn = match self.get_conn(false) { Ok(c) => c, Err(_) => return (-1, Results::default()) };
        match exec_sql(&conn, &sql, &args) {
            Ok(changes) => (0, Results::new(changes)),
            Err(_) => (-1, Results::default()),
        }
    }

    fn delete(&self, predicates: &dyn AbsRdbPredicates, _fields: &[String]) -> (i32, Results) {
        let table = predicates.get_table_name();
        let where_clause = predicates.get_where_clause();
        let sql = SqliteSqlBuilder::build_delete_string(table, &where_clause);

        let conn = match self.get_conn(false) { Ok(c) => c, Err(_) => return (-1, Results::default()) };
        match exec_sql(&conn, &sql, &predicates.get_where_args()) {
            Ok(changes) => (0, Results::new(changes)),
            Err(_) => (-1, Results::default()),
        }
    }

    fn query_sql(&self, sql: &str, args: &[ValueObject]) -> Box<dyn crate::result_set::ResultSetTrait> {
        match self.do_query(sql, args) {
            Ok(stmt) => Box::new(crate::result_set::StepResultSet::new(
                Arc::new(Mutex::new(stmt)),
                sql.to_string(),
                args.to_vec(),
            )),
            Err(_) => Box::new(crate::result_set::EmptyResultSet),
        }
    }

    fn query_by_step(&self, sql: &str, args: &[ValueObject], _pre_count: bool) -> Box<dyn crate::result_set::ResultSetTrait> {
        self.query_sql(sql, args)
    }

    fn execute_sql(&self, sql: &str, args: &[ValueObject]) -> i32 {
        let conn = match self.get_conn(false) { Ok(c) => c, Err(_) => return -1 };
        match exec_sql(&conn, sql, args) { Ok(_) => 0, Err(_) => -1 }
    }

    fn execute(&self, sql: &str, args: &[ValueObject], _trx_id: i64) -> (i32, ValueObject) {
        let conn = match self.get_conn(false) { Ok(c) => c, Err(_) => return (-1, ValueObject::Nil) };
        match exec_for_value(&conn, sql, args) {
            Ok(v) => (0, v),
            Err(_) => (-1, ValueObject::Nil),
        }
    }

    fn execute_ext(&self, sql: &str, args: &[ValueObject]) -> (i32, Results) {
        let conn = match self.get_conn(false) { Ok(c) => c, Err(_) => return (-1, Results::default()) };
        match exec_sql(&conn, sql, args) {
            Ok(changes) => (0, Results::new(changes)),
            Err(_) => (-1, Results::default()),
        }
    }

    fn execute_and_get_long(&self, sql: &str, args: &[ValueObject]) -> (i32, i64) {
        let (code, v) = self.execute(sql, args, 0);
        match v { ValueObject::Int(i) => (code, i), _ => (code, 0) }
    }

    fn execute_and_get_string(&self, sql: &str, args: &[ValueObject]) -> (i32, String) {
        let (code, v) = self.execute(sql, args, 0);
        match v { ValueObject::String(s) => (code, s), _ => (code, String::new()) }
    }

    fn execute_for_last_inserted_row_id(&self, sql: &str, args: &[ValueObject]) -> (i32, i64) {
        let conn = match self.get_conn(false) { Ok(c) => c, Err(_) => return (-1, -1) };
        match exec_sql(&conn, sql, args) {
            Ok(_) => match exec_for_value(&conn, "SELECT last_insert_rowid()", &[]) {
                Ok(ValueObject::Int(id)) => (0, id),
                _ => (0, 0),
            }
            Err(_) => (-1, -1),
        }
    }

    fn execute_for_changed_row_count(&self, sql: &str, args: &[ValueObject]) -> (i32, i64) {
        let conn = match self.get_conn(false) { Ok(c) => c, Err(_) => return (-1, 0) };
        match exec_sql(&conn, sql, args) {
            Ok(changes) => (0, changes as i64),
            Err(_) => (-1, 0),
        }
    }

    fn get_version(&self) -> i32 { self.state.read().unwrap().version }
    fn set_version(&self, version: i32) -> i32 {
        let conn = match self.get_conn(false) { Ok(c) => c, Err(_) => return -1 };
        match exec_sql(&conn, &format!("PRAGMA user_version = {}", version), &[]) {
            Ok(_) => { self.state.write().unwrap().version = version; 0 }
            Err(_) => -1,
        }
    }

    fn begin_transaction(&self) -> i32 {
        let conn = match self.get_conn(false) { Ok(c) => c, Err(_) => return -1 };
        match exec_sql(&conn, "BEGIN EXCLUSIVE", &[]) { Ok(_) => 0, Err(_) => -1 }
    }
    fn begin_trans(&self) -> (i32, i64) { (self.begin_transaction(), 1) }
    fn rollback(&self) -> i32 {
        let conn = match self.get_conn(false) { Ok(c) => c, Err(_) => return -1 };
        match exec_sql(&conn, "ROLLBACK", &[]) { Ok(_) => 0, Err(_) => -1 }
    }
    fn rollback_by_id(&self, _id: i64) -> i32 { self.rollback() }
    fn commit(&self) -> i32 {
        let conn = match self.get_conn(false) { Ok(c) => c, Err(_) => return -1 };
        match exec_sql(&conn, "COMMIT", &[]) { Ok(_) => 0, Err(_) => -1 }
    }
    fn commit_by_id(&self, _id: i64) -> i32 { self.commit() }
    fn is_in_transaction(&self) -> bool {
        self.state.read().unwrap().connection_pool.as_ref()
            .map(|p| p.is_in_transaction()).unwrap_or(false)
    }
    fn is_open(&self) -> bool { self.state.read().unwrap().is_open }
    fn get_path(&self) -> String { self.state.read().unwrap().path.clone() }
    fn is_read_only(&self) -> bool { self.state.read().unwrap().is_read_only }
    fn is_memory_rdb(&self) -> bool { self.state.read().unwrap().is_memory_rdb }
    fn is_holding_connection(&self) -> bool { self.state.read().unwrap().connection_pool.is_some() }

    fn backup(&self, path: &str, _key: &[u8], _verify: bool) -> i32 {
        let conn = match self.get_conn(false) { Ok(c) => c, Err(_) => return -1 };
        match backup_db(&conn, path, &[]) { Ok(_) => 0, Err(_) => -1 }
    }

    fn restore(&self, backup_path: &str, _key: &[u8]) -> i32 {
        let dest = self.get_path();
        let conn = match self.get_conn(false) { Ok(c) => c, Err(_) => return -1 };
        match crate::sqlite::connection::restore_db(&conn, backup_path, &dest) {
            Ok(_) => 0, Err(_) => -1,
        }
    }

    fn interrupt_backup(&self) -> i32 { 0 }
    fn get_backup_status(&self) -> i32 { 0 }
    fn set_distributed_tables(&self, _t: &[String], _ty: i32, _cfg: &DistributedConfig) -> i32 { 0 }
    fn rekey(&self, param: &CryptoParam) -> i32 {
        let state = self.state.read().unwrap();
        if let Some(ref pool) = state.connection_pool {
            match pool.rekey(param) { Ok(_) => 0, Err(_) => -1 }
        } else { -1 }
    }
    fn obtain_distributed_table_name(&self, d: &str, t: &str) -> (String, i32) {
        (format!("{}_{}", d, t), 0)
    }
    fn sync_brief(&self, _o: &SyncOption, _t: &[String], _cb: &dyn Fn(&Briefs)) -> i32 { -801 }
    fn sync_detail(&self, _o: &SyncOption, _t: &[String], _cb: &dyn Fn(Details)) -> i32 { -801 }
    fn subscribe(&self, _o: &SubscribeOption, _obs: Arc<dyn RdbStoreObserver>) -> i32 { 0 }
    fn unsubscribe(&self, _o: &SubscribeOption, _obs: Arc<dyn RdbStoreObserver>) -> i32 { 0 }
    fn register_auto_sync_callback(&self, _obs: Arc<dyn DetailProgressObserver>) -> i32 { 0 }
    fn unregister_auto_sync_callback(&self, _obs: Arc<dyn DetailProgressObserver>) -> i32 { 0 }
    fn notify(&self, _event: &str) -> i32 { 0 }

    fn count(&self, predicates: &dyn AbsRdbPredicates) -> (i32, i64) {
        let sql = SqliteSqlBuilder::build_count_string(
            predicates.get_table_name(), &predicates.get_where_clause(), false, None);
        let (code, v) = self.execute(&sql, &predicates.get_where_args(), 0);
        match v { ValueObject::Int(c) => (code, c), _ => (-1, 0) }
    }

    fn get_modify_time(&self, _t: &str, _c: &str, _k: &[PrimaryKey]) -> ModifyTime { ModifyTime::default() }
    fn get_rebuilt(&self) -> RebuiltType { self.state.read().unwrap().rebuild }
    fn clean_dirty_data(&self, _t: &str, _c: u64) -> i32 { 0 }

    fn attach(&self, config: &RdbStoreConfig, name: &str, _wait: i32) -> (i32, i32) {
        let conn = match self.get_conn(false) { Ok(c) => c, Err(_) => return (-1, -1) };
        let sql = format!("ATTACH DATABASE '{}' AS {}", config.get_path(), name);
        match exec_sql(&conn, &sql, &[]) { Ok(_) => (0, 0), Err(_) => (-1, -1) }
    }

    fn detach(&self, name: &str, _wait: i32) -> (i32, i32) {
        let conn = match self.get_conn(false) { Ok(c) => c, Err(_) => return (-1, -1) };
        match exec_sql(&conn, &format!("DETACH DATABASE {}", name), &[]) {
            Ok(_) => (0, 0), Err(_) => (-1, -1),
        }
    }

    fn modify_lock_status(&self, _p: &dyn AbsRdbPredicates, _l: bool) -> i32 { -801 }
    fn get_db_type(&self) -> i32 { self.config.get_db_type() as i32 }
    fn lock_cloud_container(&self) -> (i32, u32) { (0, 0) }
    fn unlock_cloud_container(&self) -> i32 { 0 }
    fn is_slave_diff_from_master(&self) -> bool { false }
    fn clean_dirty_log(&self, _t: &str, _c: u64) -> i32 { 0 }
    fn init_knowledge_schema(&self, _s: &RdbKnowledgeSchema) -> i32 { 0 }
    fn register_algo(&self, _n: &str, _f: ClusterAlgoFunc) -> i32 { 0 }
    fn config_locale(&self, locale: &str) -> i32 {
        let state = self.state.read().unwrap();
        if let Some(ref pool) = state.connection_pool {
            match pool.config_locale(locale) { Ok(_) => 0, Err(_) => -1 }
        } else { -1 }
    }
    fn set_searchable(&self, _s: bool) -> i32 { 0 }
}

pub fn create_rdb_store(config: &RdbStoreConfig, version: i32) -> (i32, Arc<RdbStoreImpl>) {
    let store = Arc::new(RdbStoreImpl::new(config));
    let code = store.init(version);
    (code, store)
}
