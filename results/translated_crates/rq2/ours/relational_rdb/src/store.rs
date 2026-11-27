use std::rc::Rc;
use std::cell::RefCell;
use std::sync::{Arc, Mutex};
use crate::ValueObject;
use crate::ValuesBucket;
use crate::ConflictResolution;
use crate::RdbStoreConfig;
use crate::Predicates;
use crate::ResultSet;
use crate::error::{Result, Error, OH_Rdb_ErrCode};
use crate::config::CryptoParam;
use crate::observers::{ObserverManager, types::{ProgressDetails, SqlExecutionInfo, SubscribeMode}};
use crate::{Transaction, transaction::TransactionToken};
use std::collections::HashSet;
pub trait DatabaseBackend: Send + Sync {
    fn open(&mut self, config: &RdbStoreConfig) -> Result<()>;
    fn close(&mut self) -> Result<()>;
    fn execute_sql(&self, sql: &str, args: &[ValueObject]) -> Result<Option<ValueObject>>;
    fn query_sql(&self, sql: &str, args: &[ValueObject]) -> Result<Box<dyn ResultSet>>;
    fn backup(&self, dest: &str) -> Result<()>;
    fn restore(&self, src: &str) -> Result<()>;
    fn attach(&mut self, config: &RdbStoreConfig, alias: &str, wait_time: i64) -> Result<usize>;
    fn detach(&mut self, alias: &str, wait_time: i64) -> Result<usize>;
    fn get_version(&self) -> Result<i32>;
    fn set_version(&self, version: i32) -> Result<()>;
    fn config_locale(&self, locale: &str) -> Result<()>;
    fn rekey(&mut self, crypto_param: &CryptoParam) -> Result<()>;
    fn set_distributed_tables(&self, _tables: &[String], _distributed_type: crate::distributed::DistributedType, _auto_sync: bool) -> Result<()> { Ok(()) }
    fn has_distributed_tables(&self) -> bool { false }
    fn start_sync(&self, _option: &crate::distributed::SyncOption, _predicates: &crate::predicates::Predicates, _callback: Box<dyn FnOnce(crate::distributed::SyncResult) + Send + 'static>) -> Result<()> { Ok(()) }
    fn cloud_sync(&self, _option: &crate::distributed::SyncOption, _input: crate::distributed::CloudSyncInput, _progress_callback: Option<Box<dyn Fn(crate::distributed::ProgressDetails) + Send + 'static>>, _completion_callback: Option<Box<dyn FnOnce(crate::distributed::SyncResult) + Send + 'static>>) -> Result<()> { Ok(()) }
    fn get_remote_table_name(&self, _device: &str, _local_table: &str) -> Result<String> { Err(Error::from(OH_Rdb_ErrCode::NotExist)) }
    fn begin_transaction(&self) -> Result<()> { Ok(()) }
    fn commit_transaction(&self) -> Result<()> { Ok(()) }
    fn rollback_transaction(&self) -> Result<()> { Ok(()) }
    fn modify_lock_status(&self, _predicates: &crate::predicates::Predicates, _locked: bool) -> Result<()> { Ok(()) }
    fn clean_dirty_data(&self, _table: &str, _cursor: u64) -> Result<()> { Ok(()) }

    /// Returns whether vector database engine is supported.
    /// Default implementation returns false; platform-specific backends should override.
    fn supports_vector(&self) -> bool { false }

    /// Returns whether the given tokenizer is supported.
    /// Default implementation delegates to Tokenizer::is_supported().
    fn is_tokenizer_supported(&self, tokenizer: crate::config::Tokenizer) -> bool { tokenizer.is_supported() }

    fn subscribe_data_change(&self, _manager: Arc<Mutex<ObserverManager>>) {}
    fn subscribe_sync_progress(&self, _manager: Arc<Mutex<ObserverManager>>) {}
    fn subscribe_statistics(&self, _manager: Arc<Mutex<ObserverManager>>) {}
    fn subscribe_perf_stat(&self, _manager: Arc<Mutex<ObserverManager>>) {}
    fn subscribe_log(&self, _manager: Arc<Mutex<ObserverManager>>) {}

    /// Returns the device ID for data change notifications.
    /// Default implementation returns "local"; platform-specific backends can override.
    fn get_device_id(&self) -> String { "local".to_string() }
}

// unit_id: unit.rust.store.rdb_store_struct
pub struct RdbStore {
    pub config: crate::config::RdbStoreConfig,
    pub inner: Box<dyn DatabaseBackend>,
    pub observers: Arc<Mutex<ObserverManager>>,
    pub is_system_app: bool,
    pub active_transaction: bool,
    pub is_closed: bool,
    pub attached_aliases: HashSet<String>,
}

impl RdbStore {
    pub fn open(mut config: RdbStoreConfig) -> Result<Self> {
        config.validate()?;
        let ctx = config.context.clone().unwrap_or_default();
        crate::param_parsing::resolve_database_path(&mut config, &ctx)?;
        if !config.persist && config.path.as_ref().map_or(false, |p| !p.is_empty()) {
            return Err(Error::from(OH_Rdb_ErrCode::NotSupported));
        }
        let mut backend: Box<dyn DatabaseBackend> = match config.db_type {
            crate::config::DbType::Sqlite => Box::new(crate::backend::SqliteBackend::new()),
            crate::config::DbType::Vector => Box::new(crate::backend::VectorBackend::new()),
            _ => return Err(Error::from(OH_Rdb_ErrCode::NotSupported)),
        };
        if !backend.is_tokenizer_supported(config.tokenizer) {
            return Err(Error::from(OH_Rdb_ErrCode::NotSupported));
        }
        backend.open(&config)?;
        let observers = Arc::new(Mutex::new(ObserverManager::new()));
        let is_system_app = config.is_system_app;
        Ok(RdbStore {
            config,
            inner: backend,
            observers,
            is_system_app,
            active_transaction: false,
            is_closed: false,
            attached_aliases: HashSet::new(),
        })
    }

