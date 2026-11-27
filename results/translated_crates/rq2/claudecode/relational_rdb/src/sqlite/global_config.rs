//! SQLite Global Configuration - PRAGMA constants and global configuration.
//!
//! Equivalent to `OHOS::NativeRdb::SqliteGlobalConfig`.

/// Global SQLite configuration values.
pub struct SqliteGlobalConfig;

impl SqliteGlobalConfig {
    /// Default page size: 4K
    pub const PAGE_SIZE: i32 = 4096;
    /// Default journal file size: 1M
    pub const JOURNAL_SIZE: i32 = 1024 * 1024;
    /// Maximum WAL file size: 2GB
    pub const WAL_SIZE_LIMIT: i64 = 2i64 * 1024 * 1024 * 1024;
    /// WAL auto-checkpoint threshold (pages)
    pub const WAL_AUTO_CHECKPOINT: i32 = 1000;
    /// Default cache size (pages)
    pub const CACHE_SIZE: i32 = -2000; // negative = KB
    /// Default synchronous mode
    pub const SYNCHRONOUS: &str = "FULL";
    /// Default journal mode
    pub const JOURNAL_MODE: &str = "WAL";
    /// Default busy timeout (ms)
    pub const BUSY_TIMEOUT: i32 = 2000;
    /// SQLite version string
    pub const SQLITE_VERSION: &str = "3.39.2";

    // Encryption algorithm description strings
    /// AES-256-GCM description
    pub const ENCRYPT_ALGO_AES_256_GCM: &str = "aes-256-gcm";
    /// AES-256-CBC description
    pub const ENCRYPT_ALGO_AES_256_CBC: &str = "aes-256-cbc";

    // HMAC algorithm description strings
    pub const HMAC_ALGO_SHA1: &str = "sha1";
    pub const HMAC_ALGO_SHA256: &str = "sha256";
    pub const HMAC_ALGO_SHA512: &str = "sha512";

    // KDF algorithm description strings
    pub const KDF_ALGO_SHA1: &str = "pbkdf2-hmac-sha1";
    pub const KDF_ALGO_SHA256: &str = "pbkdf2-hmac-sha256";
    pub const KDF_ALGO_SHA512: &str = "pbkdf2-hmac-sha512";

    // Cipher page sizes
    pub const CIPHER_PAGE_SIZE_1024: u32 = 1024;
    pub const CIPHER_PAGE_SIZE_4096: u32 = 4096;

    /// PRAGMA key string for database encryption
    pub const PRAGMA_KEY: &str = "key";
    /// PRAGMA rekey string for database encryption rekey
    pub const PRAGMA_REKEY: &str = "rekey";
    /// PRAGMA cipher string
    pub const PRAGMA_CIPHER: &str = "cipher";
    /// PRAGMA cipher_page_size
    pub const PRAGMA_CIPHER_PAGE_SIZE: &str = "cipher_page_size";
    /// PRAGMA kdf_iter
    pub const PRAGMA_KDF_ITER: &str = "kdf_iter";
    /// PRAGMA hmac_algorithm
    pub const PRAGMA_HMAC_ALGORITHM: &str = "hmac_algorithm";
    /// PRAGMA kdf_algorithm
    pub const PRAGMA_KDF_ALGORITHM: &str = "kdf_algorithm";

    /// Returns the encryption algorithm description string.
    pub fn encrypt_algo_description(algo: i32) -> &'static str {
        match algo {
            0 => Self::ENCRYPT_ALGO_AES_256_GCM,
            1 => Self::ENCRYPT_ALGO_AES_256_CBC,
            _ => "unknown",
        }
    }

    /// Returns the HMAC algorithm description string.
    pub fn hmac_algo_description(algo: i32) -> &'static str {
        match algo {
            0 => Self::HMAC_ALGO_SHA1,
            1 => Self::HMAC_ALGO_SHA256,
            2 => Self::HMAC_ALGO_SHA512,
            _ => "unknown",
        }
    }

    /// Returns the KDF algorithm description string.
    pub fn kdf_algo_description(algo: i32) -> &'static str {
        match algo {
            0 => Self::KDF_ALGO_SHA1,
            1 => Self::KDF_ALGO_SHA256,
            2 => Self::KDF_ALGO_SHA512,
            _ => "unknown",
        }
    }
}
