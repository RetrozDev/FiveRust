//! RakNet packet definitions and encoding/decoding

use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use anyhow::Result;
use bytes::{Bytes, BytesMut, BufMut, Buf};
use uuid::Uuid;

/// Packet types (RakNet compatible)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum PacketType {
    // Unconnected
    UnconnectedPing = 0x01,
    UnconnectedPingOpenConnections = 0x02,
    UnconnectedPong = 0x03,
    
    // Connection
    ConnectionRequest = 0x05,
    ConnectionRequestAccepted = 0x06,
    ConnectionRequestFailed = 0x07,
    NewIncomingConnection = 0x08,
    DisconnectNotification = 0x09,
    ConnectionLost = 0x0A,
    ConnectionBanned = 0x0B,
    IncompatibleProtocol = 0x0C,
    IPRecentlyConnected = 0x0D,
    NoFreeIncomingConnections = 0x0E,
    PasswordMismatch = 0x0F,
    
    // Ping/Pong
    Ping = 0x10,
    Pong = 0x11,
    ConnectedPing = 0x12,
    ConnectedPong = 0x13,
    
    // Reliability
    Acknowledge = 0x80,
    NegativeAcknowledge = 0xA0,
    
    // Reliable
    Reliable = 0x81,
    ReliableSequenced = 0x82,
    ReliableOrdered = 0x83,
    ReliableOrderedWithReceipt = 0x84,
    
    // Unreliable
    Unreliable = 0x90,
    UnreliableSequenced = 0x91,
    UnreliableWithReceipt = 0x92,
    
    // Fragmentation
    Fragment = 0xB0,
    
    // Game packets
    GamePacket = 0xFE,
}

impl PacketType {
    pub fn is_reliable(&self) -> bool {
        matches!(self,
            PacketType::Reliable |
            PacketType::ReliableSequenced |
            PacketType::ReliableOrdered |
            PacketType::ReliableOrderedWithReceipt
        )
    }
    
    pub fn is_ack(&self) -> bool {
        matches!(self, PacketType::Acknowledge | PacketType::NegativeAcknowledge)
    }
}

/// Packet header
#[derive(Debug, Clone)]
pub struct PacketHeader {
    pub packet_type: PacketType,
    pub sequence: Option<u32>,
    pub ordering_channel: Option<u8>,
    pub ordering_index: Option<u32>,
    pub timestamp: u64,
    pub guid: u64,
}

/// Full packet
#[derive(Debug, Clone)]
pub struct Packet {
    pub header: PacketHeader,
    pub data: Bytes,
    pub fragment: Option<FragmentInfo>,
}

impl Packet {
    /// Create unconnected ping
    pub fn unconnected_ping(guid: u64) -> Self {
        Self {
            header: PacketHeader {
                packet_type: PacketType::UnconnectedPing,
                sequence: None,
                ordering_channel: None,
                ordering_index: None,
                timestamp: current_timestamp(),
                guid,
            },
            data: Bytes::new(),
            fragment: None,
        }
    }

    /// Create unconnected pong
    pub fn unconnected_pong(guid: u64, server_guid: u64, server_id: &str) -> Self {
        let mut data = BytesMut::new();
        data.put_u64(server_guid);
        data.put_slice(server_id.as_bytes());
        
        Self {
            header: PacketHeader {
                packet_type: PacketType::UnconnectedPong,
                sequence: None,
                ordering_channel: None,
                ordering_index: None,
                timestamp: current_timestamp(),
                guid,
            },
            data: data.freeze(),
            fragment: None,
        }
    }

    /// Create ping with instant timestamp
    pub fn ping(instant: Instant) -> Self {
        let timestamp = instant.duration_since(UNIX_EPOCH).unwrap().as_micros() as u64;
        let mut data = BytesMut::new();
        data.put_u64(timestamp);
        
        Self {
            header: PacketHeader {
                packet_type: PacketType::Ping,
                sequence: None,
                ordering_channel: None,
                ordering_index: None,
                timestamp,
                guid: 0,
            },
            data: data.freeze(),
            fragment: None,
        }
    }