    pub fn is_system_app_called(&self) -> bool {
        self.is_system_app
    }

    pub fn close(&mut self) -> Result<()> {
        if self.is_closed {
            return Ok(());
        }
        if self.active_transaction {
            let _ = self.inner.rollback_transaction();
            self.finish_transaction();
        }
        self.attached_aliases.clear();
        self.observers.lock().unwrap().unregister_all();
        self.inner.close()?;
        self.is_closed = true;
        Ok(())
    }

    pub(crate) fn finish_transaction(&mut self) {
        self.active_transaction = false;
    }

    pub fn on(&mut self, event: &str, mode: Option<SubscribeMode>, callback: Arc<dyn crate::observers::DataObserver>) -> Result<()> {
        let mode = match event {
            "dataChange" => {
                let m = mode.ok_or_else(|| Error::param_error("mode is required for dataChange"))?;
                if !matches!(m, SubscribeMode::Remote | SubscribeMode::Local) {
                    return Err(Error::param_error("invalid mode for dataChange"));
                }
                m
            }
            "autoSyncProgress" => {
                if mode.is_some() {
                    return Err(Error::param_error("mode not allowed for autoSyncProgress"));
                }
                SubscribeMode::SyncProgress
            }
            "statistics" => {
                if mode.is_some() {
                    return Err(Error::param_error("mode not allowed for statistics"));
                }
                SubscribeMode::Statistics
            }
            "perfStat" => {
                if mode.is_some() {
                    return Err(Error::param_error("mode not allowed for perfStat"));
                }
                if self.config.db_type != crate::config::DbType::Sqlite || self.is_closed {
                    return Err(Error::new(OH_Rdb_ErrCode::NotSupported, "perfStat only supported for SQLite and open store"));
                }
                SubscribeMode::PerfStat
            }
            "sqliteErrorOccurred" => {
                if mode.is_some() {
                    return Err(Error::param_error("mode not allowed for sqliteErrorOccurred"));
                }
                if self.config.db_type != crate::config::DbType::Sqlite || self.is_closed {
                    return Err(Error::new(OH_Rdb_ErrCode::NotSupported, "sqliteErrorOccurred only supported for SQLite and open store"));
                }
                SubscribeMode::Log
            }
            _ => return Ok(()),
        };
        let observer = match event {
            "dataChange" => crate::observers::types::Observer::DataChange(Arc::clone(&callback)),
            "dataChangeDetail" => crate::observers::types::Observer::DataChangeDetail(Arc::clone(&callback)),
            "autoSyncProgress" => crate::observers::types::Observer::SyncProgress(Arc::clone(&callback)),
            "statistics" => crate::observers::types::Observer::Statistic(Arc::clone(&callback)),
            "perfStat" => crate::observers::types::Observer::PerfStat(Arc::clone(&callback)),
            "sqliteErrorOccurred" => crate::observers::types::Observer::Log(Arc::clone(&callback)),
            _ => unreachable!(),
        };
        self.observers.lock().unwrap().register(mode, observer).map_err(|e| Error::from(e))?;
        match event {
            "dataChange" => self.inner.subscribe_data_change(Arc::clone(&self.observers)),
            "autoSyncProgress" => self.inner.subscribe_sync_progress(Arc::clone(&self.observers)),
            "statistics" => self.inner.subscribe_statistics(Arc::clone(&self.observers)),
            "perfStat" => self.inner.subscribe_perf_stat(Arc::clone(&self.observers)),
            "sqliteErrorOccurred" => self.inner.subscribe_log(Arc::clone(&self.observers)),
            _ => (),
        }
        Ok(())
    }

