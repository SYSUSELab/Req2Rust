pub use crate::*;

// 封装数据库配置和验证逻辑。


// unit_id: unit.rust.config.security_level
// description: 定义数据库安全等级枚举，对应原始 C 枚举 `SecurityLevel`。变体 S1 到 S4 表示四个安全级别（S4 为最高安全，通常需要加密）。用于 RdbStoreConfig 中指示数据库加密和访问控制强度。
// requirements_refs: requirements://relational_store/files/interfaces_inner_api_rdb_include_rdb_store_config_h
// BEGIN GENERATED BODY unit.rust.config.security_level
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum SecurityLevel {
    S1 = 1,
    S2 = 2,
    S3 = 3,
    S4 = 4,
}

impl SecurityLevel {
    pub fn from_u32(value: u32) -> crate::error::Result<Self> {
        match value {
            1 => Ok(SecurityLevel::S1),
            2 => Ok(SecurityLevel::S2),
            3 => Ok(SecurityLevel::S3),
            4 => Ok(SecurityLevel::S4),
            _ => Err(crate::error::Error::param_error("invalid security level")),
        }
    }
}
// END GENERATED BODY unit.rust.config.security_level

// unit_id: unit.rust.config.journal_mode
// description: 数据库日志模式枚举，对应 SQLite 日志模式。变体：Delete (默认回滚日志)、Truncate、Persist、Memory、Wal (预写日志)、Off (无日志)。用于 RdbStoreConfig 配置数据库的日志行为。
// requirements_refs: requirements://relational_store/files/interfaces_inner_api_rdb_include_rdb_store_config_h
// BEGIN GENERATED BODY unit.rust.config.journal_mode
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JournalMode {
    Delete,
    Truncate,
    Persist,
    Memory,
    Wal,
    Off,
}
// END GENERATED BODY unit.rust.config.journal_mode

// unit_id: unit.rust.config.storage_mode
// description: 存储模式枚举，分为磁盘存储 (Disk) 和内存存储 (Memory)。内存模式数据库在进程结束时丢失数据。
// requirements_refs: requirements://relational_store/files/interfaces_inner_api_rdb_include_rdb_store_config_h
// BEGIN GENERATED BODY unit.rust.config.storage_mode
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StorageMode {
    Disk,
    Memory,
}
// END GENERATED BODY unit.rust.config.storage_mode

// unit_id: unit.rust.config.db_type
// description: 数据库类型枚举，支持 SQLite 和 Cayley (向量数据库)。配置时指定底层数据库引擎。
// requirements_refs: requirements://relational_store/files/interfaces_inner_api_rdb_include_rdb_store_config_h
// BEGIN GENERATED BODY unit.rust.config.db_type
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DbType {
    Sqlite,
    Cayley,
    Vector,
}
// END GENERATED BODY unit.rust.config.db_type

// unit_id: unit.rust.config.tokenizer
// description: 全文搜索分词器枚举。变体：None (不分词)、Icu (使用 ICU 分词)、Custom (自定义分词)。Custom 需要额外提供 custom_dir。
// requirements_refs: requirements://relational_store/files/interfaces_inner_api_rdb_include_rdb_store_config_h
// BEGIN GENERATED BODY unit.rust.config.tokenizer
/// 全文搜索分词器枚举。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tokenizer {
    /// 不分词
    None,
    /// 使用 ICU 分词
    Icu,
    /// 自定义分词，需要额外提供 custom_dir
    Custom,
}
// END GENERATED BODY unit.rust.config.tokenizer

impl Tokenizer {
    /// Returns whether this tokenizer is considered supported by the built-in
    /// static allowlist. This may be replaced by a backend probe via
    /// `DatabaseBackend::is_tokenizer_supported()` once the OHOS
    /// `RdbHelper::IsSupportedTokenizer()` binding is connected.
    pub fn is_supported(&self) -> bool {
        match self {
            Tokenizer::None => true,
            Tokenizer::Icu => true,
            Tokenizer::Custom => false,
        }
    }
}

