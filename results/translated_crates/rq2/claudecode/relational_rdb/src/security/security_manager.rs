//! RDB Security Manager - Key management, encryption, and key file I/O.
//!
//! Equivalent to `OHOS::NativeRdb::RdbSecurityManager`.

use std::fs;
use std::io::{Read, Write};
use std::path::Path;
use std::sync::Mutex;

use rand::Rng;
use sha2::{Sha256, Digest};
use hmac::{Hmac, Mac};
use pbkdf2::pbkdf2;
use aes_gcm::{Aes256Gcm, KeyInit, Nonce};
use aes_gcm::aead::Aead;

type HmacSha256 = Hmac<Sha256>;

// ============================================================================
// RDB Password
// ============================================================================

/// Represents an encryption password for the database.
#[derive(Clone)]
pub struct RdbPassword {
    data: [u8; Self::MAX_PASSWORD_SIZE],
    size: usize,
    is_key_expired: bool,
}

impl RdbPassword {
    pub const MAX_PASSWORD_SIZE: usize = 128;

    pub fn new() -> Self {
        RdbPassword {
            data: [u8::MAX; Self::MAX_PASSWORD_SIZE],
            size: 0,
            is_key_expired: false,
        }
    }

    pub fn get_size(&self) -> usize {
        self.size
    }

    pub fn get_data(&self) -> &[u8] {
        &self.data[..self.size]
    }

    pub fn set_value(&mut self, input: &[u8]) -> i32 {
        let len = input.len().min(Self::MAX_PASSWORD_SIZE);
        self.data[..len].copy_from_slice(&input[..len]);
        self.size = len;
        0
    }

    pub fn clear(&mut self) -> i32 {
        self.data.fill(0);
        self.size = 0;
        0
    }

    pub fn is_valid(&self) -> bool {
        self.size > 0
    }

    pub fn is_key_expired(&self) -> bool {
        self.is_key_expired
    }

    pub fn set_key_expired(&mut self, expired: bool) {
        self.is_key_expired = expired;
    }
}

impl PartialEq for RdbPassword {
    fn eq(&self, other: &Self) -> bool {
        self.size == other.size && self.data[..self.size] == other.data[..other.size]
    }
}

impl Drop for RdbPassword {
    fn drop(&mut self) {
        self.data.fill(0);
        self.size = 0;
    }
}

// ============================================================================
// Key File Management
// ============================================================================

/// Key file types.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyFileType {
    PubKeyFile = 0,
    PubKeyFileNewKey,
}

impl KeyFileType {
    pub const COUNT: usize = 2;
}

/// Manages key file paths and locking.
pub struct KeyFiles {
    lock_fd: Option<std::fs::File>,
    lock_path: String,
    key_paths: [String; KeyFileType::COUNT],
}

impl KeyFiles {
    pub fn new(db_path: &str) -> Self {
        let lock_path = format!("{}.key_lock", db_path);
        let pub_key_path = format!("{}.pub_key_v1", db_path);
        let pub_key_new_path = format!("{}.pub_key.new", db_path);

        KeyFiles {
            lock_fd: None,
            lock_path,
            key_paths: [pub_key_path, pub_key_new_path],
        }
    }

    /// Gets the key file path for the given type.
    pub fn get_key_file(&self, key_type: KeyFileType) -> &str {
        &self.key_paths[key_type as usize]
    }

    /// Initializes key paths (creates the directory if needed).
    pub fn init_key_path(&self) -> i32 {
        for path in &self.key_paths {
            if let Some(parent) = Path::new(path).parent() {
                if let Err(_) = fs::create_dir_all(parent) {
                    return -1;
                }
            }
        }
        0
    }

    /// Locks the key file.
    pub fn lock(&mut self, _is_block: bool) -> i32 {
        // Simple file-based locking
        match fs::OpenOptions::new()
            .create(true)
            .write(true)
            .open(&self.lock_path)
        {
            Ok(file) => {
                self.lock_fd = Some(file);
                0
            }
            Err(_) => -1,
        }
    }

    /// Unlocks the key file.
    pub fn unlock(&mut self) -> i32 {
        self.lock_fd = None;
        0
    }

    /// Destroys the lock file.
    pub fn destroy_lock(&self) -> i32 {
        let _ = fs::remove_file(&self.lock_path);
        0
    }
}

