//! Compression management

use anyhow::Result;
use tracing::info;

#[derive(Debug, Clone, Copy)]
pub enum CompressionAlgorithm {
    Zstd,
    Lz4,
    None,
}

#[derive(Debug, Clone)]
pub struct CompressionConfig {
    pub enabled: bool,
    pub algorithm: CompressionAlgorithm,
    pub level: i32,
    pub min_size: usize,
}

impl Default for CompressionConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            algorithm: CompressionAlgorithm::Zstd,
            level: 3,
            min_size: 64,
        }
    }
}

pub struct CompressionManager {
    config: CompressionConfig,
}

impl CompressionManager {
    pub async fn new(config: CompressionConfig) -> Result<Self> {
        info!("Initializing Compression Manager ({:?})", config.algorithm);
        Ok(Self { config })
    }

    pub fn compress(&self, data: &[u8]) -> Result<Vec<u8>> {
        if !self.config.enabled || data.len() < self.config.min_size {
            return Ok(data.to_vec());
        }

        match self.config.algorithm {
            CompressionAlgorithm::Zstd => {
                zstd::encode_all(data, self.config.level)
                    .map_err(|e| anyhow::anyhow!("Zstd compression failed: {}", e))
            }
            CompressionAlgorithm::Lz4 => {
                let mut compressed = Vec::new();
                let mut encoder = lz4::EncoderBuilder::new()
                    .level(self.config.level as u32)
                    .build(&mut compressed)?;
                std::io::copy(&mut std::io::Cursor::new(data), &mut encoder)?;
                encoder.finish().1?;
                Ok(compressed)
            }
            CompressionAlgorithm::None => Ok(data.to_vec()),
        }
    }

    pub fn decompress(&self, data: &[u8]) -> Result<Vec<u8>> {
        if !self.config.enabled {
            return Ok(data.to_vec());
        }

        match self.config.algorithm {
            CompressionAlgorithm::Zstd => {
                zstd::decode_all(data)
                    .map_err(|e| anyhow::anyhow!("Zstd decompression failed: {}", e))
            }
            CompressionAlgorithm::Lz4 => {
                let mut decoder = lz4::Decoder::new(data)?;
                let mut decompressed = Vec::new();
                std::io::copy(&mut decoder, &mut decompressed)?;
                Ok(decompressed)
            }
            CompressionAlgorithm::None => Ok(data.to_vec()),
        }
    }
}