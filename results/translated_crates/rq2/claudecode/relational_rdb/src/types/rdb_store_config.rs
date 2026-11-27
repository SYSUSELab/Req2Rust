//! RdbStoreConfig - Database configuration manager.
//!
//! Equivalent to `OHOS::NativeRdb::RdbStoreConfig`.

use std::collections::HashMap;
use std::fmt;
use std::sync::Mutex;

use crate::types::rdb_types::{
    ClusterAlgoFunc, RdbDebugInfo, RdbDistributedType, RdbDfxInfo,
};

// ============================================================================
// Enums
// ============================================================================

/// Integrity check mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IntegrityCheck {
    None,
    Quick,
    Full,
}

/// Storage mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StorageMode {
    ModeMemory = 101,
    ModeDisk,
}

/// Journal mode for SQLite WAL/journal configuration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JournalMode {
    ModeDelete,
    ModeTruncate,
    ModePersist,
    ModeMemory,
    ModeWal,
    ModeOff,
}

impl JournalMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            JournalMode::ModeDelete => "DELETE",
            JournalMode::ModeTruncate => "TRUNCATE",
            JournalMode::ModePersist => "PERSIST",
            JournalMode::ModeMemory => "MEMORY",
            JournalMode::ModeWal => "WAL",
            JournalMode::ModeOff => "OFF",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_uppercase().as_str() {
            "DELETE" => Some(JournalMode::ModeDelete),
            "TRUNCATE" => Some(JournalMode::ModeTruncate),
            "PERSIST" => Some(JournalMode::ModePersist),
            "MEMORY" => Some(JournalMode::ModeMemory),
            "WAL" => Some(JournalMode::ModeWal),
            "OFF" => Some(JournalMode::ModeOff),
            _ => None,
        }
    }

    pub fn is_wal(&self) -> bool {
        matches!(self, JournalMode::ModeWal)
    }
}

/// Synchronization mode for SQLite.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyncMode {
    ModeOff,
    ModeNormal,
    ModeFull,
    ModeExtra,
}

impl SyncMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            SyncMode::ModeOff => "OFF",
            SyncMode::ModeNormal => "NORMAL",
            SyncMode::ModeFull => "FULL",
            SyncMode::ModeExtra => "EXTRA",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_uppercase().as_str() {
            "OFF" => Some(SyncMode::ModeOff),
            "NORMAL" => Some(SyncMode::ModeNormal),
            "FULL" => Some(SyncMode::ModeFull),
            "EXTRA" => Some(SyncMode::ModeExtra),
            _ => None,
        }
    }
}

/// Database file type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DatabaseFileType {
    Normal,
    Backup,
    Corrupt,
}

impl DatabaseFileType {
    pub fn as_str(&self) -> &'static str {
        match self {
            DatabaseFileType::Normal => "",
            DatabaseFileType::Backup => "backup",
            DatabaseFileType::Corrupt => "corrupt",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "" | "normal" => Some(DatabaseFileType::Normal),
            "backup" => Some(DatabaseFileType::Backup),
            "corrupt" => Some(DatabaseFileType::Corrupt),
            _ => None,
        }
    }
}

/// Security level.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[repr(i32)]
pub enum SecurityLevel {
    S1 = 1,
    S2,
    S3,
    S4,
    Last,
}

/// High availability mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum HaMode {
    Single = 0,
    MainReplica,
    ManualTrigger,
}

/// User role type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum RoleType {
    Owner = 0,
    Visitor,
    VisitorWrite,
}

/// Database backend type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum DbType {
    DbSqlite = 0,
    DbVector,
    DbButt,
}

/// HMAC algorithm.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum HmacAlgo {
    Sha1 = 0,
    Sha256,
    Sha512,
}

/// KDF algorithm.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum KdfAlgo {
    KdfSha1 = 0,
    KdfSha256,
    KdfSha512,
}

/// Encryption algorithm.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum EncryptAlgo {
    Aes256Gcm = 0,
    Aes256Cbc,
}

/// Tokenizer type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum Tokenizer {
    NoneTokenizer = 0,
    IcuTokenizer,
    CustomTokenizer,
}

/// Register type for observer hooks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum RegisterType {
    StoreObserver = 0,
    ClientObserver,
}

/// Scalar function type definition.
pub type ScalarFunction = std::sync::Arc<dyn Fn(&[String]) -> String + Send + Sync>;