    pub fn off(&mut self, event: &str, callback: Option<&Arc<dyn crate::observers::DataObserver>>) -> Result<()> {
        match event {
            "dataChange" => {
                if let Some(cb) = callback {
                    self.observers.lock().unwrap().unregister(SubscribeMode::Remote, Some(cb))?;
                    self.observers.lock().unwrap().unregister(SubscribeMode::Local, Some(cb))?;
                } else {
                    self.observers.lock().unwrap().unregister(SubscribeMode::Remote, None)?;
                    self.observers.lock().unwrap().unregister(SubscribeMode::Local, None)?;
                }
            },
            "autoSyncProgress" => {
                if let Some(cb) = callback {
                    self.observers.lock().unwrap().unregister(SubscribeMode::SyncProgress, Some(cb))?;
                } else {
                    self.observers.lock().unwrap().unregister(SubscribeMode::SyncProgress, None)?;
                }
            },
            "statistics" => {
                if let Some(cb) = callback {
                    self.observers.lock().unwrap().unregister(SubscribeMode::Statistics, Some(cb))?;
                } else {
                    self.observers.lock().unwrap().unregister(SubscribeMode::Statistics, None)?;
                }
            },
            "perfStat" => {
                if let Some(cb) = callback {
                    self.observers.lock().unwrap().unregister(SubscribeMode::PerfStat, Some(cb))?;
                } else {
                    self.observers.lock().unwrap().unregister(SubscribeMode::PerfStat, None)?;
                }
            },
            "sqliteErrorOccurred" => {
                if let Some(cb) = callback {
                    self.observers.lock().unwrap().unregister(SubscribeMode::Log, Some(cb))?;
                } else {
                    self.observers.lock().unwrap().unregister(SubscribeMode::Log, None)?;
                }
            },
            _ => {} // unknown events are silently ignored
        }
        Ok(())
    }

    pub fn backup(&self, dest: &str) -> Result<()> {
        if self.is_closed {
            return Err(OH_Rdb_ErrCode::AlreadyClosed.into());
        }
        if self.config.read_only || matches!(self.config.storage_mode, crate::config::StorageMode::Memory) {
            return Err(OH_Rdb_ErrCode::NotSupported.into());
        }
        if dest.is_empty() {
            return Err(OH_Rdb_ErrCode::E_INVALID_FILE_PATH.into());
        }
        let parent = std::path::Path::new(dest).parent();
        if parent.is_none() || !parent.unwrap().is_dir() {
            return Err(OH_Rdb_ErrCode::E_INVALID_FILE_PATH.into());
        }
        let db_path = self.config.path.as_deref().unwrap_or("");
        if db_path.is_empty() || !std::path::Path::new(db_path).exists() {
            return Ok(());
        }
        self.inner.backup(dest)
    }