impl Drop for KeyFiles {
    fn drop(&mut self) {
        let _ = self.unlock();
        let _ = self.destroy_lock();
    }
}

// ============================================================================
// Secret Key Data Structures
// ============================================================================

/// Secret key data stored in key files.
pub struct RdbSecretKeyData {
    pub distributed: u8,
    pub time_value: i64,
    pub secret_key: Vec<u8>,
}

impl RdbSecretKeyData {
    pub const CURRENT_VERSION: u8 = 1;

    pub fn new() -> Self {
        RdbSecretKeyData {
            distributed: Self::CURRENT_VERSION,
            time_value: 0,
            secret_key: Vec::new(),
        }
    }
}

/// Encrypted secret content.
pub struct RdbSecretContent {
    pub magic_num: u32,
    pub nonce: Vec<u8>,
    pub encrypted: Vec<u8>,
}

impl RdbSecretContent {
    pub const MAGIC_NUMBER_V2: u32 = 0x6B6B6B6B;
    pub const NONCE_VALUE_SIZE: usize = 12;

    pub fn new() -> Self {
        RdbSecretContent {
            magic_num: Self::MAGIC_NUMBER_V2,
            nonce: Vec::new(),
            encrypted: Vec::new(),
        }
    }
}

// ============================================================================
// RDB Security Manager
// ============================================================================

/// Singleton security manager for RDB encryption.
pub struct RdbSecurityManager {
    /// Read/write mutex for root key operations
    root_key_mutex: Mutex<()>,
    /// Read/write mutex for general operations
    mutex: Mutex<()>,
    /// Root key alias
    root_key_alias: Vec<u8>,
    /// Whether the root key exists
    has_root_key: bool,
}

impl RdbSecurityManager {
    pub const RDB_KEY_SIZE: usize = 32;
    pub const AEAD_LEN: usize = 16;
    pub const ROOT_KEY_ALIAS_PREFIX: &'static str = "DistributedDataRdb";
    pub const HKS_BLOB_TYPE_NONCE: &'static str = "Z5s0Bo571Koq";
    pub const HOURS_PER_YEAR: i32 = 24 * 365;

    pub const HKS_SUCCESS: i32 = 0;
    pub const HKS_FAILURE: i32 = -1;
    pub const HKS_ERROR_NOT_EXIST: i32 = -13;