/// Information about a registered scalar function.
#[derive(Clone)]
pub struct ScalarFunctionInfo {
    pub function: std::sync::Arc<dyn Fn(&[String]) -> String + Send + Sync>,
    pub argc: i32,
}

impl fmt::Debug for ScalarFunctionInfo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ScalarFunctionInfo").field("argc", &self.argc).finish()
    }
}

impl ScalarFunctionInfo {
    pub fn new(function: ScalarFunction, argc: i32) -> Self {
        ScalarFunctionInfo { function, argc }
    }
}

/// Promise info for permission management.
#[derive(Debug, Clone, Default)]
pub struct PromiseInfo {
    pub user: String,
    pub token_ids: Vec<u32>,
    pub uids: Vec<i32>,
    pub permission_names: Vec<String>,
}

/// Register info bitfield for tracking observer registration.
#[derive(Debug, Clone)]
pub struct RegisterInfo {
    info: std::sync::Arc<std::sync::atomic::AtomicU8>,
}

impl RegisterInfo {
    pub fn new() -> Self {
        RegisterInfo {
            info: std::sync::Arc::new(std::sync::atomic::AtomicU8::new(0)),
        }
    }

    pub fn get(&self, reg_type: RegisterType) -> bool {
        let bit = reg_type as u8 % 8;
        (1u8 << bit) & self.info.load(std::sync::atomic::Ordering::Acquire) != 0
    }

    pub fn set(&self, reg_type: RegisterType, state: bool) {
        let bit = reg_type as u8 % 8;
        let mask = 1u8 << bit;
        if state {
            self.info.fetch_or(mask, std::sync::atomic::Ordering::Release);
        } else {
            self.info.fetch_and(!mask, std::sync::atomic::Ordering::Release);
        }
    }
}

impl Default for RegisterInfo {
    fn default() -> Self {
        RegisterInfo::new()
    }
}

// ============================================================================
// CryptoParam
// ============================================================================

/// Database crypto parameters.
#[derive(Debug, Clone)]
pub struct CryptoParam {
    pub iter_num: i32,
    pub encrypt_algo: EncryptAlgo,
    pub hmac_algo: HmacAlgo,
    pub kdf_algo: KdfAlgo,
    pub crypto_page_size: u32,
    pub encrypt_key: Vec<u8>,
}

impl Default for CryptoParam {
    fn default() -> Self {
        CryptoParam {
            iter_num: 0,
            encrypt_algo: EncryptAlgo::Aes256Gcm,
            hmac_algo: HmacAlgo::Sha256,
            kdf_algo: KdfAlgo::KdfSha256,
            crypto_page_size: RdbStoreConfig::DB_DEFAULT_CRYPTO_PAGE_SIZE,
            encrypt_key: Vec::new(),
        }
    }
}

impl CryptoParam {
    pub fn is_valid(&self) -> bool {
        // Crypto page size must be valid and non-zero
        self.crypto_page_size > 0
            && (self.crypto_page_size & RdbStoreConfig::DB_INVALID_CRYPTO_PAGE_SIZE_MASK) == 0
    }

    pub fn equal(&self, other: &CryptoParam) -> bool {
        let base_equal = self.encrypt_algo == other.encrypt_algo
            && self.hmac_algo == other.hmac_algo
            && self.kdf_algo == other.kdf_algo
            && self.crypto_page_size == other.crypto_page_size;
        if other.iter_num == 0 {
            base_equal
        } else {
            base_equal && self.iter_num == other.iter_num
        }
    }
}

// ============================================================================
// RdbStoreConfig
// ============================================================================

/// Manages relational database configurations.
#[derive(Clone)]
pub struct RdbStoreConfig {
    // Basic config
    read_only: bool,
    is_encrypt: bool,
    is_create_necessary: bool,
    is_searchable: bool,
    auto_check: bool,
    is_auto_clean: bool,
    is_vector: bool,
    auto_rekey: bool,
    custom_encrypt_param: bool,
    enable_semantic_index: bool,
    journal_size: i32,
    page_size: i32,
    read_con_size: i32,
    area: i32,
    write_timeout: i32,
    read_timeout: i32,
    db_type: DbType,
    ha_mode: HaMode,
    security_level: SecurityLevel,
    role: RoleType,
    tokenizer: Tokenizer,
    distributed_type: RdbDistributedType,
    storage_mode: StorageMode,
    check_type: IntegrityCheck,
    crypto_param: CryptoParam,
    name: String,
    path: String,
    journal_mode: JournalMode,
    sync_mode: SyncMode,
    database_file_type: DatabaseFileType,
    promise_info: PromiseInfo,
    wal_limit_size: i64,
    checkpoint_size: i64,
    start_checkpoint_size: i64,
    clear_memory_size: i32,
    collator_locales: String,
    bundle_name: String,
    module_name: String,
    visitor_dir: String,
    data_group_id: String,
    custom_dir: String,
    new_encrypt_key: Vec<u8>,
    custom_scalar_functions: HashMap<String, ScalarFunctionInfo>,
    plugin_libs: Vec<String>,
    allow_rebuilt: bool,
    sub_user: i32,
    register_info: RegisterInfo,
    // Internal mutex for encrypt key access
    encrypt_key_mutex: std::sync::Arc<Mutex<()>>,
}