    pub fn restore(&self, src: &str) -> Result<()> {
        if self.is_closed {
            return Err(OH_Rdb_ErrCode::AlreadyClosed.into());
        }
        if self.config.read_only {
            return Err(OH_Rdb_ErrCode::NotSupported.into());
        }
        if self.config.storage_mode == crate::config::StorageMode::Memory {
            return Err(OH_Rdb_ErrCode::NotSupported.into());
        }
        if !std::path::Path::new(src).exists() {
            return Err(Error::from(OH_Rdb_ErrCode::E_INVALID_FILE_PATH));
        }
        self.inner.restore(src)?;
        Ok(())
    }

    pub fn attach(&mut self, config: &RdbStoreConfig, alias: &str, wait_time: i64) -> Result<usize> {
        if self.is_closed {
            return Err(OH_Rdb_ErrCode::AlreadyClosed.into());
        }
        if alias.is_empty() || wait_time < 1 || wait_time > 300 {
            return Err(OH_Rdb_ErrCode::InvalidArgs.into());
        }
        // Allow attaching encrypted database to non-encrypted main,
        // but reject attaching non-encrypted database to encrypted main.
        if !self.config.encrypt_key.is_empty() && config.encrypt_key.is_empty() {
            return Err(OH_Rdb_ErrCode::NotSupported.into());
        }
        if config.read_only || config.db_type == crate::config::DbType::Vector {
            return Err(OH_Rdb_ErrCode::NotSupported.into());
        }
        if self.attached_aliases.contains(alias) {
            return Err(OH_Rdb_ErrCode::AttachedDatabaseExist.into());
        }
        let count = self.inner.attach(config, alias, wait_time)?;
        self.attached_aliases.insert(alias.to_string());
        Ok(count)
    }

    pub fn detach(&mut self, alias: &str, wait_time: i64) -> Result<usize> {
        if self.is_closed {
            return Err(OH_Rdb_ErrCode::AlreadyClosed.into());
        }
        if alias.is_empty() {
            return Err(OH_Rdb_ErrCode::InvalidArgs.into());
        }
        if wait_time < 0 || wait_time > 300 {
            return Err(OH_Rdb_ErrCode::InvalidArgs.into());
        }
        if !self.attached_aliases.contains(alias) {
            return Ok(self.attached_aliases.len());
        }
        let count = self.inner.detach(alias, wait_time)?;
        self.attached_aliases.remove(alias);
        Ok(count)
    }

    pub fn get_version(&self) -> Result<i32> {
        if self.is_closed {
            return Err(OH_Rdb_ErrCode::AlreadyClosed.into());
        }
        match self.inner.get_version() {
            Ok(v) => Ok(v),
            Err(e) if e.code == OH_Rdb_ErrCode::NotSupported => {
                eprintln!("warning: backend get_version not supported, defaulting to 0");
                Ok(0)
            }
            Err(e) => Err(e),
        }
    }

    pub fn set_version(&mut self, version: i32) -> Result<()> {
        if self.is_closed {
            return Err(OH_Rdb_ErrCode::AlreadyClosed.into());
        }
        match self.inner.set_version(version) {
            Ok(()) => Ok(()),
            Err(e) if e.code == OH_Rdb_ErrCode::NotSupported => {
                eprintln!("warning: backend set_version not supported; version will be lost on close");
                Ok(())
            }
            Err(e) => Err(e),
        }
    }

    pub fn config_locale(&self, locale: &str) -> Result<()> {
        if self.is_closed {
            return Err(OH_Rdb_ErrCode::AlreadyClosed.into());
        }
        if locale.is_empty() {
            return Err(OH_Rdb_ErrCode::InvalidArgs.into());
        }
        self.inner.config_locale(locale)
    }

    pub fn rekey(&mut self, crypto_param: &crate::config::CryptoParam) -> Result<()> {
        if self.is_closed {
            return Err(OH_Rdb_ErrCode::AlreadyClosed.into());
        }
        if !crypto_param.is_valid() {
            return Err(OH_Rdb_ErrCode::InvalidArgs.into());
        }
        self.inner.rekey(crypto_param)
    }

