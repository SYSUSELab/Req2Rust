pub use crate::*;

// 处理分布式表设置、云同步、行锁定/解锁等操作。

use crate::types::*;
use crate::error::*;


// unit_id: unit.rust.distributed.distributed_type
// description: 定义分布式表类型，包含 Device 和 Cloud 两种变体，用于指定分布式表是跨设备同步还是云同步。
// requirements_refs: requirements://relational_store/files/interfaces_ndk_include_relational_store_h
// BEGIN GENERATED BODY unit.rust.distributed.distributed_type
/// 分布式表类型，指定分布式表是跨设备同步还是云同步。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DistributedType {
    /// 跨设备同步。
    Device,
    /// 云同步。
    Cloud,
}

impl From<i32> for DistributedType {
    fn from(value: i32) -> Self {
        match value {
            0 => DistributedType::Device,
            1 => DistributedType::Cloud,
            _ => DistributedType::Device, // 默认返回 Device
        }
    }
}

impl From<DistributedType> for i32 {
    fn from(kind: DistributedType) -> Self {
        match kind {
            DistributedType::Device => 0,
            DistributedType::Cloud => 1,
        }
    }
}
// END GENERATED BODY unit.rust.distributed.distributed_type

// unit_id: unit.rust.distributed.sync_mode
// description: 定义同步模式：Push（推送本地数据到远程）、Pull（从远程拉取数据）、PushPull（双向同步）。
// requirements_refs: requirements://relational_store/files/interfaces_ndk_include_relational_store_h
// BEGIN GENERATED BODY unit.rust.distributed.sync_mode
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum SyncMode {
    Push = 0,
    Pull = 1,
    PushPull = 2,
    /// Cloud sync mode: time first.
    TimeFirst = 4,
    /// Cloud sync mode: cloud first.
    CloudFirst = 5,
}

impl From<SyncMode> for i32 {
    fn from(mode: SyncMode) -> i32 {
        mode as i32
    }
}

impl From<i32> for SyncMode {
    fn from(value: i32) -> Self {
        match value {
            0 => SyncMode::Push,
            1 => SyncMode::Pull,
            2 => SyncMode::PushPull,
            4 => SyncMode::TimeFirst,
            5 => SyncMode::CloudFirst,
            _ => SyncMode::Push,
        }
    }
}
// END GENERATED BODY unit.rust.distributed.sync_mode

// unit_id: unit.rust.distributed.sync_types
// description: 定义同步操作所需的选项、结果、进度详情以及云同步输入类型，供 sync 和 cloud_sync 方法使用。
// BEGIN GENERATED BODY unit.rust.distributed.sync_types
#[derive(Debug, Clone)]
pub struct SyncOption {
    pub mode: SyncMode,
    pub is_block: bool,
}

impl SyncOption {
    pub fn new(mode: SyncMode) -> Self {
        SyncOption {
            mode,
            is_block: false,
        }
    }
}

#[derive(Debug, Clone)]
pub struct TableSyncStats {
    pub inserted: i64,
    pub updated: i64,
    pub deleted: i64,
}

#[derive(Debug, Clone)]
pub struct SyncResult {
    pub success: bool,
    pub table_stats: std::collections::HashMap<String, TableSyncStats>,
}

#[derive(Debug, Clone)]
pub struct ProgressDetails {
    pub progress: i32,
    pub additional_info: String,
}

impl ProgressDetails {
    pub const SYNC_FINISH: i32 = 100;
}

#[derive(Debug, Clone)]
pub enum CloudSyncInput {
    Tables(Vec<String>),
    Predicates(crate::predicates::Predicates),
}
// END GENERATED BODY unit.rust.distributed.sync_types