impl RdbStoreConfig {
    // Constants
    pub const DB_PAGE_SIZE: i32 = 4096;
    pub const DB_JOURNAL_SIZE: i32 = 1024 * 1024;
    pub const DB_DEFAULT_JOURNAL_MODE: &'static str = "WAL";
    pub const DB_DEFAULT_ENCRYPT_ALGO: EncryptAlgo = EncryptAlgo::Aes256Gcm;
    pub const DB_DEFAULT_CRYPTO_PAGE_SIZE: u32 = 1024;
    pub const DB_INVALID_CRYPTO_PAGE_SIZE_MASK: u32 = 0xFFFE03FF;
    pub const MAX_TIMEOUT: i32 = 300;
    pub const MIN_TIMEOUT: i32 = 1;

    /// Creates a new RdbStoreConfig.
    pub fn new(
        path: impl Into<String>,
        storage_mode: StorageMode,
        read_only: bool,
        encrypt_key: Option<Vec<u8>>,
        journal_mode: impl Into<String>,
        sync_mode: impl Into<String>,
        database_file_type: impl Into<String>,
        security_level: SecurityLevel,
        is_create_necessary: bool,
        auto_check: bool,
        journal_size: i32,
        page_size: i32,
    ) -> Self {
        let path: String = path.into();
        let name = Self::extract_name(&path);
        let journal_str: String = journal_mode.into();
        let sync_str: String = sync_mode.into();
        let file_type_str: String = database_file_type.into();

        let journal = JournalMode::from_str(&journal_str).unwrap_or(JournalMode::ModeWal);
        let sync = if sync_str.is_empty() {
            SyncMode::ModeFull
        } else {
            SyncMode::from_str(&sync_str).unwrap_or(SyncMode::ModeFull)
        };
        let file_type = if file_type_str.is_empty() {
            DatabaseFileType::Normal
        } else {
            DatabaseFileType::from_str(&file_type_str).unwrap_or(DatabaseFileType::Normal)
        };

        let is_encrypt = encrypt_key.as_ref().map_or(false, |k| !k.is_empty());

        let mut config = RdbStoreConfig {
            read_only,
            is_encrypt,
            is_create_necessary,
            is_searchable: false,
            auto_check,
            is_auto_clean: true,
            is_vector: false,
            auto_rekey: false,
            custom_encrypt_param: false,
            enable_semantic_index: false,
            journal_size,
            page_size,
            read_con_size: 4,
            area: 0,
            write_timeout: 2,
            read_timeout: 1,
            db_type: DbType::DbSqlite,
            ha_mode: HaMode::Single,
            security_level,
            role: RoleType::Owner,
            tokenizer: Tokenizer::NoneTokenizer,
            distributed_type: RdbDistributedType::RdbDeviceCollaboration,
            storage_mode,
            check_type: IntegrityCheck::None,
            crypto_param: CryptoParam {
                encrypt_key: encrypt_key.unwrap_or_default(),
                ..Default::default()
            },
            name,
            path,
            journal_mode: journal,
            sync_mode: sync,
            database_file_type: file_type,
            promise_info: PromiseInfo::default(),
            wal_limit_size: -1,
            checkpoint_size: -1,
            start_checkpoint_size: -1,
            clear_memory_size: -1,
            collator_locales: String::new(),
            bundle_name: String::new(),
            module_name: String::new(),
            visitor_dir: String::new(),
            data_group_id: String::new(),
            custom_dir: String::new(),
            new_encrypt_key: Vec::new(),
            custom_scalar_functions: HashMap::new(),
            plugin_libs: Vec::new(),
            allow_rebuilt: false,
            sub_user: 0,
            register_info: RegisterInfo::new(),
            encrypt_key_mutex: std::sync::Arc::new(Mutex::new(())),
        };

        config
    }