    pub fn insert(&self, table: &str, bucket: &ValuesBucket, resolution: ConflictResolution) -> Result<i64> {
        if self.is_closed {
            return Err(OH_Rdb_ErrCode::AlreadyClosed.into());
        }
        crate::sql_utils::check_table_name(table)?;
        crate::sql_utils::check_values_bucket(bucket)?;
        match resolution {
            ConflictResolution::OnConflictNone
            | ConflictResolution::OnConflictRollback
            | ConflictResolution::OnConflictAbort
            | ConflictResolution::OnConflictFail
            | ConflictResolution::OnConflictIgnore
            | ConflictResolution::OnConflictReplace => {}
        }
        if resolution == ConflictResolution::OnConflictReplace {
            for (_, value) in bucket.iter() {
                if matches!(value, ValueObject::Assets(_)) {
                    return Err(OH_Rdb_ErrCode::InvalidArgs.into());
                }
            }
        }
        let (sql, bind_args) = crate::sql_utils::build_insert_sql(table, bucket, resolution)?;
        let result = self.inner.execute_sql(&sql, &bind_args)?;
        match result {
            Some(ValueObject::Int(rowid)) => {
                self.observers.lock().unwrap().notify_data_change(&[self.inner.get_device_id()]);
                Ok(rowid)
            },
            _ => Err(OH_Rdb_ErrCode::InternalError.into()),
        }
    }

    pub fn batch_insert(&self, table: &str, buckets: &[ValuesBucket]) -> Result<i64> {
        if self.is_closed {
            return Err(OH_Rdb_ErrCode::AlreadyClosed.into());
        }
        crate::sql_utils::check_table_name(table)?;
        if buckets.is_empty() {
            return Err(OH_Rdb_ErrCode::InvalidArgs.into());
        }
        for bucket in buckets {
            crate::sql_utils::check_values_bucket(bucket)?;
        }
        let resolution = ConflictResolution::OnConflictNone;
        self.inner.execute_sql("BEGIN", &[])?;
        let mut inserted_rows: i64 = 0;
        for bucket in buckets {
            let (sql, args) = match crate::sql_utils::build_insert_sql(table, bucket, resolution) {
                Ok(pair) => pair,
                Err(e) => {
                    let _ = self.inner.execute_sql("ROLLBACK", &[]);
                    return Err(e);
                }
            };
            if let Err(e) = self.inner.execute_sql(&sql, &args) {
                let _ = self.inner.execute_sql("ROLLBACK", &[]);
                return Err(e);
            }
            inserted_rows += 1;
        }
        if let Err(e) = self.inner.execute_sql("COMMIT", &[]) {
            let _ = self.inner.execute_sql("ROLLBACK", &[]);
            return Err(e);
        }
        self.observers.lock().unwrap().notify_data_change(&[self.inner.get_device_id()]);
        Ok(inserted_rows)
    }

    pub fn replace(&self, table: &str, bucket: &ValuesBucket) -> Result<i64> {
        if self.is_closed {
            return Err(OH_Rdb_ErrCode::AlreadyClosed.into());
        }
        crate::sql_utils::check_table_name(table)?;
        crate::sql_utils::check_values_bucket(bucket)?;


        let columns: Vec<String> = bucket.iter().map(|(k, _)| k.clone()).collect();
        let placeholders = vec!["?"; columns.len()].join(", ");
        let sql = format!("INSERT OR REPLACE INTO {} ({}) VALUES ({})", table, columns.join(", "), placeholders);
        let bind_args: Vec<ValueObject> = bucket.iter().map(|(_, v)| v.clone()).collect();

        let result = self.inner.execute_sql(&sql, &bind_args)?;
        match result {
            Some(ValueObject::Int(rowid)) => {
                self.observers.lock().unwrap().notify_data_change(&[self.inner.get_device_id()]);
                Ok(rowid)
            }
            _ => Err(OH_Rdb_ErrCode::InternalError.into()),
        }
    }

    pub fn delete_store(config: &RdbStoreConfig) -> Result<()> {
        let path = config.path.as_deref().unwrap_or("");
        if path.is_empty() {
            return Err(Error::from(OH_Rdb_ErrCode::InvalidArgs));
        }
        let remove = |p: &str| -> Result<()> {
            match std::fs::remove_file(p) {
                Ok(()) => Ok(()),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
                Err(_) => Err(Error::from(OH_Rdb_ErrCode::E_INVALID_FILE_PATH)),
            }
        };
        match config.db_type {
            crate::config::DbType::Sqlite => {
                remove(path)?;
                remove(&format!("{}-wal", path))?;
                remove(&format!("{}-shm", path))?;
            },
            crate::config::DbType::Vector => {
                let vector_path = format!("{}.vector", path.trim_end_matches(".db"));
                remove(&vector_path)?;
                remove(&format!("{}-wal", vector_path))?;
                remove(&format!("{}-shm", vector_path))?;
            },
            _ => return Err(Error::from(OH_Rdb_ErrCode::NotSupported)),
        }
        Ok(())
    }

