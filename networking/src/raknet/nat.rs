//! NAT traversal (STUN/TURN/ICE)

use std::net::SocketAddr;
use anyhow::Result;
use tracing::{info, debug};

pub struct NatTraversal {
    stun_servers: Vec<SocketAddr>,
    mapped_addr: Option<SocketAddr>,
}

impl NatTraversal {
    pub fn new(stun_servers: Vec<SocketAddr>) -> Self {
        Self {
            stun_servers,
            mapped_addr: None,
        }
    }

    pub async fn discover_mapping(&mut self) -> Result<SocketAddr> {
        // STUN binding request
        for server in &self.stun_servers {
            if let Ok(mapped) = self.stun_request(*server).await {
                self.mapped_addr = Some(mapped);
                info!("NAT mapping discovered: {}", mapped);
                return Ok(mapped);
            }
        }
        Err(anyhow::anyhow!("Failed to discover NAT mapping"))
    }

    async fn stun_request(&self, server: SocketAddr) -> Result<SocketAddr> {
        // Simplified STUN - in production use stun crate
        Err(anyhow::anyhow!("STUN not implemented"))
    }

    pub fn mapped_addr(&self) -> Option<SocketAddr> {
        self.mapped_addr
    }
}

pub struct IceCandidate {
    pub foundation: String,
    pub component: u16,
    pub protocol: String,
    pub priority: u32,
    pub addr: SocketAddr,
    pub typ: CandidateType,
    pub related_addr: Option<SocketAddr>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CandidateType {
    Host,
    Srflx,
    Prflx,
    Relay,
}

pub struct IceAgent {
    local_candidates: Vec<IceCandidate>,
    remote_candidates: Vec<IceCandidate>,
    selected_pair: Option<(IceCandidate, IceCandidate)>,
}

impl IceAgent {
    pub fn new() -> Self {
        Self {
            local_candidates: Vec::new(),
            remote_candidates: Vec::new(),
            selected_pair: None,
        }
    }

    pub fn add_local_candidate(&mut self, candidate: IceCandidate) {
        self.local_candidates.push(candidate);
    }

    pub fn add_remote_candidate(&mut self, candidate: IceCandidate) {
        self.remote_candidates.push(candidate);
    }

    pub fn select_pair(&mut self) -> Option<(IceCandidate, IceCandidate)> {
        // Simplified: prefer host > srflx > relay
        for local in &self.local_candidates {
            for remote in &self.remote_candidates {
                if local.typ == remote.typ {
                    self.selected_pair = Some((local.clone(), remote.clone()));
                    return self.selected_pair.clone();
                }
            }
        }
        None
    }
}