/// AES-GCM helper for encryption/decryption
/// Matching OHOS Notification::AesGcmHelper
pub struct AesGcmHelper {
    key: parking_lot::Mutex<Vec<u8>>,
}

impl AesGcmHelper {
    pub fn new() -> Self {
        AesGcmHelper {
            key: parking_lot::Mutex::new(Vec::new()),
        }
    }

    /// Set encryption key
    pub fn set_key(&self, key: &[u8]) {
        let mut k = self.key.lock();
        *k = key.to_vec();
    }

    /// Encrypt data with AES-256-GCM
    pub fn encrypt(&self, plaintext: &[u8]) -> Result<Vec<u8>, String> {
        use aes_gcm::{
            aead::{Aead, KeyInit},
            Aes256Gcm, Nonce,
        };

        let key = self.key.lock();
        if key.len() != 32 {
            return Err("Invalid key length for AES-256-GCM".to_string());
        }

        let cipher = Aes256Gcm::new_from_slice(&key)
            .map_err(|e| format!("Cipher init error: {}", e))?;

        // Generate random nonce (12 bytes)
        let mut nonce_bytes = [0u8; 12];
        getrandom::getrandom(&mut nonce_bytes)
            .map_err(|e| format!("RNG error: {}", e))?;
        let nonce = Nonce::from_slice(&nonce_bytes);

        let ciphertext = cipher
            .encrypt(nonce, plaintext)
            .map_err(|e| format!("Encrypt error: {}", e))?;

        // Prepend nonce to ciphertext
        let mut result = nonce_bytes.to_vec();
        result.extend_from_slice(&ciphertext);
        Ok(result)
    }

    /// Decrypt data with AES-256-GCM
    pub fn decrypt(&self, data: &[u8]) -> Result<Vec<u8>, String> {
        use aes_gcm::{
            aead::{Aead, KeyInit},
            Aes256Gcm, Nonce,
        };

        if data.len() < 12 {
            return Err("Data too short".to_string());
        }

        let key = self.key.lock();
        let cipher = Aes256Gcm::new_from_slice(&key)
            .map_err(|e| format!("Cipher init error: {}", e))?;

        let nonce = Nonce::from_slice(&data[..12]);
        let ciphertext = &data[12..];

        cipher
            .decrypt(nonce, ciphertext)
            .map_err(|e| format!("Decrypt error: {}", e))
    }
}

impl Default for AesGcmHelper {
    fn default() -> Self {
        Self::new()
    }
}