// unit_id: unit.rust.config.ha_mode
// description: 高可用模式枚举：Single (单实例) 和 Double (双实例，通常用于主备)。
// requirements_refs: requirements://relational_store/files/interfaces_inner_api_rdb_include_rdb_store_config_h
// BEGIN GENERATED BODY unit.rust.config.ha_mode
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HaMode {
    Single,
    Double,
}
// END GENERATED BODY unit.rust.config.ha_mode

// unit_id: unit.rust.config.encryption_algo
// description: 加密算法枚举，支持 AES-256-GCM 和 AES-256-CBC。用于 CryptoParam 中指定数据库加密算法。
// requirements_refs: requirements://relational_store/files/interfaces_ndk_include_oh_rdb_crypto_param_h
// BEGIN GENERATED BODY unit.rust.config.encryption_algo
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EncryptionAlgo {
    Aes256Gcm,
    Aes256Cbc,
}
// END GENERATED BODY unit.rust.config.encryption_algo

// unit_id: unit.rust.config.hmac_algo
// description: HMAC 算法枚举，支持 SHA-1、SHA-256、SHA-512。用于加密参数中的消息认证。
// requirements_refs: requirements://relational_store/files/interfaces_ndk_include_oh_rdb_crypto_param_h
// BEGIN GENERATED BODY unit.rust.config.hmac_algo
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HmacAlgo {
    Sha1,
    Sha256,
    Sha512,
}
// END GENERATED BODY unit.rust.config.hmac_algo

// unit_id: unit.rust.config.kdf_algo
// description: 密钥派生函数算法枚举，支持 SHA-1、SHA-256、SHA-512。用于从密码派生加密密钥。
// requirements_refs: requirements://relational_store/files/interfaces_ndk_include_oh_rdb_crypto_param_h
// BEGIN GENERATED BODY unit.rust.config.kdf_algo
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KdfAlgo {
    Sha1,
    Sha256,
    Sha512,
}
// END GENERATED BODY unit.rust.config.kdf_algo

// unit_id: unit.rust.config.crypto_param
// description: 加密参数结构体，包含加密密钥、迭代次数、加密算法、HMAC 算法、KDF 算法和加密页大小。用于 RdbStoreConfig 中指定数据库加密细节。
// requirements_refs: requirements://relational_store/files/interfaces_ndk_include_oh_rdb_crypto_param_h
// BEGIN GENERATED BODY unit.rust.config.crypto_param
#[derive(Debug, Clone)]
pub struct CryptoParam {
    pub encryption_key: Vec<u8>,
    pub iteration: i64,
    pub encryption_algo: crate::EncryptionAlgo,
    pub hmac_algo: crate::HmacAlgo,
    pub kdf_algo: crate::KdfAlgo,
    pub crypto_page_size: u32,
}
// END GENERATED BODY unit.rust.config.crypto_param

// unit_id: unit.rust.config.impl_crypto_param
// description: 实现 CryptoParam 的构造与有效性检查。`new` 创建加密参数实例；`is_valid` 根据业务规则判断参数是否可用于加密数据库：加密密钥不能为空，迭代次数大于 0，加密页大小为正整数。无效参数返回 false，调用方据此拒绝配置。
// requirements_refs: requirements://relational_store/files/interfaces_ndk_include_oh_rdb_crypto_param_h
// BEGIN GENERATED BODY unit.rust.config.impl_crypto_param
impl CryptoParam {
    pub fn new(key: Vec<u8>, iteration: i64, algo: EncryptionAlgo, hmac: HmacAlgo, kdf: KdfAlgo, page_size: u32) -> Self {
        Self {
            encryption_key: key,
            iteration,
            encryption_algo: algo,
            hmac_algo: hmac,
            kdf_algo: kdf,
            crypto_page_size: page_size,
        }
    }

    pub fn is_valid(&self) -> bool {
        if self.encryption_key.is_empty() {
            return false;
        }
        if self.iteration <= 0 {
            return false;
        }
        if self.crypto_page_size == 0 {
            return false;
        }
        true
    }
}
// END GENERATED BODY unit.rust.config.impl_crypto_param

