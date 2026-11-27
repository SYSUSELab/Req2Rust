pub use crate::*;

// 管理数据变更、同步进度等观察者的注册、通知和注销。

use crate::error::*;
use std::sync::Arc;


// unit_id: unit.rust.observers.types
// description: 定义观察者回调中使用的共享数据类型和订阅模式枚举。
// requirements_refs: requirements://relational_store/files/frameworks_js_napi_relationalstore_include_napi_rdb_store_observer_h
// BEGIN GENERATED BODY unit.rust.observers.types
pub mod types {
    use crate::ValueObject;
    use std::sync::Arc;

    #[derive(Debug, Clone, PartialEq, Eq, Hash)]
    pub enum SubscribeMode {
        Remote,
        Local,
        CloudDetail,
        LocalDetail,
        SyncProgress,
        Statistics,
        PerfStat,
        Log,
    }

    #[derive(Debug, Clone, PartialEq)]
    pub struct Origin {
        pub source_store_name: String,
        pub device_id: String,
    }

    #[derive(Debug, Clone, PartialEq)]
    pub struct PrimaryFields {
        pub table_name: String,
        pub primary_key_values: Vec<ValueObject>,
    }

    #[derive(Debug, Clone, PartialEq)]
    pub enum ChangeType {
        Insert,
        Update,
        Delete,
    }

    #[derive(Debug, Clone, PartialEq)]
    pub struct ChangeInfo {
        pub change_type: ChangeType,
        pub changed_data: Option<Vec<ValueObject>>,
        pub affected_rows: i32,
    }

    #[derive(Debug, Clone, PartialEq)]
    pub struct ProgressDetails {
        pub progress: f64,
        pub synced_rows: i64,
        pub total_rows: i64,
    }

    #[derive(Debug, Clone, PartialEq)]
    pub struct SqlExecutionInfo {
        pub execution_time: f64,
        pub execution_count: i64,
        pub total_time: f64,
        pub avg_time: f64,
        pub max_time: f64,
        pub min_time: f64,
    }

    pub enum Observer {
        DataChange(Arc<dyn super::DataObserver>),
        DataChangeDetail(Arc<dyn super::DataObserver>),
        SyncProgress(Arc<dyn super::DataObserver>),
        Statistic(Arc<dyn super::DataObserver>),
        PerfStat(Arc<dyn super::DataObserver>),
        Log(Arc<dyn super::DataObserver>),
    }

    impl std::fmt::Debug for Observer {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            match self {
                Observer::DataChange(_) => f.debug_tuple("DataChange").field(&"..").finish(),
                Observer::DataChangeDetail(_) => f.debug_tuple("DataChangeDetail").field(&"..").finish(),
                Observer::SyncProgress(_) => f.debug_tuple("SyncProgress").field(&"..").finish(),
                Observer::Statistic(_) => f.debug_tuple("Statistic").field(&"..").finish(),
                Observer::PerfStat(_) => f.debug_tuple("PerfStat").field(&"..").finish(),
                Observer::Log(_) => f.debug_tuple("Log").field(&"..").finish(),
            }
        }
    }
}
// END GENERATED BODY unit.rust.observers.types

// unit_id: unit.rust.observers.data_observer
// description: 定义 DataObserver trait，用于接收数据变更通知、同步进度和统计信息。每个方法提供默认空实现，允许观察者仅覆盖感兴趣的方法。
// requirements_refs: requirements://relational_store/files/frameworks_js_napi_relationalstore_include_napi_rdb_store_observer_h
// BEGIN GENERATED BODY unit.rust.observers.data_observer
pub trait DataObserver: Send + Sync {
    fn observer_id(&self) -> u64;
    fn on_data_change(&self, devices: &[String]) {}
    fn on_data_change_detail(&self, origin: &crate::Origin, fields: &crate::PrimaryFields, change_info: &crate::ChangeInfo) {}
    fn on_sync_progress(&self, details: &crate::ProgressDetails) {}
    fn on_statistic(&self, info: &crate::SqlExecutionInfo) {}
    fn on_perf_stat(&self, _info: &crate::SqlExecutionInfo) {}
    fn on_log(&self, _error_code: i32, _error_msg: &str) {}
}
// END GENERATED BODY unit.rust.observers.data_observer