// unit_id: unit.rust.distributed.tables
// description: 实现分布式表配置方法：`set_distributed_tables` 用于标记参与同步的表（支持 Device/Cloud 类型和 auto_sync 选项），`obtain_distributed_table_name` 根据设备标识和本地表名查询远程表名。覆盖 store 关闭、参数无效（空表名、非法字符）等失败路径，返回 `Result` 包含错误码。
// requirements_refs: requirements://relational_store/files/interfaces_ndk_include_relational_store_h, requirements://relational_store/files/interfaces_inner_api_rdb_include_rdb_types_h
// BEGIN GENERATED BODY unit.rust.distributed.tables
impl crate::RdbStore {
    pub fn set_distributed_tables(&self, tables: &[String], distributed_type: Option<distributed::DistributedType>, auto_sync: Option<bool>) -> crate::error::Result<()> {
        if self.is_closed {
            return Err(crate::error::Error::new(crate::error::OH_Rdb_ErrCode::AlreadyClosed, "store is closed"));
        }
        let distributed_type = distributed_type.unwrap_or(DistributedType::Device);
        let auto_sync = auto_sync.unwrap_or(false);
        if !tables.is_empty() {
            for table in tables {
                crate::sql_utils::check_table_name(table)
                    .map_err(|_| crate::error::Error::param_error("invalid table name"))?;
            }
        }
        self.inner.set_distributed_tables(tables, distributed_type, auto_sync)?;
        Ok(())
    }

    pub fn obtain_distributed_table_name(&self, device: &str, local_table: &str) -> crate::error::Result<String> {
        if self.is_closed {
            return Err(crate::error::Error::new(crate::error::OH_Rdb_ErrCode::AlreadyClosed, "store is closed"));
        }
        if device.is_empty() || local_table.is_empty() {
            return Err(crate::error::Error::param_error("device or local_table is empty"));
        }
        let remote_name = self.inner.get_remote_table_name(device, local_table)?;
        if remote_name.is_empty() {
            return Err(Error::new(OH_Rdb_ErrCode::InternalError, "remote table name is empty"));
        }
        Ok(remote_name)
    }
}
// END GENERATED BODY unit.rust.distributed.tables

// unit_id: unit.rust.distributed.sync
// description: 实现设备间同步（`sync`）和云同步（`cloud_sync`）方法。支持通过 `SyncOption` 指定同步模式（Push/Pull/PushPull），通过 `Predicates` 过滤数据，并通过回调接收结果或进度。启动非阻塞，立即返回结果码；若启动失败，错误通过回调或返回值报告。覆盖 store 关闭、分布式表未配置、参数无效、后端启动失败等错误。
// requirements_refs: requirements://relational_store/files/interfaces_ndk_include_relational_store_h, requirements://relational_store/files/interfaces_inner_api_rdb_include_rdb_types_h
// BEGIN GENERATED BODY unit.rust.distributed.sync
impl RdbStore {
    pub fn sync(&self, option: &SyncOption, predicates: &Predicates, callback: Box<dyn FnOnce(SyncResult) + Send + 'static>) -> crate::error::Result<()> {
        if self.is_closed {
            return Err(crate::error::Error::new(crate::error::OH_Rdb_ErrCode::AlreadyClosed, "RdbStore is closed"));
        }
        if !matches!(option.mode, SyncMode::Push | SyncMode::Pull | SyncMode::PushPull) {
            return Err(crate::error::Error::param_error("sync mode must be Push, Pull, or PushPull"));
        }
        match self.inner.start_sync(option, predicates, callback) {
            Ok(()) => Ok(()),
            Err(e) => {
                eprintln!("start_sync failed: {:?}", e);
                Err(e)
            }
        }
    }

    pub fn cloud_sync(&self, mode: SyncMode, input: CloudSyncInput, progress_callback: Box<dyn Fn(ProgressDetails) + Send + 'static>, completion_callback: Option<Box<dyn FnOnce(SyncResult) + Send>>) -> crate::error::Result<()> {
        if self.is_closed {
            return Err(crate::error::Error::new(crate::error::OH_Rdb_ErrCode::AlreadyClosed, "RdbStore is closed"));
        }
        // Validate that mode is a valid cloud sync mode (TimeFirst or CloudFirst).
        if !matches!(mode, SyncMode::TimeFirst | SyncMode::CloudFirst) {
            return Err(crate::error::Error::param_error("invalid cloud sync mode"));
        }
        match &input {
            CloudSyncInput::Predicates(pred) if !self.is_system_app => {
                return Err(crate::error::Error::new(crate::error::OH_Rdb_ErrCode::NotSupported, "only system app can use predicates for cloud sync"));
            },
            _ => {}
        }
        let option = SyncOption { mode, is_block: false };
        self.inner.cloud_sync(&option, input, Some(progress_callback), completion_callback)
    }
}
// END GENERATED BODY unit.rust.distributed.sync