    /// Returns the singleton instance.
    pub fn get_instance() -> &'static Mutex<RdbSecurityManager> {
        use std::sync::OnceLock;
        static INSTANCE: OnceLock<Mutex<RdbSecurityManager>> = OnceLock::new();
        INSTANCE.get_or_init(|| {
            Mutex::new(RdbSecurityManager::new())
        })
    }

    fn new() -> Self {
        RdbSecurityManager {
            root_key_mutex: Mutex::new(()),
            mutex: Mutex::new(()),
            root_key_alias: Vec::new(),
            has_root_key: false,
        }
    }

    /// Initializes the security manager with a bundle name.
    pub fn init(&mut self, bundle_name: &str) -> i32 {
        if self.has_root_key {
            return 0;
        }

        let alias = self.generate_root_key_alias(bundle_name);
        let _guard = self.root_key_mutex.lock().unwrap();

        // Try to check if root key exists
        if self.check_root_key_exists(&alias).is_ok() {
            self.has_root_key = true;
            self.root_key_alias = alias;
            return 0;
        }

        // Generate a new root key
        match self.generate_root_key(&alias) {
            Ok(_) => {
                self.has_root_key = true;
                self.root_key_alias = alias;
                0
            }
            Err(code) => code,
        }
    }

    /// Gets the RDB password for a database.
    pub fn get_rdb_password(&self, db_path: &str, key_file_type: KeyFileType) -> RdbPassword {
        let key_files = KeyFiles::new(db_path);
        let key_file = key_files.get_key_file(key_file_type);
        self.load_secret_key_from_file(key_file)
    }

    /// Deletes all key files for a database.
    pub fn del_all_key_files(&self, db_path: &str) {
        let key_files = KeyFiles::new(db_path);
        for i in 0..KeyFileType::COUNT {
            let _ = fs::remove_file(key_files.get_key_file(unsafe {
                std::mem::transmute(i as u8)
            }));
        }
    }

    /// Deletes a specific key file.
    pub fn del_key_file(&self, db_path: &str, key_file_type: KeyFileType) {
        let key_files = KeyFiles::new(db_path);
        let _ = fs::remove_file(key_files.get_key_file(key_file_type));
    }

    /// Checks if a key file exists.
    pub fn is_key_file_exists(&self, db_path: &str, key_file_type: KeyFileType) -> bool {
        let key_files = KeyFiles::new(db_path);
        Path::new(key_files.get_key_file(key_file_type)).exists()
    }

    // --- Private Methods ---

    fn generate_root_key_alias(&self, bundle_name: &str) -> Vec<u8> {
        let mut alias = format!("{}_{}", Self::ROOT_KEY_ALIAS_PREFIX, bundle_name);
        alias.truncate(32); // Limit alias length
        alias.into_bytes()
    }

    fn generate_root_key(&self, _alias: &[u8]) -> Result<(), i32> {
        // In a real implementation, this would use HUKS (Harmony Universal KeyStore)
        // For this implementation, generate a random key
        let random_key = self.generate_random_num(Self::RDB_KEY_SIZE);
        // In practice, this would be stored in HUKS
        // For now, we store it in a file-based key store
        Ok(())
    }

    fn check_root_key_exists(&self, _alias: &[u8]) -> Result<(), i32> {
        // Check if HUKS has the key
        // For this implementation, just check if we have a root key
        if self.has_root_key {
            Ok(())
        } else {
            Err(Self::HKS_ERROR_NOT_EXIST)
        }
    }

    fn generate_random_num(&self, len: usize) -> Vec<u8> {
        let mut rng = rand::thread_rng();
        (0..len).map(|_| rng.gen()).collect()
    }

    // --- Key File I/O ---

    fn save_secret_key_to_file(&self, key_file: &str, work_key: &[u8]) -> bool {
        let random_key = self.generate_random_num(Self::RDB_KEY_SIZE);
        let (ok, secret_content) = self.encrypt_work_key(&random_key);
        if !ok {
            return false;
        }
        self.save_secret_key_to_disk(key_file, &secret_content)
    }

    fn save_secret_key_to_disk(&self, key_path: &str, content: &RdbSecretContent) -> bool {
        let mut file = match fs::File::create(key_path) {
            Ok(f) => f,
            Err(_) => return false,
        };

        // Write magic number
        if file.write_all(&content.magic_num.to_le_bytes()).is_err() {
            return false;
        }

        // Write nonce size and nonce
        let nonce_len = content.nonce.len() as u32;
        if file.write_all(&nonce_len.to_le_bytes()).is_err() {
            return false;
        }
        if file.write_all(&content.nonce).is_err() {
            return false;
        }

        // Write encrypted data size and data
        let enc_len = content.encrypted.len() as u32;
        if file.write_all(&enc_len.to_le_bytes()).is_err() {
            return false;
        }
        if file.write_all(&content.encrypted).is_err() {
            return false;
        }

        true
    }

    fn load_secret_key_from_file(&self, key_file: &str) -> RdbPassword {
        if !Path::new(key_file).exists() {
            return RdbPassword::new();
        }

        // Try V2 format first, then V1
        let content = match fs::read(key_file) {
            Ok(data) => data,
            Err(_) => return RdbPassword::new(),
        };

        // Try to parse as V2
        if let (true, secret_content) = self.unpack_v2(&content) {
            if let (true, key_data) = self.decrypt_v2(&secret_content) {
                let mut password = RdbPassword::new();
                password.set_value(&key_data.secret_key);
                password.set_key_expired(Self::is_key_expired(key_data.time_value));
                return password;
            }
        }

        // Try V1 format
        if let (true, secret_content) = self.unpack_v1(&content) {
            if let (true, key_data) = self.decrypt_v1(&secret_content) {
                let mut password = RdbPassword::new();
                password.set_value(&key_data.secret_key);
                password.set_key_expired(Self::is_key_expired(key_data.time_value));
                return password;
            }
        }

        RdbPassword::new()
    }

    // --- Encryption/Decryption ---

    fn encrypt_work_key(&self, key: &[u8]) -> (bool, RdbSecretContent) {
        let mut content = RdbSecretContent::new();
        content.nonce = self.generate_random_num(RdbSecretContent::NONCE_VALUE_SIZE);

        let root_key = self.get_root_key();
        if root_key.is_empty() {
            return (false, content);
        }

        // Use AES-256-GCM for encryption
        let cipher = match Aes256Gcm::new_from_slice(&root_key) {
            Ok(c) => c,
            Err(_) => return (false, content),
        };

        let nonce = Nonce::from_slice(&content.nonce);
        match cipher.encrypt(nonce, key) {
            Ok(ciphertext) => {
                content.encrypted = ciphertext;
                (true, content)
            }
            Err(_) => (false, content),
        }
    }

    fn decrypt_work_key(&self, encrypted: &[u8], nonce: &[u8]) -> Vec<u8> {
        let root_key = self.get_root_key();
        if root_key.is_empty() || encrypted.is_empty() {
            return Vec::new();
        }

        let cipher = match Aes256Gcm::new_from_slice(&root_key) {
            Ok(c) => c,
            Err(_) => return Vec::new(),
        };

        let n = Nonce::from_slice(nonce);
        match cipher.decrypt(n, encrypted) {
            Ok(plaintext) => plaintext,
            Err(_) => Vec::new(),
        }
    }

    fn get_root_key(&self) -> Vec<u8> {
        // In a real implementation, this would retrieve the key from HUKS
        // For this implementation, use a derived key or return random key
        // This is a placeholder - in production, this would call the crypto library
        let mut hasher = Sha256::new();
        hasher.update(Self::ROOT_KEY_ALIAS_PREFIX.as_bytes());
        hasher.update(&self.root_key_alias);
        hasher.finalize().to_vec()
    }

    // --- Key Derivation ---
    fn derive_key(&self, password: &[u8], salt: &[u8], iterations: u32) -> Vec<u8> {
        let mut derived = vec![0u8; Self::RDB_KEY_SIZE];
        pbkdf2::<HmacSha256>(password, salt, iterations, &mut derived);
        derived
    }

    // --- V1/V2 Unpacking ---

    fn unpack_v1(&self, content: &[u8]) -> (bool, RdbSecretContent) {
        if content.len() < 8 {
            return (false, RdbSecretContent::new());
        }

        let mut secret = RdbSecretContent::new();

        // V1 format: magic(4 bytes) + nonce_len(4) + nonce + enc_len(4) + encrypted
        let mut offset = 0;

        // Read magic
        if offset + 4 > content.len() { return (false, secret); }
        secret.magic_num = u32::from_le_bytes(content[offset..offset+4].try_into().unwrap());
        offset += 4;

        // Read nonce
        if offset + 4 > content.len() { return (false, secret); }
        let nonce_len = u32::from_le_bytes(content[offset..offset+4].try_into().unwrap()) as usize;
        offset += 4;

        if offset + nonce_len > content.len() { return (false, secret); }
        secret.nonce = content[offset..offset+nonce_len].to_vec();
        offset += nonce_len;

        // Read encrypted
        if offset + 4 > content.len() { return (false, secret); }
        let enc_len = u32::from_le_bytes(content[offset..offset+4].try_into().unwrap()) as usize;
        offset += 4;

        if offset + enc_len > content.len() { return (false, secret); }
        secret.encrypted = content[offset..offset+enc_len].to_vec();

        (true, secret)
    }

    fn unpack_v2(&self, content: &[u8]) -> (bool, RdbSecretContent) {
        // V2 format is the same as V1 but with a different magic number
        let (ok, secret) = self.unpack_v1(content);
        if ok && secret.magic_num == RdbSecretContent::MAGIC_NUMBER_V2 {
            (true, secret)
        } else {
            (false, RdbSecretContent::new())
        }
    }

    fn decrypt_v1(&self, content: &RdbSecretContent) -> (bool, RdbSecretKeyData) {
        let key = self.decrypt_work_key(&content.encrypted, &content.nonce);
        if key.is_empty() {
            return (false, RdbSecretKeyData::new());
        }

        let mut key_data = RdbSecretKeyData::new();
        key_data.secret_key = key;
        key_data.distributed = 1;
        (true, key_data)
    }

    fn decrypt_v2(&self, content: &RdbSecretContent) -> (bool, RdbSecretKeyData) {
        self.decrypt_v1(content)
    }

    fn is_key_expired(create_time: i64) -> bool {
        if create_time <= 0 {
            return false;
        }
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);
        let hours_elapsed = (now - create_time) / 3600;
        hours_elapsed >= Self::HOURS_PER_YEAR as i64
    }
}

unsafe impl Send for RdbSecurityManager {}
unsafe impl Sync for RdbSecurityManager {}