    /// Create pong
    pub fn pong(ping_timestamp: u64) -> Self {
        let mut data = BytesMut::new();
        data.put_u64(ping_timestamp);
        data.put_u64(current_timestamp());
        
        Self {
            header: PacketHeader {
                packet_type: PacketType::Pong,
                sequence: None,
                ordering_channel: None,
                ordering_index: None,
                timestamp: current_timestamp(),
                guid: 0,
            },
            data: data.freeze(),
            fragment: None,
        }
    }

    /// Create connected ping
    pub fn connected_ping(timestamp: u64) -> Self {
        let mut data = BytesMut::new();
        data.put_u64(timestamp);
        
        Self {
            header: PacketHeader {
                packet_type: PacketType::ConnectedPing,
                sequence: None,
                ordering_channel: None,
                ordering_index: None,
                timestamp,
                guid: 0,
            },
            data: data.freeze(),
            fragment: None,
        }
    }

    /// Create connected pong
    pub fn connected_pong(ping_timestamp: u64) -> Self {
        let mut data = BytesMut::new();
        data.put_u64(ping_timestamp);
        data.put_u64(current_timestamp());
        
        Self {
            header: PacketHeader {
                packet_type: PacketType::ConnectedPong,
                sequence: None,
                ordering_channel: None,
                ordering_index: None,
                timestamp: current_timestamp(),
                guid: 0,
            },
            data: data.freeze(),
            fragment: None,
        }
    }

    /// Create connection request
    pub fn connection_request(client_guid: u64) -> Self {
        let mut data = BytesMut::new();
        data.put_u64(client_guid);
        data.put_u32(0); // Protocol version
        data.put_u16(1400); // MTU
        
        Self {
            header: PacketHeader {
                packet_type: PacketType::ConnectionRequest,
                sequence: None,
                ordering_channel: None,
                ordering_index: None,
                timestamp: current_timestamp(),
                guid: client_guid,
            },
            data: data.freeze(),
            fragment: None,
        }
    }

    /// Create connection accepted
    pub fn connection_accepted(server_guid: u64) -> Self {
        let mut data = BytesMut::new();
        data.put_u64(server_guid);
        data.put_u64(rand::random::<u64>()); // Client GUID
        data.put_u16(0); // Port
        data.put_u32(10); // Max connections
        
        Self {
            header: PacketHeader {
                packet_type: PacketType::ConnectionRequestAccepted,
                sequence: None,
                ordering_channel: None,
                ordering_index: None,
                timestamp: current_timestamp(),
                guid: server_guid,
            },
            data: data.freeze(),
            fragment: None,
        }
    }

    /// Create disconnect notification
    pub fn disconnect() -> Self {
        Self {
            header: PacketHeader {
                packet_type: PacketType::DisconnectNotification,
                sequence: None,
                ordering_channel: None,
                ordering_index: None,
                timestamp: current_timestamp(),
                guid: 0,
            },
            data: Bytes::new(),
            fragment: None,
        }
    }

    /// Create ACK
    pub fn ack(sequence: u32) -> Self {
        let mut data = BytesMut::new();
        data.put_u32(sequence);
        
        Self {
            header: PacketHeader {
                packet_type: PacketType::Acknowledge,
                sequence: Some(sequence),
                ordering_channel: None,
                ordering_index: None,
                timestamp: current_timestamp(),
                guid: 0,
            },
            data: data.freeze(),
            fragment: None,
        }
    }

    /// Create reliable packet
    pub fn reliable(data: Bytes, sequence: u32) -> Self {
        Self {
            header: PacketHeader {
                packet_type: PacketType::Reliable,
                sequence: Some(sequence),
                ordering_channel: None,
                ordering_index: None,
                timestamp: current_timestamp(),
                guid: 0,
            },
            data,
            fragment: None,
        }
    }