// unit_id: unit.rust.config.rdb_store_config
// description: 数据库配置结构体，封装创建或打开数据库所需的全部参数。字段保持私有，通过构造器和 setter 方法配置，最终通过 `validate` 验证组合有效性。对应原生 `RdbStoreConfig` 结构。
// requirements_refs: requirements://relational_store/files/interfaces_inner_api_rdb_include_rdb_store_config_h
// BEGIN GENERATED BODY unit.rust.config.rdb_store_config
#[derive(Debug)]
pub struct RdbStoreConfig {
    pub name: String,
    pub path: Option<String>,
    pub security_level: SecurityLevel,
    pub encrypt_key: Vec<u8>,
    pub journal_mode: JournalMode,
    pub storage_mode: StorageMode,
    pub read_only: bool,
    pub db_type: DbType,
    pub tokenizer: Tokenizer,
    pub custom_dir: String,
    pub data_group_id: String,
    pub ha_mode: HaMode,
    pub plugin_libs: Vec<String>,
    pub visitor_dir: String,
    pub crypto_param: CryptoParam,
    pub allow_rebuild: bool,
    pub create_necessary: bool,
    pub is_searchable: bool,
    pub persist: bool,
    pub auto_clean_dirty_data: bool,
    pub enable_semantic_index: bool,
    pub read_con_size: i32,
    pub clear_memory_size: i32,
    pub is_system_app: bool,
    pub base_dir: String,
    pub root_dir: String,
    pub context: Option<crate::param_parsing::ContextParams>,
}
// description: 实现 RdbStoreConfig 的构建器模式，包括构造器、多个链式 setter 和最终验证方法。`new` 接收必要参数（name 和 security_level）创建最小有效配置，setter 用于修改可选参数并返回 `&mut Self` 以支持链式调用，`validate` 执行完整参数验证并返回 `Result<(), Error>`。验证覆盖：非空 name、自定义分词器与自定义目录一致性、非持久化与只读冲突、加密参数有效性、数值范围等。
// calls: unit.rust.config.impl_crypto_param
// requirements_refs: requirements://relational_store/files/interfaces_inner_api_rdb_include_rdb_store_config_h
// BEGIN GENERATED BODY unit.rust.config.impl_rdb_store_config
impl RdbStoreConfig {
    pub fn new(name: &str, security_level: SecurityLevel) -> Self {
        RdbStoreConfig {
            path: None,
            name: name.to_string(),
            encrypt_key: Vec::new(),
            security_level,
            journal_mode: JournalMode::Wal,
            storage_mode: StorageMode::Disk,
            read_only: false,
            db_type: DbType::Sqlite,
            tokenizer: Tokenizer::None,
            custom_dir: String::new(),
            data_group_id: String::new(),
            ha_mode: HaMode::Single,
            plugin_libs: Vec::new(),
            visitor_dir: String::new(),
            crypto_param: CryptoParam {
                encryption_key: vec![],
                iteration: 0,
                encryption_algo: EncryptionAlgo::Aes256Gcm,
                hmac_algo: HmacAlgo::Sha256,
                kdf_algo: KdfAlgo::Sha256,
                crypto_page_size: 1024,
            },
            allow_rebuild: false,
            create_necessary: false,
            is_searchable: false,
            persist: true,
            auto_clean_dirty_data: true,
            enable_semantic_index: false,
            read_con_size: 0,
            clear_memory_size: 0,
            is_system_app: false,
            base_dir: String::new(),
            root_dir: String::new(),
            context: None,
        }
    }

    pub fn set_encrypt_key(&mut self, key: &[u8]) -> &mut Self {
        self.encrypt_key = key.to_vec();
        self.crypto_param.encryption_key = key.to_vec();
        self
    }

    pub fn set_custom_dir(&mut self, dir: &str) -> &mut Self {
        self.custom_dir = dir.to_string();
        self
    }

    pub fn set_db_type(&mut self, db_type: DbType) -> &mut Self {
        self.db_type = db_type;
        self
    }

    pub fn set_tokenizer(&mut self, tokenizer: Tokenizer) -> &mut Self {
        self.tokenizer = tokenizer;
        self
    }

    pub fn set_journal_mode(&mut self, mode: JournalMode) -> &mut Self {
        self.journal_mode = mode;
        self
    }