    pub fn delete_by_name(name: &str, base_path: &str, security_level: crate::config::SecurityLevel) -> Result<()> {
        let path = format!("{}/{}", base_path, name);
        let mut sqlite_config = RdbStoreConfig::new(name, security_level);
        sqlite_config.path = Some(path.clone());
        sqlite_config.db_type = crate::config::DbType::Sqlite;
        Self::delete_store(&sqlite_config)?;

        let mut vector_config = RdbStoreConfig::new(name, security_level);
        vector_config.path = Some(path);
        vector_config.db_type = crate::config::DbType::Vector;
        Self::delete_store(&vector_config)?;

        Ok(())
    }

    fn parse_conflict_resolution(value: i32) -> Result<ConflictResolution> {
        match value {
            0 => Ok(ConflictResolution::OnConflictNone),
            1 => Ok(ConflictResolution::OnConflictRollback),
            2 => Ok(ConflictResolution::OnConflictAbort),
            3 => Ok(ConflictResolution::OnConflictFail),
            4 => Ok(ConflictResolution::OnConflictIgnore),
            5 => Ok(ConflictResolution::OnConflictReplace),
            _ => Err(Error::from(OH_Rdb_ErrCode::InvalidArgs)),
        }
    }

    pub fn update(&self, predicates: Option<&Predicates>, bucket: &ValuesBucket, resolution: ConflictResolution) -> Result<i32> {
        let predicates = predicates.ok_or(OH_Rdb_ErrCode::InvalidArgs)?;
        if self.is_closed {
            return Err(OH_Rdb_ErrCode::AlreadyClosed.into());
        }
        crate::sql_utils::check_values_bucket(bucket)?;
        let (sql, bind_args) = crate::sql_utils::build_update_sql(predicates, bucket, resolution)?;
        let result = self.inner.execute_sql(&sql, &bind_args)?;
        match result {
            Some(ValueObject::Int(affected)) => {
                self.observers.lock().unwrap().notify_data_change(&[self.inner.get_device_id()]);
                Ok(affected as i32)
            },
            _ => Err(OH_Rdb_ErrCode::InternalError.into()),
        }
    }

    pub fn delete(&self, predicates: Option<&Predicates>, resolution: ConflictResolution) -> Result<i32> {
        let predicates = predicates.ok_or(OH_Rdb_ErrCode::InvalidArgs)?;
        if self.is_closed {
            return Err(OH_Rdb_ErrCode::AlreadyClosed.into());
        }
        crate::sql_utils::check_table_name(&predicates.table)?;
        let where_clause = predicates.get_where_clause();
        crate::sql_utils::check_where_clause(where_clause)?;
        let conflict_clause = match resolution {
            ConflictResolution::OnConflictNone => "",
            ConflictResolution::OnConflictRollback => " OR ROLLBACK",
            ConflictResolution::OnConflictAbort => " OR ABORT",
            ConflictResolution::OnConflictFail => " OR FAIL",
            ConflictResolution::OnConflictIgnore => " OR IGNORE",
            ConflictResolution::OnConflictReplace => " OR REPLACE",
        };
        let where_clause = predicates.get_where_clause();
        let bind_args = predicates.get_bind_args();
        let sql = if where_clause.is_empty() {
            format!("DELETE{} FROM {}", conflict_clause, predicates.table)
        } else {
            format!("DELETE{} FROM {} WHERE {}", conflict_clause, predicates.table, where_clause)
        };
        let result = self.inner.execute_sql(&sql, &bind_args)?;
        match result {
            Some(ValueObject::Int(affected)) => {
                self.observers.lock().unwrap().notify_data_change(&[self.inner.get_device_id()]);
                Ok(affected as i32)
            },
            _ => Err(OH_Rdb_ErrCode::InternalError.into()),
        }
    }

