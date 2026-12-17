//! Fragmentation and reassembly for large packets

use std::sync::Arc;
use std::collections::HashMap;
use std::time::{Duration, Instant};
use anyhow::Result;
use tracing::{debug, trace};
use tokio::sync::{Mutex, RwLock};
use bytes::{Bytes, BytesMut, BufMut};

use crate::raknet::packet::{Packet, PacketType, FragmentInfo};

/// Fragmentation configuration
#[derive(Debug, Clone)]
pub struct FragmentConfig {
    pub max_fragment_size: usize,
    pub max_fragments_per_packet: u32,
    pub reassembly_timeout: Duration,
}

impl Default for FragmentConfig {
    fn default() -> Self {
        Self {
            max_fragment_size: 1200,
            max_fragments_per_packet: 16,
            reassembly_timeout: Duration::from_secs(5),
        }
    }
}

/// Fragmented packet being reassembled
#[derive(Debug)]
struct ReassemblyBuffer {
    fragment_count: u32,
    fragment_id: u32,
    fragments: HashMap<u32, Bytes>,
    received_count: u32,
    created_at: Instant,
    total_size: usize,
}

/// Fragment manager
pub struct FragmentManager {
    config: FragmentConfig,
    reassembly_buffers: Arc<RwLock<HashMap<(SocketAddr, u32), ReassemblyBuffer>>>,
    next_fragment_id: Arc<Mutex<u32>>,
}

impl FragmentManager {
    pub fn new(config: FragmentConfig) -> Self {
        Self {
            config,
            reassembly_buffers: Arc::new(RwLock::new(HashMap::new())),
            next_fragment_id: Arc::new(Mutex::new(0)),
        }
    }

    pub fn default() -> Self {
        Self::new(FragmentConfig::default())
    }

    /// Get next fragment ID
    async fn next_fragment_id(&self) -> u32 {
        let mut id = self.next_fragment_id.lock().await;
        let current = *id;
        *id = id.wrapping_add(1);
        current
    }

    /// Fragment a packet if needed
    pub async fn fragment(&self, packet: Packet) -> Result<Vec<Packet>> {
        let packet_data = packet.encode()?;
        
        if packet_data.len() <= self.config.max_fragment_size {
            // No fragmentation needed
            return Ok(vec![packet]);
        }
        
        let fragment_id = self.next_fragment_id().await;
        let fragment_size = self.config.max_fragment_size - 50; // Header overhead
        let fragment_count = (packet_data.len() + fragment_size - 1) / fragment_size;
        
        if fragment_count > self.config.max_fragments_per_packet as usize {
            return Err(anyhow::anyhow!(
                "Packet too large: {} fragments needed, max is {}",
                fragment_count, self.config.max_fragments_per_packet
            ));
        }
        
        let mut fragments = Vec::with_capacity(fragment_count);
        
        for (i, chunk) in packet_data.chunks(fragment_size).enumerate() {
            let fragment = Packet {
                header: crate::raknet::packet::PacketHeader {
                    packet_type: PacketType::Fragment,
                    sequence: packet.header.sequence,
                    ordering_channel: packet.header.ordering_channel,
                    ordering_index: packet.header.ordering_index,
                    timestamp: packet.header.timestamp,
                    guid: packet.header.guid,
                },
                data: Bytes::copy_from_slice(chunk),
                fragment: Some(FragmentInfo {
                    fragment_count: fragment_count as u32,
                    fragment_id,
                    fragment_index: i as u32,
                }),
            };
            fragments.push(fragment);
        }
        
        debug!("Fragmented packet into {} fragments (ID: {})", fragment_count, fragment_id);
        Ok(fragments)
    }

    /// Reassemble fragments into packets
    pub async fn reassemble(&self, addr: SocketAddr, data: Bytes) -> Result<Vec<Packet>> {
        let packet = Packet::decode(data)?;
        
        if packet.header.packet_type != PacketType::Fragment {
            // Not a fragment, return as-is
            return Ok(vec![packet]);
        }
        
        let fragment = packet.fragment.ok_or_else(|| anyhow::anyhow!("Fragment packet missing fragment info"))?;
        let key = (addr, fragment.fragment_id);
        
        // Add to reassembly buffer
        let mut buffers = self.reassembly_buffers.write().await;
        let buffer = buffers.entry(key).or_insert_with(|| ReassemblyBuffer {
            fragment_count: fragment.fragment_count,
            fragment_id: fragment.fragment_id,
            fragments: HashMap::new(),
            received_count: 0,
            created_at: Instant::now(),
            total_size: 0,
        });
        
        // Check if already have this fragment
        if buffer.fragments.contains_key(&fragment.fragment_index) {
            return Ok(Vec::new()); // Duplicate, ignore
        }
        
        // Store fragment
        buffer.fragments.insert(fragment.fragment_index, packet.data);
        buffer.received_count += 1;
        buffer.total_size += packet.data.len();
        
        trace!("Received fragment {}/{} for ID {} from {}",
               fragment.fragment_index + 1, fragment.fragment_count, fragment.fragment_id, addr);
        
        // Check if complete
        if buffer.received_count == fragment.fragment_count {
            // All fragments received, reassemble
            let mut reassembled = BytesMut::with_capacity(buffer.total_size);
            
            for i in 0..fragment.fragment_count {
                if let Some(frag_data) = buffer.fragments.remove(&i) {
                    reassembled.extend_from_slice(&frag_data);
                } else {
                    return Err(anyhow::anyhow!("Missing fragment {} after completion", i));
                }
            }
            
            // Remove buffer
            buffers.remove(&key);
            
            // Decode reassembled packet
            let reassembled_packet = Packet::decode(reassembled.freeze())?;
            debug!("Reassembled packet from {} fragments (ID: {})", fragment.fragment_count, fragment.fragment_id);
            
            Ok(vec![reassembled_packet])
        } else {
            // Not complete yet
            Ok(Vec::new())
        }
    }

    /// Clean up timed out reassembly buffers
    pub async fn cleanup(&self) {
        let mut buffers = self.reassembly_buffers.write().await;
        let now = Instant::now();
        
        buffers.retain(|_, buffer| {
            now.duration_since(buffer.created_at) < self.config.reassembly_timeout
        });
    }

    /// Get pending reassembly count
    pub async fn pending_count(&self) -> usize {
        self.reassembly_buffers.read().await.len()
    }
}

use std::net::SocketAddr;