// unit_id: unit.rust.observers.sync_observer
// description: 定义 SyncObserver trait，专门用于自动同步进度通知。
// 现在已弃用，改用 DataObserver::on_sync_progress 方法。
// BEGIN GENERATED BODY unit.rust.observers.sync_observer
pub trait SyncObserver: Send + Sync {
    fn on_sync_progress(&self, details: &crate::ProgressDetails) {}
}
// END GENERATED BODY unit.rust.observers.sync_observer

// unit_id: unit.rust.observers.observer_manager
// description: 实现 ObserverManager 结构体，负责存储和管理各类观察者列表，提供统一的注册、注销和通知方法。内部按事件类型维护独立的观察者列表，支持去重和批量清理。
// requirements_refs: requirements://relational_store/files/frameworks_js_napi_relationalstore_include_napi_rdb_store_observer_h
// BEGIN GENERATED BODY unit.rust.observers.observer_manager
pub struct ObserverManager {
    data_observers: Vec<Arc<dyn DataObserver>>,
    local_data_observers: Vec<Arc<dyn DataObserver>>,
    data_detail_observers: Vec<Arc<dyn DataObserver>>,
    sync_observers: Vec<Arc<dyn DataObserver>>,
    statistics_observers: Vec<Arc<dyn DataObserver>>,
    perf_stat_observers: Vec<Arc<dyn DataObserver>>,
    log_observers: Vec<Arc<dyn DataObserver>>,
}

impl ObserverManager {
    pub fn new() -> Self {
        ObserverManager {
            data_observers: Vec::new(),
            local_data_observers: Vec::new(),
            data_detail_observers: Vec::new(),
            sync_observers: Vec::new(),
            statistics_observers: Vec::new(),
            perf_stat_observers: Vec::new(),
            log_observers: Vec::new(),
        }
    }

    pub fn register(&mut self, mode: types::SubscribeMode, obs: types::Observer) -> std::result::Result<(), crate::error::OH_Rdb_ErrCode> {
        // Helper to check duplicate by wrapping the inner Arc.
        fn contains_observer(list: &Vec<Arc<dyn DataObserver>>, obs: &Arc<dyn DataObserver>) -> bool {
            let id = obs.observer_id();
            list.iter().any(|existing| existing.observer_id() == id)
        }

        match &obs {
            types::Observer::DataChange(obs_arc) => {
                match mode {
                    types::SubscribeMode::Remote => {
                        if contains_observer(&self.data_observers, obs_arc) || contains_observer(&self.local_data_observers, obs_arc) {
                            return Ok(());
                        }
                        self.data_observers.push(obs_arc.clone());
                    }
                    types::SubscribeMode::Local => {
                        if contains_observer(&self.local_data_observers, obs_arc) || contains_observer(&self.data_observers, obs_arc) {
                            return Ok(());
                        }
                        self.local_data_observers.push(obs_arc.clone());
                    }
                    _ => return Err(crate::error::OH_Rdb_ErrCode::InvalidArgs),
                }
            }
            types::Observer::DataChangeDetail(obs_arc) => {
                if !matches!(mode, types::SubscribeMode::LocalDetail | types::SubscribeMode::CloudDetail) {
                    return Err(crate::error::OH_Rdb_ErrCode::InvalidArgs);
                }
                if contains_observer(&self.data_detail_observers, obs_arc) {
                    return Ok(());
                }
                self.data_detail_observers.push(obs_arc.clone());
            }
            types::Observer::SyncProgress(obs_arc) => {
                if !matches!(mode, types::SubscribeMode::SyncProgress) {
                    return Err(crate::error::OH_Rdb_ErrCode::InvalidArgs);
                }
                if contains_observer(&self.sync_observers, obs_arc) {
                    return Ok(());
                }
                self.sync_observers.push(obs_arc.clone());
            }
            types::Observer::Statistic(obs_arc) => {
                if !matches!(mode, types::SubscribeMode::Statistics) {
                    return Err(crate::error::OH_Rdb_ErrCode::InvalidArgs);
                }
                if contains_observer(&self.statistics_observers, obs_arc) {
                    return Ok(());
                }
                self.statistics_observers.push(obs_arc.clone());
            }
            types::Observer::PerfStat(obs_arc) => {
                if !matches!(mode, types::SubscribeMode::PerfStat) {
                    return Err(crate::error::OH_Rdb_ErrCode::InvalidArgs);
                }
                if contains_observer(&self.perf_stat_observers, obs_arc) {
                    return Ok(());
                }
                self.perf_stat_observers.push(obs_arc.clone());
            }
            types::Observer::Log(obs_arc) => {
                if !matches!(mode, types::SubscribeMode::Log) {
                    return Err(crate::error::OH_Rdb_ErrCode::InvalidArgs);
                }
                if contains_observer(&self.log_observers, obs_arc) {
                    return Ok(());
                }
                self.log_observers.push(obs_arc.clone());
            }
        }
        Ok(())
    }