    pub fn query(&self, predicates: &Predicates, columns: &[&str]) -> Result<Box<dyn ResultSet>> {
        if self.is_closed {
            return Err(OH_Rdb_ErrCode::AlreadyClosed.into());
        }
        crate::sql_utils::check_table_name(predicates.get_table_name())?;
        let where_clause = predicates.get_where_clause();
        crate::sql_utils::check_where_clause(where_clause)?;
        let cols: Vec<String> = columns.iter().map(|&c| c.to_string()).collect();
        crate::sql_utils::check_columns(&cols)?;
        let sql = predicates.build_query_string(columns);
        let bind_args = predicates.get_bind_args();
        let result_set = self.inner.query_sql(&sql, bind_args)?;
        Ok(result_set)
    }

    pub fn query_sql(&self, sql: &str, args: &[ValueObject]) -> Result<Box<dyn ResultSet>> {
        if self.is_closed {
            return Err(OH_Rdb_ErrCode::AlreadyClosed.into());
        }
        self.inner.query_sql(sql, args)
    }

    pub fn execute_sql(&self, sql: &str, args: &[ValueObject]) -> Result<Option<ValueObject>> {
        if self.is_closed {
            return Err(OH_Rdb_ErrCode::AlreadyClosed.into());
        }
        self.inner.execute_sql(sql, args)
    }

    // Injection point for external native engine (e.g., OHOS distributed sync service)
    // to deliver sync progress events. The current implementation delegates to
    // ObserverManager::notify_sync_progress.
    pub fn notify_sync_progress_from_native(&self, details: &ProgressDetails) {
        self.observers.lock().unwrap().notify_sync_progress(details);
    }

    // Injection point for external native engine (e.g., OHOS SQL statistic service)
    // to deliver SQL execution statistics. Delegates to ObserverManager::notify_statistic.
    pub fn notify_statistic_from_native(&self, info: &SqlExecutionInfo) {
        self.observers.lock().unwrap().notify_statistic(info);
    }

    // Injection point for external native engine (e.g., OHOS perf stat service)
    // to deliver performance statistics. Delegates to ObserverManager::notify_perf_stat.
    pub fn notify_perf_stat_from_native(&self, info: &SqlExecutionInfo) {
        self.observers.lock().unwrap().notify_perf_stat(info);
    }

    // Injection point for external native engine (e.g., OHOS SQLite log service)
    // to deliver SQLite error logs. Delegates to ObserverManager::notify_log.
    pub fn notify_log_from_native(&self, error_code: i32, error_msg: &str) {
        self.observers.lock().unwrap().notify_log(error_code, error_msg);
    }

    // Injection point for external native engine (e.g., OHOS distributed data change
    // service) to deliver remote data change events with device IDs.
    pub fn notify_data_change_from_native(&self, devices: &[String]) {
        self.observers.lock().unwrap().notify_data_change(devices);
    }

    pub fn begin_transaction(store: Rc<RefCell<Self>>) -> Result<Transaction> {
        {
            let mut store_mut = store.borrow_mut();
            if store_mut.is_closed {
                return Err(OH_Rdb_ErrCode::AlreadyClosed.into());
            }
            if store_mut.active_transaction {
                return Err(OH_Rdb_ErrCode::AlreadyClosed.into());
            }
            store_mut.inner.begin_transaction()?;
            store_mut.active_transaction = true;
        }
        let t = Transaction::new(store, TransactionToken::new());
        Ok(t)
    }

}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{RdbStoreConfig, DbType, Tokenizer, SecurityLevel};
    use crate::error::Result;
    use crate::ValuesBucket;
    use crate::ValueObject;
    use crate::ConflictResolution;
    use std::env;
    use std::rc::Rc;
    use std::cell::RefCell;

    fn open_temp_store(db_name: &str) -> Result<RdbStore> {
        let tmp_dir = env::temp_dir();
        let db_path = tmp_dir.join(format!("test_{}_{}.db", db_name, std::process::id()));
        // Clean previous runs
        let _ = std::fs::remove_file(&db_path);
        let _ = std::fs::remove_file(format!("{}.version", db_path.display()));
        let mut config = RdbStoreConfig::new(db_name, SecurityLevel::S1);
        config.set_root_dir(tmp_dir.to_str().unwrap());
        config.db_type = DbType::Sqlite;
        config.tokenizer = Tokenizer::None;
        config.persist = true;
        RdbStore::open(config)
    }