// unit_id: unit.rust.distributed.lock
// description: 实现分布式行锁定/解锁（`lock_row`/`unlock_row`）、查询锁定行（`query_locked_row`）和清理脏数据（`clean_dirty_data`）。锁定操作使用 `Predicates` 指定行，后端维护锁定状态；查询锁定行通过扩展谓词条件获取 `ResultSet`；清理脏数据可指定游标或全量清理。所有方法需 store 打开，参数非法或后端失败时返回对应错误。
// requirements_refs: requirements://relational_store/files/interfaces_ndk_include_relational_store_h, requirements://relational_store/files/interfaces_inner_api_rdb_include_rdb_types_h
// BEGIN GENERATED BODY unit.rust.distributed.lock
impl RdbStore {
    const LOCKED: i32 = 2;
    const LOCK_CHANGED: i32 = 3;

    pub fn lock_row(&self, predicates: &Predicates) -> crate::error::Result<()> {
        if self.is_closed {
            return Err(crate::error::Error::new(
                crate::error::OH_Rdb_ErrCode::AlreadyClosed,
                "store is closed",
            ));
        }
        if predicates.table.is_empty() {
            return Err(crate::error::Error::param_error("predicates must specify a table",
            ));
        }
            self.inner.modify_lock_status(predicates, true)?;
        Ok(())
    }

    pub fn unlock_row(&self, predicates: &Predicates) -> crate::error::Result<()> {
        if self.is_closed {
            return Err(crate::error::Error::new(
                crate::error::OH_Rdb_ErrCode::AlreadyClosed,
                "store is closed",
            ));
        }
        if predicates.table.is_empty() {
            return Err(crate::error::Error::param_error("predicates must specify a table",
            ));
        }
            self.inner.modify_lock_status(predicates, false)?;
        Ok(())
    }

    pub fn query_locked_row(
        &self,
        predicates: &Predicates,
        columns: Option<&[String]>,
    ) -> crate::error::Result<Box<dyn crate::result_set::ResultSet>> {
        if self.is_closed {
            return Err(crate::error::Error::new(
                crate::error::OH_Rdb_ErrCode::AlreadyClosed,
                "store is closed",
            ));
        }
        if predicates.table.is_empty() {
            return Err(crate::error::Error::param_error("predicates must specify a table",
            ));
        }

        let mut modified = predicates.clone();
        modified.begin_wrap()?;
        modified.equal_to("#_status", crate::types::ValueObject::Int(Self::LOCKED as i64))?;
        modified.or();
        modified.equal_to("#_status", crate::types::ValueObject::Int(Self::LOCK_CHANGED as i64))?;
        modified.end_wrap();

        let col_strs: Vec<&str> = columns
            .map(|v| v.iter().map(String::as_str).collect())
            .unwrap_or_default();
        self.query(&modified, &col_strs)
    }

    pub fn clean_dirty_data(&self, table: &str, cursor: Option<u64>) -> crate::error::Result<()> {
        if self.is_closed {
            return Err(crate::error::Error::new(
                crate::error::OH_Rdb_ErrCode::AlreadyClosed,
                "store is closed",
            ));
        }
        crate::sql_utils::check_table_name(table).map_err(|e| {
            crate::error::Error::param_error(format!("invalid table name: {}", e),
            )
        })?;


        let cursor_val = cursor.unwrap_or(u64::MAX);
        self.inner.clean_dirty_data(table, cursor_val)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::predicates::Predicates;

    #[test]
    fn test_query_locked_row_predicates() {
        let mut pred = Predicates::new("test_table");
        pred.begin_wrap().unwrap();
        pred.equal_to("#_status", crate::types::ValueObject::Int(2)).unwrap();
        pred.or();
        pred.equal_to("#_status", crate::types::ValueObject::Int(3)).unwrap();
        pred.end_wrap();
        assert_eq!(pred.get_where_clause(), "( #_status = ? OR #_status = ? )");
        assert_eq!(pred.get_bind_args().len(), 2);
    }
}
// END GENERATED BODY unit.rust.distributed.lock
