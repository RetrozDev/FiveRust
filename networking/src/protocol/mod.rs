//! Protocol handling

use crate::{ProtocolConfig};
use anyhow::Result;
use tracing::info;

pub struct ProtocolHandler {
    config: ProtocolConfig,
}

impl ProtocolHandler {
    pub async fn new(config: ProtocolConfig) -> Result<Self> {
        info!("Initializing Protocol Handler v{}", config.version);
        Ok(Self { config })
    }

    pub async fn start(&self) -> Result<()> {
        info!("Protocol handler started");
        Ok(())
    }

    pub async fn stop(&self) -> Result<()> {
        info!("Protocol handler stopped");
        Ok(())
    }

    pub fn encode(&self, data: &[u8]) -> Result<Vec<u8>> {
        // Add magic prefix and length
        let mut buf = Vec::with_capacity(data.len() + 18);
        buf.extend_from_slice(&self.config.magic);
        buf.extend_from_slice(&(data.len() as u32).to_le_bytes());
        buf.extend_from_slice(data);
        Ok(buf)
    }

    pub fn decode(&self, data: &[u8]) -> Result<Option<Vec<u8>>> {
        if data.len() < 20 {
            return Ok(None);
        }
        if &data[0..16] != self.config.magic {
            return Err(anyhow::anyhow!("Invalid magic"));
        }
        let len = u32::from_le_bytes([data[16], data[17], data[18], data[19]]) as usize;
        if data.len() < 20 + len {
            return Ok(None);
        }
        Ok(Some(data[20..20+len].to_vec()))
    }
}