    #[test]
    fn test_version_persistence() -> Result<()> {
        let mut store = open_temp_store("version_test")?;
        assert_eq!(store.get_version()?, 0, "initial version should be 0");
        store.set_version(5)?;
        assert_eq!(store.get_version()?, 5, "version after set should be 5");
        store.close()?;
        // Reopen same file
        let mut store = open_temp_store("version_test")?;
        let v = store.get_version()?;
        assert_eq!(v, 5, "version after reopen should persist as 5, got {}", v);
        store.close()?;
        Ok(())
    }

    #[test]
    fn test_restore_with_invalid_file_returns_error_and_preserves_db() -> Result<()> {
        let mut store = open_temp_store("restore_invalid")?;
        // Create a simple table and insert a row to assert preservation.
        store.execute_sql("CREATE TABLE IF NOT EXISTS t (id INTEGER PRIMARY KEY)", &[])?;
        store.insert("t", ValuesBucket::new(), None)?;
        // Write a non-database file
        let tmp_dir = env::temp_dir();
        let invalid_file = tmp_dir.join(format!("invalid_{}.txt", std::process::id()));
        std::fs::write(&invalid_file, "this is not a database").unwrap();
        let result = store.restore(invalid_file.to_str().unwrap());
        assert!(result.is_err(), "restore with non-db file should fail");
        // Original db should still be functional
        let query = store.query_sql("SELECT * FROM t", &[])?;
        let rows: Vec<_> = query.collect();
        assert_eq!(rows.len(), 1, "original row count should be 1");
        // Check error code is E_CORRUPTED_DB or similar
        if let Err(e) = result {
            assert!(
                e.code == OH_Rdb_ErrCode::DatabaseCorrupted || e.code == OH_Rdb_ErrCode::NotExist,
                "restore error should be CorruptedDb or NotExist, got {:?}", e.code
            );
        }
        store.close()?;
        let _ = std::fs::remove_file(&invalid_file);
        Ok(())
    }

    #[test]
    fn test_transaction_commit_persistence() -> Result<()> {
        let store = open_temp_store("commit_test")?;
        // Create table first
        store.execute_sql("CREATE TABLE IF NOT EXISTS test_commit (id INTEGER PRIMARY KEY, val TEXT)", &[])?;
        let store_rc = Rc::new(RefCell::new(store));
        let mut t = RdbStore::begin_transaction(Rc::clone(&store_rc))?;
        let mut bucket = ValuesBucket::new();
        bucket.insert("val".to_string(), ValueObject::String("commit_test".to_string()));
        t.insert("test_commit", &bucket, ConflictResolution::OnConflictIgnore)?;
        t.commit()?;
        // After commit, row should be visible
        let store_ref = store_rc.borrow();
        let mut rs = store_ref.query_sql("SELECT * FROM test_commit WHERE val = 'commit_test'", &[])?;
        assert!(rs.go_to_next_row()?, "row should be found after commit");
        Ok(())
    }

    #[test]
    fn test_transaction_rollback_discard() -> Result<()> {
        let store = open_temp_store("rollback_test")?;
        store.execute_sql("CREATE TABLE IF NOT EXISTS test_rollback (id INTEGER PRIMARY KEY, val TEXT)", &[])?;
        let store_rc = Rc::new(RefCell::new(store));
        let mut t = RdbStore::begin_transaction(Rc::clone(&store_rc))?;
        let mut bucket = ValuesBucket::new();
        bucket.insert("val".to_string(), ValueObject::String("rollback_test".to_string()));
        t.insert("test_rollback", &bucket, ConflictResolution::OnConflictIgnore)?;
        t.rollback()?;
        // After rollback, row should NOT be visible
        let store_ref = store_rc.borrow();
        let mut rs = store_ref.query_sql("SELECT * FROM test_rollback WHERE val = 'rollback_test'", &[])?;
        assert!(!rs.go_to_next_row()?, "row should not be found after rollback");
        Ok(())
    }
}
