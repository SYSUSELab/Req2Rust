//! RDB Types - Distributed RDB type definitions.
//!
//! Equivalent to `OHOS::DistributedRdb` types and `OHOS::NativeRdb` type aliases.

use std::collections::HashMap;
use std::fmt;
use crate::types::value_object::ValueObject;

// ============================================================================
// Column Types
// ============================================================================

/// Indicates the column type of a database column.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum ColumnType {
    Null = 0,
    Integer = 1,
    Float = 2,
    String = 3,
    Blob = 4,
    Asset = 5,
    Assets = 6,
    Float32Array = 7,
    BigInt = 8,
}

// ============================================================================
// Sync and Distributed Types
// ============================================================================

/// Synchronization mode between devices.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyncMode {
    Push,
    Pull,
    PullPush,
    TimeFirst = 4,
    NativeFirst,
    CloudFirst,
}

/// Options for sync operations.
#[derive(Debug, Clone)]
pub struct SyncOption {
    pub mode: SyncMode,
    pub is_block: bool,
}

impl Default for SyncOption {
    fn default() -> Self {
        SyncOption {
            mode: SyncMode::PullPush,
            is_block: false,
        }
    }
}

/// Distributed table type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum DistributedTableType {
    DistributedDevice = 0,
    DistributedCloud,
    DistributedSearch,
}

/// Subscribe mode for data change notifications.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SubscribeMode {
    Remote,
    Cloud,
    CloudDetail,
    Local,
    LocalShared,
    LocalDetail,
}

/// Subscription options.
#[derive(Debug, Clone)]
pub struct SubscribeOption {
    pub mode: SubscribeMode,
    pub event: String,
}

impl SubscribeOption {
    pub fn new(mode: SubscribeMode, event: impl Into<String>) -> Self {
        SubscribeOption {
            mode,
            event: event.into(),
        }
    }
}

// ============================================================================
// Progress and Sync Detail Types
// ============================================================================

/// Sync progress stages.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum Progress {
    SyncBegin = 0,
    SyncInProgress,
    SyncFinish,
}

/// Sync progress error codes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum ProgressCode {
    Success = 0,
    UnknownError,
    NetworkError,
    CloudDisabled,
    LockedByOthers,
    RecordLimitExceeded,
    NoSpaceForAsset,
    BlockedByNetworkStrategy,
}

/// Upload/download statistics.
#[derive(Debug, Clone, Default)]
pub struct Statistic {
    pub total: u32,
    pub success: u32,
    pub failed: u32,
    pub untreated: u32,
}

/// Per-table sync detail.
#[derive(Debug, Clone, Default)]
pub struct TableDetail {
    pub upload: Statistic,
    pub download: Statistic,
}

/// Detailed progress information for sync operations.
#[derive(Debug, Clone, Default)]
pub struct ProgressDetail {
    pub progress: i32,
    pub code: i32,
    pub details: HashMap<String, TableDetail>,
}

/// Map of table names to progress details.
pub type Details = HashMap<String, ProgressDetail>;

/// Brief sync results (table name -> status code).
pub type Briefs = HashMap<String, i32>;

/// Async callback for brief sync results.
pub type AsyncBrief = Box<dyn Fn(&Briefs) + Send + Sync>;

/// Async callback for detailed sync results.
pub type AsyncDetail = Box<dyn Fn(Details) + Send + Sync>;

/// Observer for detailed sync progress.
pub trait DetailProgressObserver: Send + Sync {
    fn progress_notification(&self, details: &Details);
}

// ============================================================================
// RDB Types
// ============================================================================

/// RDB status codes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RdbStatus {
    Ok,
    Error,
    NoMeta,
}

/// RDB distributed type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum RdbDistributedType {
    RdbDeviceCollaboration = 10,
}

/// Debug info for a database file.
#[derive(Debug, Clone, Default)]
pub struct RdbDebugInfo {
    pub inode: u64,
    pub old_inode: u64,
    pub size: i64,
    pub dev: u32,
    pub mode: u32,
    pub uid: u32,
    pub gid: u32,
    pub atime_sec: i64,
    pub atime_nsec: i64,
    pub mtime_sec: i64,
    pub mtime_nsec: i64,
    pub ctime_sec: i64,
    pub ctime_nsec: i64,
}

/// DFX diagnostic info.
#[derive(Debug, Clone, Default)]
pub struct RdbDfxInfo {
    pub last_open_time: String,
    pub cur_user_id: i32,
}

/// Syncer parameters for distributed RDB synchronization.
#[derive(Debug, Clone)]
pub struct RdbSyncerParam {
    pub bundle_name: String,
    pub hap_name: String,
    pub store_name: String,
    pub custom_dir: String,
    pub area: i32,
    pub level: i32,
    pub ha_mode: i32,
    pub distributed_type: i32,
    pub role_type: u32,
    pub is_encrypt: bool,
    pub is_auto_clean: bool,
    pub is_searchable: bool,
    pub password: Vec<u8>,
    pub debug_infos: HashMap<String, RdbDebugInfo>,
    pub token_ids: Vec<u32>,
    pub uids: Vec<i32>,
    pub user: String,
    pub permission_names: Vec<String>,
    pub async_download_asset: bool,
    pub enable_cloud: bool,
    pub sub_user: i32,
    pub dfx_info: RdbDfxInfo,
}