    pub fn set_storage_mode(&mut self, mode: StorageMode) -> &mut Self {
        self.storage_mode = mode;
        self
    }

    pub fn set_read_only(&mut self, read_only: bool) -> &mut Self {
        self.read_only = read_only;
        self
    }

    pub fn set_allow_rebuild(&mut self, allow_rebuild: bool) -> &mut Self {
        self.allow_rebuild = allow_rebuild;
        self
    }

    pub fn set_create_necessary(&mut self, create_necessary: bool) -> &mut Self {
        self.create_necessary = create_necessary;
        self
    }

    pub fn set_is_searchable(&mut self, is_searchable: bool) -> &mut Self {
        self.is_searchable = is_searchable;
        self
    }

    pub fn set_persist(&mut self, persist: bool) -> &mut Self {
        self.persist = persist;
        self
    }

    pub fn set_auto_clean_dirty_data(&mut self, auto_clean_dirty_data: bool) -> &mut Self {
        self.auto_clean_dirty_data = auto_clean_dirty_data;
        self
    }

    pub fn set_enable_semantic_index(&mut self, enable_semantic_index: bool) -> &mut Self {
        self.enable_semantic_index = enable_semantic_index;
        self
    }

    pub fn set_read_con_size(&mut self, size: i32) -> &mut Self {
        self.read_con_size = size;
        self
    }

    pub fn set_clear_memory_size(&mut self, size: i32) -> &mut Self {
        self.clear_memory_size = size;
        self
    }

    pub fn set_plugin_libs(&mut self, libs: Vec<String>) -> &mut Self {
        self.plugin_libs = libs;
        self
    }

    pub fn set_visitor_dir(&mut self, dir: &str) -> &mut Self {
        self.visitor_dir = dir.to_string();
        self
    }

    pub fn set_data_group_id(&mut self, id: &str) -> &mut Self {
        self.data_group_id = id.to_string();
        self
    }

    pub fn set_root_dir(&mut self, dir: &str) -> &mut Self {
        self.root_dir = dir.to_string();
        self
    }

    pub fn set_ha_mode(&mut self, mode: HaMode) -> &mut Self {
        self.ha_mode = mode;
        self
    }

    pub fn validate(&self) -> crate::error::Result<()> {
        if self.name.is_empty() {
            return Err(crate::error::Error::param_error("name cannot be empty"));
        }
        if let Some(ctx) = &self.context {
            // context presence may affect validation, but we don't mutate here.
            // The caller should have called apply_context earlier.
            let _ = ctx;
        }
        crate::param_parsing::validate_security_level(self.security_level)?;
        if self.tokenizer == Tokenizer::Custom && self.custom_dir.is_empty() {
            return Err(crate::error::Error::param_error("custom_dir required for custom tokenizer"));
        }
        if !self.persist && !self.custom_dir.is_empty() {
            return Err(crate::error::Error::new(
                crate::error::OH_Rdb_ErrCode::NotSupported,
                "custom_dir not allowed for non-persistent database",
            ));
        }
        // NOTE: C++ NAPI layer does not check for read_only with a custom base_dir;
        // this configuration is passed to the backend without error. Removed check
        // to align with C++ behavior. The persist/rootDir check (above) remains.

        if self.read_only && self.storage_mode == StorageMode::Memory {
            return Err(crate::error::Error::param_error("read_only not supported for in-memory database"));
        }
        
        // NOTE: C++ NAPI layer does not validate encryption key length;
        // enforcement is left to the native backend. Removed max length check
        // to match C++ behavior.
        if !self.encrypt_key.is_empty() {
            if !self.crypto_param.is_valid() {
                return Err(crate::error::Error::param_error("invalid crypto parameters"));
            }
        }
        if self.read_con_size < 0 {
            return Err(crate::error::Error::param_error("negative read_con_size"));
        }
        if self.clear_memory_size < 0 {
            return Err(crate::error::Error::param_error("negative clear_memory_size"));
        }
        Ok(())
    }
}
// END GENERATED BODY unit.rust.config.impl_rdb_store_config