    /// Creates config with minimal parameters (defaults for most fields).
    pub fn simple(path: impl Into<String>) -> Self {
        RdbStoreConfig::new(
            path,
            StorageMode::ModeDisk,
            false,
            None,
            RdbStoreConfig::DB_DEFAULT_JOURNAL_MODE,
            "",
            "",
            SecurityLevel::Last,
            true,
            false,
            RdbStoreConfig::DB_JOURNAL_SIZE,
            RdbStoreConfig::DB_PAGE_SIZE,
        )
    }

    // --- Getters ---

    pub fn get_name(&self) -> &str {
        &self.name
    }

    pub fn get_path(&self) -> &str {
        &self.path
    }

    pub fn get_storage_mode(&self) -> StorageMode {
        self.storage_mode
    }

    pub fn get_journal_mode(&self) -> JournalMode {
        self.journal_mode
    }

    pub fn get_journal_mode_str(&self) -> &'static str {
        self.journal_mode.as_str()
    }

    pub fn get_sync_mode(&self) -> SyncMode {
        self.sync_mode
    }

    pub fn get_sync_mode_str(&self) -> &'static str {
        self.sync_mode.as_str()
    }

    pub fn is_read_only(&self) -> bool {
        self.read_only
    }

    pub fn is_memory_rdb(&self) -> bool {
        matches!(self.storage_mode, StorageMode::ModeMemory)
    }

    pub fn get_database_file_type(&self) -> DatabaseFileType {
        self.database_file_type
    }

    pub fn get_security_level(&self) -> SecurityLevel {
        self.security_level
    }

    pub fn is_encrypt(&self) -> bool {
        self.is_encrypt
    }

    pub fn is_create_necessary(&self) -> bool {
        self.is_create_necessary
    }

    pub fn is_searchable(&self) -> bool {
        self.is_searchable
    }

    pub fn is_auto_check(&self) -> bool {
        self.auto_check
    }

    pub fn get_journal_size(&self) -> i32 {
        self.journal_size
    }

    pub fn get_page_size(&self) -> i32 {
        self.page_size
    }

    pub fn get_encrypt_algo(&self) -> EncryptAlgo {
        self.crypto_param.encrypt_algo
    }

    pub fn get_read_con_size(&self) -> i32 {
        self.read_con_size
    }

    pub fn get_write_time(&self) -> i32 {
        self.write_timeout
    }

    pub fn get_read_time(&self) -> i32 {
        self.read_timeout
    }

    pub fn get_encrypt_key(&self) -> Vec<u8> {
        let _guard = self.encrypt_key_mutex.lock().unwrap();
        self.crypto_param.encrypt_key.clone()
    }

    pub fn get_new_encrypt_key(&self) -> Vec<u8> {
        let _guard = self.encrypt_key_mutex.lock().unwrap();
        self.new_encrypt_key.clone()
    }

    pub fn get_bundle_name(&self) -> &str {
        &self.bundle_name
    }

    pub fn get_module_name(&self) -> &str {
        &self.module_name
    }

    pub fn get_distributed_type(&self) -> RdbDistributedType {
        self.distributed_type
    }

    pub fn get_area(&self) -> i32 {
        self.area
    }

    pub fn get_tokenizer(&self) -> Tokenizer {
        self.tokenizer
    }

    pub fn get_scalar_functions(&self) -> &HashMap<String, ScalarFunctionInfo> {
        &self.custom_scalar_functions
    }

    pub fn get_data_group_id(&self) -> &str {
        &self.data_group_id
    }

    pub fn get_auto_clean(&self) -> bool {
        self.is_auto_clean
    }

    pub fn is_custom_encrypt_param(&self) -> bool {
        self.custom_encrypt_param
    }

    pub fn is_vector(&self) -> bool {
        self.is_vector
    }

    pub fn get_custom_dir(&self) -> &str {
        &self.custom_dir
    }

    pub fn get_visitor_dir(&self) -> &str {
        &self.visitor_dir
    }

    pub fn get_role_type(&self) -> RoleType {
        self.role
    }

    pub fn get_allow_rebuild(&self) -> bool {
        self.allow_rebuilt
    }

    pub fn get_db_type(&self) -> DbType {
        self.db_type
    }

    pub fn get_integrity_check(&self) -> IntegrityCheck {
        self.check_type
    }

    pub fn get_plugin_libs(&self) -> &[String] {
        &self.plugin_libs
    }

    pub fn get_iter(&self) -> i32 {
        self.crypto_param.iter_num
    }

    pub fn get_promise_info(&self) -> &PromiseInfo {
        &self.promise_info
    }

    pub fn get_checkpoint_size(&self) -> i64 {
        self.checkpoint_size
    }

    pub fn get_start_checkpoint_size(&self) -> i64 {
        self.start_checkpoint_size
    }

    pub fn get_wal_limit_size(&self) -> i64 {
        self.wal_limit_size
    }

    pub fn get_clear_memory_size(&self) -> i32 {
        self.clear_memory_size
    }

    pub fn get_collator_locales(&self) -> String {
        self.collator_locales.clone()
    }

    pub fn get_ha_mode(&self) -> HaMode {
        self.ha_mode
    }

    pub fn get_sub_user(&self) -> i32 {
        self.sub_user
    }

    pub fn get_crypto_param(&self) -> &CryptoParam {
        &self.crypto_param
    }

    pub fn get_enable_semantic_index(&self) -> bool {
        self.enable_semantic_index
    }

    // --- Setters ---

    pub fn set_name(&mut self, name: String) {
        self.name = name;
    }

    pub fn set_path(&mut self, path: String) {
        self.path = path;
    }

    pub fn set_read_only(&mut self, read_only: bool) {
        self.read_only = read_only;
    }

    pub fn set_storage_mode(&mut self, mode: StorageMode) {
        self.storage_mode = mode;
    }

    pub fn set_journal_mode_enum(&mut self, mode: JournalMode) {
        self.journal_mode = mode;
    }

    pub fn set_journal_mode(&mut self, mode: impl Into<String>) {
        if let Some(jm) = JournalMode::from_str(&mode.into()) {
            self.journal_mode = jm;
        }
    }

    pub fn set_database_file_type(&mut self, file_type: DatabaseFileType) {
        self.database_file_type = file_type;
    }

    pub fn set_security_level(&mut self, level: SecurityLevel) {
        self.security_level = level;
    }

    pub fn set_create_necessary(&mut self, necessary: bool) {
        self.is_create_necessary = necessary;
    }

    pub fn set_encrypt_status(&mut self, status: bool) {
        self.is_encrypt = status;
    }

    pub fn set_bundle_name(&mut self, name: String) -> i32 {
        self.bundle_name = name;
        0
    }

    pub fn set_distributed_type(&mut self, dist_type: RdbDistributedType) -> i32 {
        self.distributed_type = dist_type;
        0
    }

    pub fn set_module_name(&mut self, name: String) {
        self.module_name = name;
    }

    pub fn set_area(&mut self, area: i32) {
        self.area = area;
    }

    pub fn set_searchable(&mut self, searchable: bool) {
        self.is_searchable = searchable;
    }

    pub fn set_auto_check(&mut self, auto_check: bool) {
        self.auto_check = auto_check;
    }

    pub fn set_journal_size(&mut self, size: i32) {
        self.journal_size = size;
    }

    pub fn set_page_size(&mut self, size: i32) {
        self.page_size = size;
    }

    pub fn set_encrypt_algo(&mut self, algo: EncryptAlgo) {
        self.crypto_param.encrypt_algo = algo;
    }

    pub fn set_read_con_size(&mut self, size: i32) {
        self.read_con_size = size;
    }

    pub fn set_write_time(&mut self, timeout: i32) {
        self.write_timeout = timeout.clamp(Self::MIN_TIMEOUT, Self::MAX_TIMEOUT);
    }

    pub fn set_read_time(&mut self, timeout: i32) {
        self.read_timeout = timeout.clamp(Self::MIN_TIMEOUT, Self::MAX_TIMEOUT);
    }

    pub fn set_encrypt_key(&mut self, key: Vec<u8>) {
        self.crypto_param.encrypt_key = key;
    }

    pub fn set_scalar_function(
        &mut self,
        function_name: &str,
        argc: i32,
        function: ScalarFunction,
    ) {
        self.custom_scalar_functions
            .insert(function_name.to_string(), ScalarFunctionInfo::new(function, argc));
    }

    pub fn set_data_group_id(&mut self, id: String) {
        self.data_group_id = id;
    }

    pub fn set_auto_clean(&mut self, clean: bool) {
        self.is_auto_clean = clean;
    }

    pub fn set_is_vector(&mut self, is_vector: bool) {
        self.is_vector = is_vector;
    }

    pub fn set_custom_dir(&mut self, dir: String) {
        self.custom_dir = dir;
    }

    pub fn set_visitor_dir(&mut self, dir: String) {
        self.visitor_dir = dir;
    }

    pub fn set_role_type(&mut self, role: RoleType) {
        self.role = role;
    }

    pub fn set_allow_rebuild(&mut self, allow: bool) {
        self.allow_rebuilt = allow;
    }

    pub fn set_db_type(&mut self, db_type: DbType) {
        self.db_type = db_type;
    }

    pub fn set_integrity_check(&mut self, check: IntegrityCheck) {
        self.check_type = check;
    }

    pub fn set_plugin_libs(&mut self, libs: Vec<String>) {
        self.plugin_libs = libs;
    }

    pub fn set_iter(&mut self, iter: i32) {
        self.crypto_param.iter_num = iter;
    }

    pub fn set_promise_info(&mut self, info: PromiseInfo) {
        self.promise_info = info;
    }

    pub fn set_wal_limit_size(&mut self, size: i64) {
        self.wal_limit_size = size;
    }

    pub fn set_clear_memory_size(&mut self, size: i32) {
        self.clear_memory_size = size;
    }

    pub fn set_collator_locales(&mut self, locales: String) {
        self.collator_locales = locales;
    }

    pub fn set_ha_mode(&mut self, mode: HaMode) {
        self.ha_mode = mode;
    }

    pub fn set_sub_user(&mut self, sub_user: i32) {
        self.sub_user = sub_user;
    }

    pub fn set_crypto_param(&mut self, param: CryptoParam) {
        self.crypto_param = param;
    }

    pub fn set_tokenizer(&mut self, tokenizer: Tokenizer) {
        self.tokenizer = tokenizer;
    }

    pub fn set_encrypt_key_inner(&mut self, key: Vec<u8>) {
        let _guard = self.encrypt_key_mutex.lock().unwrap();
        self.crypto_param.encrypt_key = key;
    }

    pub fn enable_rekey(&mut self, enable: bool) {
        self.auto_rekey = enable;
    }

    pub fn set_enable_semantic_index(&mut self, enable: bool) {
        self.enable_semantic_index = enable;
    }

    pub fn set_register_info(&mut self, reg_type: RegisterType, state: bool) {
        self.register_info.set(reg_type, state);
    }

    pub fn get_register_info(&self, reg_type: RegisterType) -> bool {
        self.register_info.get(reg_type)
    }

    // --- Helpers ---

    fn extract_name(path: &str) -> String {
        let name = std::path::Path::new(path)
            .file_stem()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| "unknown".to_string());
        name
    }

    /// Checks whether two configs are equal for deduplication purposes.
    pub fn config_equals(&self, other: &RdbStoreConfig) -> bool {
        if self.custom_scalar_functions.len() != other.custom_scalar_functions.len() {
            return false;
        }

        let mut keys1: Vec<_> = self.custom_scalar_functions.keys().collect();
        let mut keys2: Vec<_> = other.custom_scalar_functions.keys().collect();
        keys1.sort();
        keys2.sort();
        if keys1 != keys2 {
            return false;
        }

        if self.storage_mode != other.storage_mode
            || self.journal_mode != other.journal_mode
            || self.sync_mode != other.sync_mode
            || self.database_file_type != other.database_file_type
            || self.journal_size != other.journal_size
            || self.page_size != other.page_size
            || self.db_type != other.db_type
            || self.custom_dir != other.custom_dir
            || self.plugin_libs != other.plugin_libs
            || self.ha_mode != other.ha_mode
        {
            return false;
        }

        match self.storage_mode {
            StorageMode::ModeMemory => self.name == other.name,
            _ => self.path == other.path && self.security_level == other.security_level,
        }
    }

    /// Returns a debug string representation.
    pub fn to_debug_string(&self) -> String {
        format!(
            "RdbStoreConfig {{ name: {}, path: {}, storage: {:?}, readonly: {}, encrypt: {}, journal: {:?} }}",
            self.name, self.path, self.storage_mode, self.read_only, self.is_encrypt, self.journal_mode
        )
    }
}

impl fmt::Debug for RdbStoreConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RdbStoreConfig")
            .field("name", &self.name)
            .field("path", &self.path)
            .field("read_only", &self.read_only)
            .field("storage_mode", &self.storage_mode)
            .field("journal_mode", &self.journal_mode)
            .field("db_type", &self.db_type)
            .field("ha_mode", &self.ha_mode)
            .field("is_encrypt", &self.is_encrypt)
            .field("security_level", &self.security_level)
            .finish()
    }
}