impl Default for RdbSyncerParam {
    fn default() -> Self {
        RdbSyncerParam {
            bundle_name: String::new(),
            hap_name: String::new(),
            store_name: String::new(),
            custom_dir: String::new(),
            area: 0,
            level: 0,
            ha_mode: 0,
            distributed_type: RdbDistributedType::RdbDeviceCollaboration as i32,
            role_type: 0,
            is_encrypt: false,
            is_auto_clean: true,
            is_searchable: false,
            password: Vec::new(),
            debug_infos: HashMap::new(),
            token_ids: Vec::new(),
            uids: Vec::new(),
            user: String::new(),
            permission_names: Vec::new(),
            async_download_asset: false,
            enable_cloud: true,
            sub_user: 0,
            dfx_info: RdbDfxInfo::default(),
        }
    }
}

impl Drop for RdbSyncerParam {
    fn drop(&mut self) {
        // Securely zero out the password
        self.password.fill(0);
    }
}

/// Notify configuration for data change notifications.
#[derive(Debug, Clone, Copy, Default)]
pub struct RdbNotifyConfig {
    pub delay: u32,
    pub is_full: bool,
}

/// Slava status for master/slave replication.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SlaveStatus {
    Undefined,
    Valid,
    Invalid,
    Restoring,
    Interrupted,
}

impl Default for SlaveStatus {
    fn default() -> Self {
        SlaveStatus::Undefined
    }
}

/// Exchange strategy for master/slave role swap.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExchangeStrategy {
    None,
    Exchange,
    Restore,
}

impl Default for ExchangeStrategy {
    fn default() -> Self {
        ExchangeStrategy::None
    }
}

// ============================================================================
// Predicate Types
// ============================================================================

/// Predicate operators for building where clauses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RdbPredicateOperator {
    EqualTo,
    NotEqualTo,
    And,
    Or,
    OrderBy,
    Limit,
    BeginGroup,
    EndGroup,
    In,
    NotIn,
    Contain,
    BeginWith,
    EndWith,
    IsNull,
    IsNotNull,
    Like,
    Glob,
    Between,
    NotBetween,
    GreaterThan,
    GreaterThanOrEqual,
    LessThan,
    LessThanOrEqual,
    Distinct,
    IndexedBy,
    NotContains,
    NotLike,
    AssetsOnly,
    NotGlob,
}

/// A single predicate operation.
#[derive(Debug, Clone)]
pub struct RdbPredicateOperation {
    pub operator: RdbPredicateOperator,
    pub field: String,
    pub values: Vec<String>,
}

/// Memoized predicates for IPC transfer.
#[derive(Debug, Clone, Default)]
pub struct PredicatesMemo {
    pub tables: Vec<String>,
    pub devices: Vec<String>,
    pub operations: Vec<RdbPredicateOperation>,
}

impl PredicatesMemo {
    pub fn add_operation(&mut self, op: RdbPredicateOperator, field: impl Into<String>, value: impl Into<String>) {
        self.operations.push(RdbPredicateOperation {
            operator: op,
            field: field.into(),
            values: vec![value.into()],
        });
    }

    pub fn add_operation_multi(
        &mut self,
        op: RdbPredicateOperator,
        field: impl Into<String>,
        values: Vec<String>,
    ) {
        self.operations.push(RdbPredicateOperation {
            operator: op,
            field: field.into(),
            values,
        });
    }
}

// ============================================================================
// Observer Types
// ============================================================================

/// Primary key type used by observers.
pub type PrimaryKey = ValueObject;

/// Type for change info reported by observers.
pub type ChangeInfo = HashMap<String, Vec<Vec<PrimaryKey>>>;

/// Trait for RDB store observers (data change notifications).
pub trait RdbStoreObserver: Send + Sync {
    /// Called when data changes on specific devices.
    fn on_change_devices(&self, devices: &[String]) {}
    /// Called with detailed change info.
    fn on_change_detailed(
        &self,
        origin: &Origin,
        primary_fields: &HashMap<String, String>,
        change_info: &ChangeInfo,
    ) {
        self.on_change_devices(&origin.id);
    }
    /// Called on any local change.
    fn on_change(&self) {}
}

/// Origin information for data changes.
#[derive(Debug, Clone, Default)]
pub struct Origin {
    pub origin_type: OriginType,
    pub data_type: DataType,
    pub id: Vec<String>,
    pub store: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(i32)]
pub enum OriginType {
    OriginLocal = 0,
    OriginNearby,
    OriginCloud,
    #[default]
    OriginAll,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(i32)]
pub enum DataType {
    #[default]
    BasicData = 0,
    AssetData,
}

// ============================================================================
// Statistic Types
// ============================================================================