    /// Create unreliable packet
    pub fn unreliable(data: Bytes) -> Self {
        Self {
            header: PacketHeader {
                packet_type: PacketType::Unreliable,
                sequence: None,
                ordering_channel: None,
                ordering_index: None,
                timestamp: current_timestamp(),
                guid: 0,
            },
            data,
            fragment: None,
        }
    }

    /// Encode packet to bytes
    pub fn encode(&self) -> Result<Bytes> {
        let mut buf = BytesMut::new();
        
        // Magic (for unconnected packets)
        if matches!(self.header.packet_type, 
            PacketType::UnconnectedPing | PacketType::UnconnectedPingOpenConnections |
            PacketType::UnconnectedPong | PacketType::ConnectionRequest |
            PacketType::ConnectionRequestAccepted | PacketType::ConnectionRequestFailed |
            PacketType::NewIncomingConnection | PacketType::DisconnectNotification |
            PacketType::IncompatibleProtocol
        ) {
            buf.put_slice(&[0x00, 0xff, 0xff, 0x00, 0xfe, 0xfe, 0xfe, 0xfe,
                           0xfd, 0xfd, 0xfd, 0xfd, 0x12, 0x34, 0x56, 0x78]);
        }
        
        // Packet type
        buf.put_u8(self.header.packet_type as u8);
        
        // Timestamp for connected packets
        if !matches!(self.header.packet_type,
            PacketType::UnconnectedPing | PacketType::UnconnectedPingOpenConnections |
            PacketType::UnconnectedPong
        ) {
            buf.put_u64(self.header.timestamp);
        }
        
        // GUID for some packets
        if matches!(self.header.packet_type,
            PacketType::ConnectionRequest | PacketType::ConnectionRequestAccepted |
            PacketType::NewIncomingConnection
        ) {
            buf.put_u64(self.header.guid);
        }
        
        // Sequence for reliable packets
        if let Some(seq) = self.header.sequence {
            if self.header.packet_type.is_reliable() {
                // 3-byte sequence (24 bits)
                buf.put_u8((seq >> 16) as u8);
                buf.put_u8((seq >> 8) as u8);
                buf.put_u8(seq as u8);
            }
        }
        
        // Ordering for sequenced packets
        if let Some(channel) = self.header.ordering_channel {
            buf.put_u8(channel);
        }
        if let Some(index) = self.header.ordering_index {
            buf.put_u32(index);
        }
        
        // Fragment info
        if let Some(frag) = &self.fragment {
            buf.put_u32(frag.fragment_count);
            buf.put_u32(frag.fragment_id);
            buf.put_u32(frag.fragment_index);
        }
        
        // Payload
        buf.put_slice(&self.data);
        
        Ok(buf.freeze())
    }