    pub fn unregister(&mut self, mode: types::SubscribeMode, obs: Option<&Arc<dyn DataObserver>>) -> std::result::Result<(), crate::error::OH_Rdb_ErrCode> {
        // Helper to remove observers based on identity or pointer equality.
        fn remove_observers(list: &mut Vec<Arc<dyn DataObserver>>, obs: Option<&Arc<dyn DataObserver>>) {
            match obs {
                Some(obs_arc) => {
                    let id = obs_arc.observer_id();
                    list.retain(|existing| existing.observer_id() != id);
                }
                None => {
                    list.clear();
                }
            }
        }

        match mode {
            types::SubscribeMode::Remote => {
                remove_observers(&mut self.data_observers, obs);
            }
            types::SubscribeMode::Local => {
                remove_observers(&mut self.local_data_observers, obs);
            }
            types::SubscribeMode::LocalDetail | types::SubscribeMode::CloudDetail => {
                remove_observers(&mut self.data_detail_observers, obs);
            }
            types::SubscribeMode::SyncProgress => {
                remove_observers(&mut self.sync_observers, obs);
            }
            types::SubscribeMode::Statistics => {
                remove_observers(&mut self.statistics_observers, obs);
            }
            types::SubscribeMode::PerfStat => {
                remove_observers(&mut self.perf_stat_observers, obs);
            }
            types::SubscribeMode::Log => {
                remove_observers(&mut self.log_observers, obs);
            }
        }
        Ok(())
    }



    pub fn unregister_all(&mut self) {
        self.data_observers.clear();
        self.local_data_observers.clear();
        self.data_detail_observers.clear();
        self.sync_observers.clear();
        self.statistics_observers.clear();
        self.perf_stat_observers.clear();
        self.log_observers.clear();
    }

    pub fn notify_data_change(&self, devices: &[String]) {
        for observer in &self.data_observers {
            let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                observer.on_data_change(devices);
            }));
        }
        for observer in &self.local_data_observers {
            let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                observer.on_data_change(devices);
            }));
        }
    }

    pub fn notify_data_change_detail(&self, origin: &types::Origin, fields: &types::PrimaryFields, info: &types::ChangeInfo) {
        for observer in &self.data_detail_observers {
            let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                observer.on_data_change_detail(origin, fields, info);
            }));
        }
    }

    /// Notify registered sync progress observers. This is the integration point for external
    /// native callers (e.g., OHOS distributed sync infrastructure) to deliver sync progress events.
    /// See RdbStore::notify_sync_progress_from_native.
    pub fn notify_sync_progress(&self, details: &types::ProgressDetails) {
        for observer in &self.sync_observers {
            let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                observer.on_sync_progress(details);
            }));
        }
    }

    /// Notify registered statistic observers. This is the integration point for external
    /// native callers to deliver SQL execution statistics.
    /// See RdbStore::notify_statistic_from_native.
    pub fn notify_statistic(&self, info: &types::SqlExecutionInfo) {
        for observer in &self.statistics_observers {
            let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                observer.on_statistic(info);
            }));
        }
    }

    /// Notify registered perf stat observers. This is the integration point for external
    /// native callers to deliver performance statistics.
    /// See RdbStore::notify_perf_stat_from_native.
    pub fn notify_perf_stat(&self, info: &types::SqlExecutionInfo) {
        for observer in &self.perf_stat_observers {
            let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                observer.on_perf_stat(info);
            }));
        }
    }

    /// Notify registered log observers. This is the integration point for external
    /// native callers to deliver SQLite error logs.
    /// See RdbStore::notify_log_from_native.
    pub fn notify_log(&self, error_code: i32, error_msg: &str) {
        for observer in &self.log_observers {
            let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                observer.on_log(error_code, error_msg);
            }));
        }
    }
}

impl Drop for ObserverManager {
    fn drop(&mut self) {
        self.data_observers.clear();
        self.local_data_observers.clear();
        self.data_detail_observers.clear();
        self.sync_observers.clear();
        self.statistics_observers.clear();
        self.perf_stat_observers.clear();
        self.log_observers.clear();
    }
}
// END GENERATED BODY unit.rust.observers.observer_manager