/// RDB statistic event for reporting.
#[derive(Debug, Clone)]
pub struct RdbStatEvent {
    pub stat_type: u32,
    pub bundle_name: String,
    pub store_name: String,
    pub sub_type: u32,
    pub cost_time: u32,
}

impl Default for RdbStatEvent {
    fn default() -> Self {
        RdbStatEvent {
            stat_type: 0,
            bundle_name: String::new(),
            store_name: String::new(),
            sub_type: 0,
            cost_time: 0,
        }
    }
}

// ============================================================================
// Distributed Config Types
// ============================================================================

/// Reference between distributed tables.
#[derive(Debug, Clone, Default)]
pub struct Reference {
    pub source_table: String,
    pub target_table: String,
    pub ref_fields: HashMap<String, String>,
}

/// Configuration for distributed tables.
#[derive(Debug, Clone)]
pub struct DistributedConfig {
    pub auto_sync: bool,
    pub references: Vec<Reference>,
    pub is_rebuild: bool,
    pub async_download_asset: bool,
    pub enable_cloud: bool,
}

impl Default for DistributedConfig {
    fn default() -> Self {
        DistributedConfig {
            auto_sync: true,
            references: Vec::new(),
            is_rebuild: false,
            async_download_asset: false,
            enable_cloud: true,
        }
    }
}

// ============================================================================
// Date type
// ============================================================================

/// Date value used in modify time tracking.
#[derive(Debug, Clone, Copy, Default)]
pub struct Date {
    pub value: i64,
}

impl Date {
    pub fn new(value: i64) -> Self {
        Date { value }
    }
}

impl From<Date> for f64 {
    fn from(d: Date) -> f64 {
        d.value as f64
    }
}

// ============================================================================
// Knowledge Schema
// ============================================================================

/// Knowledge schema for semantic indexing.
#[derive(Debug, Clone, Default)]
pub struct RdbKnowledgeSchema {
    pub tables: Vec<String>,
}

// ============================================================================
// Cluster Algorithm Types
// ============================================================================

/// Parameters for clustering algorithm.
#[derive(Debug, Clone)]
pub struct ClusterAlgoParams {
    pub feature_dim: u16,
    pub old_features_num: u32,
    pub old_features: Vec<f32>,
    pub old_cluster_group_id: Vec<i32>,
    pub old_cluster_vec_num: Vec<i32>,
    pub new_features_num: u32,
    pub new_features: Vec<f32>,
    pub new_cluster_id_start: i32,
    pub custom_params: Option<Vec<u8>>,
    pub cluster_result: Vec<i32>,
}

/// Function type for cluster algorithm registration.
pub type ClusterAlgoFunc = Box<dyn Fn(&mut ClusterAlgoParams) -> i32 + Send + Sync>;

// ============================================================================
// Change Properties
// ============================================================================

/// Properties describing a data change event.
#[derive(Debug, Clone, Default)]
pub struct RdbChangeProperties {
    pub is_tracked_data_change: bool,
    pub is_p2p_sync_data_change: bool,
    pub is_knowledge_data_change: bool,
}

/// Data change event for notifiers.
#[derive(Debug, Clone, Default)]
pub struct RdbChangedData {
    pub table_data: HashMap<String, RdbChangeProperties>,
}

// ============================================================================
// Field Constants
// ============================================================================

/// Well-known field names used in the RDB system.
pub struct Field;

impl Field {
    pub const CURSOR_FIELD: &'static str = "#_cursor";
    pub const ORIGIN_FIELD: &'static str = "#_origin";
    pub const DELETED_FLAG_FIELD: &'static str = "#_deleted_flag";
    pub const DATA_STATUS_FIELD: &'static str = "#_data_status";
    pub const OWNER_FIELD: &'static str = "#_cloud_owner";
    pub const PRIVILEGE_FIELD: &'static str = "#_cloud_privilege";
    pub const SHARING_RESOURCE_FIELD: &'static str = "#_sharing_resource_field";
}

// ============================================================================
// Rebuilt Type
// ============================================================================

/// Status of database rebuild.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum RebuiltType {
    None = 0,
    Rebuilding,
    Rebuilt,
}

// ============================================================================
// SQL Observer Types
// ============================================================================

/// SQL execution statistics reported by the observer.
#[derive(Debug, Clone, Default)]
pub struct SqlExecutionInfo {
    pub sql: Vec<String>,
    pub total_time: i64,
    pub wait_time: i64,
    pub prepare_time: i64,
    pub execute_time: i64,
}

/// Observer for SQL execution statistics.
pub trait SqlObserver: Send + Sync {
    fn on_statistic(&self, info: &SqlExecutionInfo);
}

/// Error message reported by the SQL error observer.
#[derive(Debug, Clone, Default)]
pub struct ExceptionMessage {
    pub code: i32,
    pub message: String,
    pub sql: String,
}

/// Observer for SQL errors.
pub trait SqlErrorObserver: Send + Sync {
    fn on_error_log(&self, message: &ExceptionMessage);
}