    /// Decode packet from bytes
    pub fn decode(data: Bytes) -> Result<Self> {
        let mut buf = data;
        
        // Check magic for unconnected
        let has_magic = buf.len() >= 16 && &buf[0..16] == &[
            0x00, 0xff, 0xff, 0x00, 0xfe, 0xfe, 0xfe, 0xfe,
            0xfd, 0xfd, 0xfd, 0xfd, 0x12, 0x34, 0x56, 0x78
        ];
        
        if has_magic {
            buf.advance(16);
        }
        
        if buf.is_empty() {
            return Err(anyhow::anyhow!("Empty packet"));
        }
        
        let packet_type = PacketType::from(buf.get_u8());
        let mut header = PacketHeader {
            packet_type,
            sequence: None,
            ordering_channel: None,
            ordering_index: None,
            timestamp: 0,
            guid: 0,
        };
        
        // Timestamp for connected packets
        if !matches!(packet_type,
            PacketType::UnconnectedPing | PacketType::UnconnectedPingOpenConnections |
            PacketType::UnconnectedPong
        ) {
            if buf.remaining() < 8 {
                return Err(anyhow::anyhow!("Packet too short for timestamp"));
            }
            header.timestamp = buf.get_u64();
        }
        
        // GUID
        if matches!(packet_type,
            PacketType::ConnectionRequest | PacketType::ConnectionRequestAccepted |
            PacketType::NewIncomingConnection
        ) {
            if buf.remaining() < 8 {
                return Err(anyhow::anyhow!("Packet too short for GUID"));
            }
            header.guid = buf.get_u64();
        }
        
        // Sequence for reliable
        if packet_type.is_reliable() {
            if buf.remaining() < 3 {
                return Err(anyhow::anyhow!("Packet too short for sequence"));
            }
            let seq = ((buf.get_u8() as u32) << 16) | 
                     ((buf.get_u8() as u32) << 8) | 
                     (buf.get_u8() as u32);
            header.sequence = Some(seq);
        }
        
        // Ordering
        if matches!(packet_type, PacketType::ReliableSequenced | PacketType::UnreliableSequenced) {
            if buf.remaining() < 5 {
                return Err(anyhow::anyhow!("Packet too short for ordering"));
            }
            header.ordering_channel = Some(buf.get_u8());
            header.ordering_index = Some(buf.get_u32());
        }
        
        // Fragment
        let fragment = if packet_type == PacketType::Fragment {
            if buf.remaining() < 12 {
                return Err(anyhow::anyhow!("Packet too short for fragment"));
            }
            Some(FragmentInfo {
                fragment_count: buf.get_u32(),
                fragment_id: buf.get_u32(),
                fragment_index: buf.get_u32(),
            })
        } else {
            None
        };
        
        let data = buf.copy_to_bytes(buf.remaining());
        
        Ok(Self {
            header,
            data,
            fragment,
        })
    }
}

/// Fragment information
#[derive(Debug, Clone)]
pub struct FragmentInfo {
    pub fragment_count: u32,
    pub fragment_id: u32,
    pub fragment_index: u32,
}

/// Get current timestamp in microseconds since epoch
fn current_timestamp() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or(Duration::from_secs(0))
        .as_micros() as u64
}

impl From<u8> for PacketType {
    fn from(value: u8) -> Self {
        match value {
            0x01 => PacketType::UnconnectedPing,
            0x02 => PacketType::UnconnectedPingOpenConnections,
            0x03 => PacketType::UnconnectedPong,
            0x05 => PacketType::ConnectionRequest,
            0x06 => PacketType::ConnectionRequestAccepted,
            0x07 => PacketType::ConnectionRequestFailed,
            0x08 => PacketType::NewIncomingConnection,
            0x09 => PacketType::DisconnectNotification,
            0x0A => PacketType::ConnectionLost,
            0x0B => PacketType::ConnectionBanned,
            0x0C => PacketType::IncompatibleProtocol,
            0x0D => PacketType::IPRecentlyConnected,
            0x0E => PacketType::NoFreeIncomingConnections,
            0x0F => PacketType::PasswordMismatch,
            0x10 => PacketType::Ping,
            0x11 => PacketType::Pong,
            0x12 => PacketType::ConnectedPing,
            0x13 => PacketType::ConnectedPong,
            0x80 => PacketType::Acknowledge,
            0xA0 => PacketType::NegativeAcknowledge,
            0x81 => PacketType::Reliable,
            0x82 => PacketType::ReliableSequenced,
            0x83 => PacketType::ReliableOrdered,
            0x84 => PacketType::ReliableOrderedWithReceipt,
            0x90 => PacketType::Unreliable,
            0x91 => PacketType::UnreliableSequenced,
            0x92 => PacketType::UnreliableWithReceipt,
            0xB0 => PacketType::Fragment,
            0xFE => PacketType::GamePacket,
            _ => PacketType::Unreliable,
        }
    }
}

use rand;