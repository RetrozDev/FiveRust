//! Encryption management

use std::sync::Arc;
use anyhow::{Result, Context};
use tracing::{info, debug};
use chacha20poly1305::{ChaCha20Poly1305, KeyInit as ChaChaKeyInit, aead::Aead, Key, Nonce};
use aes_gcm::{Aes256Gcm, aead::Aead as AesAead, Nonce as AesNonce, KeyInit as AesKeyInit};
use ring::rand::{SecureRandom, SystemRandom};
use hkdf::Hkdf;
use sha2::Sha256;

#[derive(Debug, Clone, Copy)]
pub enum EncryptionAlgorithm {
    XChaCha20Poly1305,
    Aes256Gcm,
}

#[derive(Debug, Clone)]
pub struct EncryptionConfig {
    pub enabled: bool,
    pub algorithm: EncryptionAlgorithm,
    pub key_rotation_interval: std::time::Duration,
}

impl Default for EncryptionConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            algorithm: EncryptionAlgorithm::XChaCha20Poly1305,
            key_rotation_interval: std::time::Duration::from_secs(3600),
        }
    }
}

pub struct EncryptionManager {
    config: EncryptionConfig,
    current_key: Arc<tokio::sync::RwLock<Vec<u8>>>,
    rng: SystemRandom,
}

impl EncryptionManager {
    pub async fn new(config: EncryptionConfig) -> Result<Self> {
        info!("Initializing Encryption Manager ({:?})", config.algorithm);
        
        let mut key = vec![0u8; 32];
        SystemRandom::new().fill(&mut key)
            .map_err(|_| anyhow::anyhow!("Failed to generate random key"))?;
        
        Ok(Self {
            config,
            current_key: Arc::new(tokio::sync::RwLock::new(key)),
            rng: SystemRandom::new(),
        })
    }

    pub async fn encrypt(&self, data: &[u8], associated_data: &[u8]) -> Result<Vec<u8>> {
        if !self.config.enabled {
            return Ok(data.to_vec());
        }

        let key = self.current_key.read().await;
        let mut nonce = vec![0u8; 12];
        self.rng.fill(&mut nonce)
            .map_err(|_| anyhow::anyhow!("Failed to generate nonce"))?;

        match self.config.algorithm {
            EncryptionAlgorithm::XChaCha20Poly1305 => {
                let cipher = ChaCha20Poly1305::new(Key::from_slice(&key));
                let ciphertext = cipher.encrypt(Nonce::from_slice(&nonce), 
                    chacha20poly1305::aead::Payload { msg: data, aad: associated_data })
                    .map_err(|e| anyhow::anyhow!("Encryption failed: {}", e))?;
                let mut result = nonce;
                result.extend(ciphertext);
                Ok(result)
            }
            EncryptionAlgorithm::Aes256Gcm => {
                let cipher = Aes256Gcm::new_from_slice(&key)
                    .map_err(|e| anyhow::anyhow!("Invalid AES key: {}", e))?;
                let ciphertext = cipher.encrypt(AesNonce::from_slice(&nonce), 
                    aes_gcm::aead::Payload { msg: data, aad: associated_data })
                    .map_err(|e| anyhow::anyhow!("Encryption failed: {}", e))?;
                let mut result = nonce;
                result.extend(ciphertext);
                Ok(result)
            }
        }
    }

    pub async fn decrypt(&self, data: &[u8], associated_data: &[u8]) -> Result<Vec<u8>> {
        if !self.config.enabled {
            return Ok(data.to_vec());
        }

        if data.len() < 12 {
            return Err(anyhow::anyhow!("Data too short"));
        }

        let key = self.current_key.read().await;
        let nonce = &data[0..12];
        let ciphertext = &data[12..];

        match self.config.algorithm {
            EncryptionAlgorithm::XChaCha20Poly1305 => {
                let cipher = ChaCha20Poly1305::new(Key::from_slice(&key));
                cipher.decrypt(Nonce::from_slice(nonce), 
                    chacha20poly1305::aead::Payload { msg: ciphertext, aad: associated_data })
                    .map_err(|e| anyhow::anyhow!("Decryption failed: {}", e))
            }
            EncryptionAlgorithm::Aes256Gcm => {
                let cipher = Aes256Gcm::new_from_slice(&key)
                    .map_err(|e| anyhow::anyhow!("Invalid AES key: {}", e))?;
                cipher.decrypt(AesNonce::from_slice(nonce), 
                    aes_gcm::aead::Payload { msg: ciphertext, aad: associated_data })
                    .map_err(|e| anyhow::anyhow!("Decryption failed: {}", e))
            }
        }
    }

    pub async fn rotate_key(&self) -> Result<()> {
        let mut new_key = vec![0u8; 32];
        self.rng.fill(&mut new_key)
            .map_err(|_| anyhow::anyhow!("Failed to generate new key"))?;
        *self.current_key.write().await = new_key;
        info!("Encryption key rotated");
        Ok(())
    }

    pub async fn derive_key(&self, shared_secret: &[u8], salt: &[u8], info: &[u8]) -> Result<Vec<u8>> {
        let hkdf = Hkdf::<Sha256>::new(Some(salt), shared_secret);
        let mut okm = [0u8; 32];
        hkdf.expand(info, &mut okm)
            .map_err(|e| anyhow::anyhow!("HKDF expand failed: {:?}", e))?;
        Ok(okm.to_vec())
    }
}