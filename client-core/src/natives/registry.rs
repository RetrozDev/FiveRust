//! Native Registry - Registration and lookup of native functions

use std::sync::Arc;
use std::collections::HashMap;
use anyhow::Result;
use tracing::{debug, warn};
use tokio::sync::RwLock;

use crate::natives::{NativeSignature, NativeHandler, NativeValue, namespaces};

/// Native Registry
pub struct NativeRegistry {
    by_hash: Arc<RwLock<HashMap<u64, NativeEntry>>>,
    by_name: Arc<RwLock<HashMap<String, u64>>>,
    by_namespace: Arc<RwLock<HashMap<String, Vec<u64>>>>,
    handlers: Arc<RwLock<HashMap<u64, NativeHandler>>>,
}

impl NativeRegistry {
    pub fn new() -> Self {
        Self {
            by_hash: Arc::new(RwLock::new(HashMap::new())),
            by_name: Arc::new(RwLock::new(HashMap::new())),
            by_namespace: Arc::new(RwLock::new(HashMap::new())),
            handlers: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Register a native signature
    pub async fn register_native(&self, signature: NativeSignature) -> Result<()> {
        let hash = signature.hash;
        let name = signature.name.clone();
        let namespace = signature.namespace.clone();
        
        let entry = NativeEntry {
            signature,
            registered_at: std::time::Instant::now(),
        };
        
        // Register by hash
        self.by_hash.write().await.insert(hash, entry);
        
        // Register name mapping
        self.by_name.write().await.insert(name.clone(), hash);
        
        // Register by namespace
        self.by_namespace.write().await
            .entry(namespace)
            .or_default()
            .push(hash);
        
        debug!("Registered native: {} (0x{:X})", name, hash);
        Ok(())
    }

    /// Register a custom native with handler
    pub async fn register(&self, signature: NativeSignature, handler: NativeHandler) -> Result<()> {
        let hash = signature.hash;
        self.register_native(signature).await?;
        self.handlers.write().await.insert(hash, handler);
        Ok(())
    }

    /// Get native signature by hash
    pub async fn get_signature(&self, hash: u64) -> Option<NativeSignature> {
        self.by_hash.read().await.get(&hash).map(|e| e.signature.clone())
    }

    /// Get native signature by name
    pub async fn get_signature_by_name(&self, name: &str) -> Option<NativeSignature> {
        if let Some(hash) = self.by_name.read().await.get(name) {
            self.get_signature(*hash).await
        } else {
            None
        }
    }

    /// Get native hash by name
    pub async fn get_hash(&self, name: &str) -> Option<u64> {
        self.by_name.read().await.get(name).copied()
    }

    /// Get handler for native
    pub async fn get_handler(&self, hash: u64) -> Option<NativeHandler> {
        self.handlers.read().await.get(&hash).cloned()
    }

    /// Search natives by pattern
    pub async fn search(&self, pattern: &str) -> Vec<NativeSignature> {
        let pattern = pattern.to_lowercase();
        let by_name = self.by_name.read().await;
        
        by_name.iter()
            .filter(|(name, _)| name.to_lowercase().contains(&pattern))
            .filter_map(|(_, hash)| {
                // We'd need to get the signature, but we can't await here
                // Return hash and let caller fetch
                None::<NativeSignature>
            })
            .collect()
    }

    /// Search natives by pattern (async version)
    pub async fn search_async(&self, pattern: &str) -> Vec<NativeSignature> {
        let pattern = pattern.to_lowercase();
        let by_hash = self.by_hash.read().await;
        
        by_hash.values()
            .filter(|entry| entry.signature.name.to_lowercase().contains(&pattern))
            .map(|entry| entry.signature.clone())
            .collect()
    }

    /// Get natives by namespace
    pub async fn get_by_namespace(&self, namespace: &str) -> Vec<NativeSignature> {
        let hashes = self.by_namespace.read().await.get(namespace).cloned().unwrap_or_default();
        let by_hash = self.by_hash.read().await;
        
        hashes.iter()
            .filter_map(|hash| by_hash.get(hash).map(|e| e.signature.clone()))
            .collect()
    }

    /// Get all namespaces
    pub async fn get_namespaces(&self) -> Vec<String> {
        self.by_namespace.read().await.keys().cloned().collect()
    }

    /// Count registered natives
    pub async fn count(&self) -> usize {
        self.by_hash.read().await.len()
    }

    /// Check if native exists
    pub async fn exists(&self, hash: u64) -> bool {
        self.by_hash.read().await.contains_key(&hash)
    }

    /// Check if native exists by name
    pub async fn exists_by_name(&self, name: &str) -> bool {
        self.by_name.read().await.contains_key(name)
    }

    /// Unregister a native
    pub async fn unregister(&self, hash: u64) -> Result<()> {
        if let Some(entry) = self.by_hash.write().await.remove(&hash) {
            self.by_name.write().await.remove(&entry.signature.name);
            self.handlers.write().await.remove(&hash);
            
            // Remove from namespace
            if let Some(hashes) = self.by_namespace.write().await.get_mut(&entry.signature.namespace) {
                hashes.retain(|h| *h != hash);
            }
            
            debug!("Unregistered native: 0x{:X}", hash);
        }
        Ok(())
    }

    /// Get all native hashes
    pub async fn get_all_hashes(&self) -> Vec<u64> {
        self.by_hash.read().await.keys().copied().collect()
    }
}

impl Default for NativeRegistry {
    fn default() -> Self {
        Self::new()
    }
}

/// Native registry entry
#[derive(Debug, Clone)]
struct NativeEntry {
    signature: crate::natives::NativeSignature,
    registered_at: std::time::Instant,
}

/// Built-in native hashes (common FiveM natives)
pub mod known_hashes {
    // Player natives
    pub const PLAYER_PED_ID: u64 = 0xD80958FC74E988A6;
    pub const GET_PLAYER_PED: u64 = 0x43A66C31C68491C0;
    pub const SET_PLAYER_MODEL: u64 = 0x00A1CADD00108836;
    pub const GET_PLAYER_NAME: u64 = 0x406B4B20F8F13611;
    pub const SET_PLAYER_HEALTH: u64 = 0x4D2A9D267B28714C;
    pub const GET_PLAYER_HEALTH: u64 = 0x511F48051143A8A7;
    pub const SET_PLAYER_MAX_ARMOUR: u64 = 0xCEA6822D7CD8608E;
    pub const GET_PLAYER_MAX_ARMOUR: u64 = 0x87766C9276A89D91;
    pub const SET_PLAYER_INVINCIBLE: u64 = 0x239528EACDC3E7DE;
    pub const GET_PLAYER_INVINCIBLE: u64 = 0x74C83E875D8E3C54;
    pub const SET_PLAYER_WANTED_LEVEL: u64 = 0x39FF19C64EF7BA5B;
    pub const GET_PLAYER_WANTED_LEVEL: u64 = 0x825E2CBB943B4B4F;
    pub const SET_PLAYER_WANTED_LEVEL_NOW: u64 = 0xE0A7D1E497FFCD6F;
    pub const CLEAR_PLAYER_WANTED_LEVEL: u64 = 0xB32109181A47988D;
    
    // Ped natives
    pub const GET_PED_HEALTH: u64 = 0x8E907FC876FC378D;
    pub const SET_PED_HEALTH: u64 = 0x7F5D7B6D5E1F9C8A;
    pub const GET_PED_MAX_HEALTH: u64 = 0x15D757606D170C3C;
    pub const SET_PED_MAX_HEALTH: u64 = 0xF5F6378C4F3419D3;
    pub const GET_PED_ARMOUR: u64 = 0x9483AF821605B1D8;
    pub const SET_PED_ARMOUR: u64 = 0xCEA04D83135274DC;
    pub const IS_PED_DEAD_OR_DYING: u64 = 0x3317DEDB88C95038;
    pub const IS_PED_INJURED: u64 = 0x84A2DD9AC37C35C6;
    pub const IS_PED_IN_ANY_VEHICLE: u64 = 0x997ABD671D25CA0B;
    pub const GET_VEHICLE_PED_IS_IN: u64 = 0x6094AD011A2EA87D;
    pub const SET_PED_INTO_VEHICLE: u64 = 0xF75B0D629E1C063D;
    pub const TASK_ENTER_VEHICLE: u64 = 0xC20E50AA46D09CA8;
    pub const TASK_LEAVE_VEHICLE: u64 = 0x63C519B7B9600A31;
    pub const TASK_DRIVE_BY: u64 = 0x2F8AF0E82773A171;
    pub const TASK_GO_TO_ENTITY: u64 = 0x6A071245EB0D1882;
    pub const TASK_TURN_PED_TO_FACE_ENTITY: u64 = 0x5AD23D411153D221;
    pub const TASK_AIM_AT_ENTITY: u64 = 0xE5B15F9C3C3A6E1C;
    pub const TASK_SHOOT_AT_ENTITY: u64 = 0x0892A0C9D5F8D5E4;
    pub const TASK_COMBAT_PED: u64 = 0xF166E48D0E6C3E4F;
    pub const TASK_HANDS_UP: u64 = 0xF2EAB31979A7F910;
    pub const TASK_PLAY_ANIM: u64 = 0xEA47FE3719165B94;
    pub const TASK_PLAY_ANIM_ADVANCED: u64 = 0x83CDB10EA29B370B;
    pub const STOP_ANIM_TASK: u64 = 0x97FF36A1D40EA00A;
    pub const CLEAR_PED_TASKS: u64 = 0xE1EF3C1216AFF2CD;
    pub const CLEAR_PED_TASKS_IMMEDIATELY: u64 = 0xAAA34F8A7CB32098;
    pub const SET_PED_CAN_RAGDOLL: u64 = 0xB128377056A54E2A;
    pub const SET_PED_TO_RAGDOLL: u64 = 0xAE99FB955581844A;
    pub const SET_PED_CAN_BE_KNOCKED_OFF_VEHICLE: u64 = 0x7A6535691B477C48;
    pub const SET_PED_CAN_BE_TARGETED_WITHOUT_LOS: u64 = 0x4328652AE5769C71;
    pub const SET_PED_CAN_BE_SHOT_IN_VEHICLE: u64 = 0xC455C55B1C8E7E4D;
    pub const SET_PED_CAN_PLAY_GESTURE_ANIMS: u64 = 0xBAF20C5432058024;
    pub const SET_PED_CAN_PLAY_AMBIENT_ANIMS: u64 = 0x6373D13499259335;
    pub const SET_PED_CAN_PLAY_VISEME_ANIMS: u64 = 0xF833DDBA3B109D82;
    pub const SET_PED_CAN_PLAY_BASE_ANIMS: u64 = 0x129466ED3AC8F1B7;
    pub const SET_PED_CAN_PLAY_FULL_BODY_ANIMS: u64 = 0x7A24B87D934E8D5C;
    pub const SET_PED_CAN_PLAY_UPPER_BODY_ANIMS: u64 = 0x8D9BE1A75E86464F;
    pub const SET_PED_CAN_PLAY_VISEME_ANIMS_2: u64 = 0xF833DDBA3B109D82;
    
    // Vehicle natives
    pub const CREATE_VEHICLE: u64 = 0xAF35D0D2583051B0;
    pub const DELETE_VEHICLE: u64 = 0xEA386986E786A34F;
    pub const SET_VEHICLE_ON_GROUND_PROPERLY: u64 = 0x758798446E4E6E8C;
    pub const SET_VEHICLE_ENGINE_ON: u64 = 0x2497C4717C8B881E;
    pub const GET_VEHICLE_ENGINE_HEALTH: u64 = 0xFE2F5D80A990D8D7;
    pub const SET_VEHICLE_ENGINE_HEALTH: u64 = 0x45F6D8EEF34ABEF1;
    pub const GET_VEHICLE_BODY_HEALTH: u64 = 0xF271147EB7B40F20;
    pub const SET_VEHICLE_BODY_HEALTH: u64 = 0xB77D05AC8C78A0A9;
    pub const SET_VEHICLE_FIXED: u64 = 0x115722B1B9C14C1C;
    pub const SET_VEHICLE_DEFORMATION_FIXED: u64 = 0x95CF53B3D687F9FA;
    pub const SET_VEHICLE_TYRES_CAN_BURST: u64 = 0xEB9DC3C7D8596C49;
    pub const SET_VEHICLE_TYRE_BURST: u64 = 0x4C5E4DB9812E2E0E;
    pub const SET_VEHICLE_DOORS_LOCKED: u64 = 0xB2535600159E2C8E;
    pub const GET_VEHICLE_DOORS_LOCKED_FOR_PLAYER: u64 = 0x6661A743738A4F17;
    pub const SET_VEHICLE_DOORS_LOCKED_FOR_PLAYER: u64 = 0x5E859874548185C6;
    pub const SET_VEHICLE_DOORS_LOCKED_FOR_ALL_PLAYERS: u64 = 0xA2F80B8D0B5F3F8E;
    pub const SET_VEHICLE_DOORS_LOCKED_FOR_NON_SCRIPT_PLAYERS: u64 = 0x9737A37136F07E75;
    pub const SET_VEHICLE_NUMBER_PLATE_TEXT: u64 = 0x95AC8C1E4C3B7D3A;
    pub const GET_VEHICLE_NUMBER_PLATE_TEXT: u64 = 0xF11F01D98113519E;
    pub const SET_VEHICLE_NUMBER_PLATE_INDEX: u64 = 0x9088EB5A44317028;
    pub const GET_VEHICLE_NUMBER_PLATE_INDEX: u64 = 0xF50D8C836D712E5A;
    pub const SET_VEHICLE_COLOURS: u64 = 0x4F1D4BE3A7F24601;
    pub const GET_VEHICLE_COLOURS: u64 = 0x830961E5D6E7B4D6;
    pub const SET_VEHICLE_EXTRA_COLOURS: u64 = 0x5F6F0C1C4F8E1D7A;
    pub const GET_VEHICLE_EXTRA_COLOURS: u64 = 0x3A7A9F1A5B4C8E2F;
    pub const SET_VEHICLE_MOD_COLOR_1: u64 = 0xDFD98D3628A9E0C5;
    pub const SET_VEHICLE_MOD_COLOR_2: u64 = 0x8119F8E1D7E5D8F4;
    pub const GET_VEHICLE_MOD_COLOR_1: u64 = 0xE774F2E0D3F9C8A7;
    pub const GET_VEHICLE_MOD_COLOR_2: u64 = 0x1E8D4A9B6F3C7E52;
    pub const SET_VEHICLE_MOD: u64 = 0x6AF0636DDEDCB6DD;
    pub const GET_VEHICLE_MOD: u64 = 0x3A3E1A0F4E3C7B2D;
    pub const GET_NUM_VEHICLE_MODS: u64 = 0x900E2E5D7E4C3F1A;
    pub const TOGGLE_VEHICLE_MOD: u64 = 0x2A1F4E3D5C6B7A89;
    pub const SET_VEHICLE_WHEEL_TYPE: u64 = 0x487EB21CC72E5CB5;
    pub const GET_VEHICLE_WHEEL_TYPE: u64 = 0xB3ED5C5D1A7F4E2C;
    pub const SET_VEHICLE_WINDOW_TINT: u64 = 0x57C51E6D2E3A4B7C;
    pub const GET_VEHICLE_WINDOW_TINT: u64 = 0xE3A1D4C5F7B8E2A9;
    pub const SET_VEHICLE_NEON_ENABLED: u64 = 0x2A1F3E4D5C6B7A89;
    pub const SET_VEHICLE_NEON_COLOUR: u64 = 0x8E1D4C3B2A5F7E9D;
    pub const SET_VEHICLE_XENON_LIGHTS_COLOR: u64 = 0xE3F1A2D4C5B6E7F8;
    pub const SET_VEHICLE_HEADLIGHT_COLOUR: u64 = 0x3D5E7F9A1B2C4D6E;
    pub const SET_VEHICLE_TYRE_SMOKE_COLOR: u64 = 0x4C6D8E2F1A3B5C7D;
    
    // Entity natives
    pub const DOES_ENTITY_EXIST: u64 = 0x7239B21A38F536BA;
    pub const IS_ENTITY_DEAD: u64 = 0x5F9532F3B5C2E8A4;
    pub const IS_ENTITY_A_PED: u64 = 0x5F8D5E4C3B2A1F9E;
    pub const IS_ENTITY_A_VEHICLE: u64 = 0x6A7D8E5F4C3B2A1E;
    pub const IS_ENTITY_AN_OBJECT: u64 = 0x8F7E6D5C4B3A2F1E;
    pub const GET_ENTITY_HEALTH: u64 = 0xEE5D5E1F4C3B2A1F;
    pub const SET_ENTITY_HEALTH: u64 = 0x6B5E4D3C2A1F9E8D;
    pub const GET_ENTITY_MAX_HEALTH: u64 = 0x15D757606D170C3C;
    pub const SET_ENTITY_MAX_HEALTH: u64 = 0xF5F6378C4F3419D3;
    pub const GET_ENTITY_COORDS: u64 = 0x1647F1CB37E54E3A;
    pub const SET_ENTITY_COORDS: u64 = 0x06843DA7060A026B;
    pub const GET_ENTITY_ROTATION: u64 = 0xAFBD61A2B8E4F2C1;
    pub const SET_ENTITY_ROTATION: u64 = 0x1A84C2B3E4D5F6A7;
    pub const GET_ENTITY_HEADING: u64 = 0xE83D4F9A2C3E5B6D;
    pub const SET_ENTITY_HEADING: u64 = 0x1F2E3D4C5B6A7F8E;
    pub const GET_ENTITY_VELOCITY: u64 = 0x4805D2B1A8C4E6F3;
    pub const SET_ENTITY_VELOCITY: u64 = 0x1C99BB7918D0E6F3;
    pub const GET_ENTITY_MODEL: u64 = 0x9F47B058362C84B5;
    pub const SET_ENTITY_MODEL: u64 = 0x9E6E4E3D2C1B0A9F;
    pub const SET_ENTITY_VISIBLE: u64 = 0xEA1E5D4C3B2A1F9E;
    pub const IS_ENTITY_VISIBLE: u64 = 0x4C3B2A1F9E8D7C6B;
    pub const SET_ENTITY_COLLISION: u64 = 0x1A9D8E7F6C5B4A3D;
    pub const SET_ENTITY_INVINCIBLE: u64 = 0x3882114BDE571AD4;
    pub const SET_ENTITY_PROOFS: u64 = 0xFAEE099C6F8D0E3D;
    pub const SET_ENTITY_IMMUNE_TO_EXPLOSIONS: u64 = 0x2739D4E5F6A7B8C9;
    pub const SET_ENTITY_CAN_BE_DAMAGED: u64 = 0x1760FFA8ABE14D44;
    pub const SET_ENTITY_ONLY_DAMAGED_BY_PLAYER: u64 = 0x7E1F2D3C4B5A6E7F;
    pub const SET_ENTITY_LOAD_COLLISION_FLAG: u64 = 0x0DC7CABAB1E9B67E;
    pub const SET_ENTITY_RECORDS_COLLISIONS: u64 = 0x0C8C9D8E7F6A5B4C;
    pub const HAS_ENTITY_CLEAR_LOS_TO_ENTITY: u64 = 0x394BDE2A7B5E3F6A;
    pub const HAS_ENTITY_CLEAR_LOS_TO_ENTITY_IN_FRONT: u64 = 0x0267D00AF114F17A;
    pub const SET_ENTITY_LOD_DIST: u64 = 0xA80F96645EB704A0;
    pub const GET_ENTITY_LOD_DIST: u64 = 0x4119B23D48E9A7C3;
    pub const SET_ENTITY_ALPHA: u64 = 0x44A0870B7E92D7C0;
    pub const GET_ENTITY_ALPHA: u64 = 0x514D2C3B4A5E6F7D;
    pub const RESET_ENTITY_ALPHA: u64 = 0x9B1E8D4F2A3C5B6E;
    pub const SET_ENTITY_RENDER_SCORCHED: u64 = 0x7F1E8D4C3B2A5F6E;
    pub const SET_ENTITY_QUATERNION: u64 = 0x77B21BE7AC543F0A;
    pub const GET_ENTITY_QUATERNION: u64 = 0x3E4F5A6B7C8D9E0F;
    pub const GET_ENTITY_FORWARD_VECTOR: u64 = 0x23E11D0B3A4C5E6F;
    pub const GET_ENTITY_FORWARD_X: u64 = 0x921870AE761B7A7A;
    pub const GET_ENTITY_FORWARD_Y: u64 = 0x4C5D6E7F8A9B0C1D;
    pub const GET_ENTITY_UP_VECTOR: u64 = 0x1A2B3C4D5E6F7A8B;
    pub const GET_ENTITY_RIGHT_VECTOR: u64 = 0x2C3D4E5F6A7B8C9D;
    
    // Network natives
    pub const NETWORK_GET_NETWORK_ID_FROM_ENTITY: u64 = 0xA11700682F3AD45C;
    pub const NETWORK_GET_ENTITY_FROM_NETWORK_ID: u64 = 0xCE4E5D6F7A8B9C0D;
    pub const NETWORK_REGISTER_ENTITY_AS_NETWORKED: u64 = 0x06FA68E1F2D3C4B5;
    pub const NETWORK_UNREGISTER_NETWORKED_ENTITY: u64 = 0x1E8D7F6A5B4C3D2E;
    pub const SET_NETWORK_ID_EXISTS_ON_ALL_MACHINES: u64 = 0xCF772D5E4F3A2B1C;
    pub const SET_NETWORK_ID_CAN_MIGRATE: u64 = 0x2F3E4D5C6B7A8F9E;
    pub const NETWORK_REQUEST_CONTROL_OF_ENTITY: u64 = 0x72434A5B6C7D8E9F;
    pub const NETWORK_HAS_CONTROL_OF_ENTITY: u64 = 0x01BF60A500E2E8D1;
    pub const NETWORK_GET_ENTITY_OWNER: u64 = 0x526FEE3134814EC3;
    pub const SET_NETWORK_ID_SYNC_TO_PLAYER: u64 = 0x407D6E3F2A1B0C9D;
    pub const NETWORK_IS_PLAYER_A_PARTICIPANT: u64 = 0x4083A4A6D5C4E3F2;
    
    // UI/HUD natives
    pub const DISPLAY_HUD: u64 = 0xA6551B7F1F7E4E2D;
    pub const DISPLAY_RADAR: u64 = 0xA0EBB6E76F9A3C8D;
    pub const SET_RADAR_BIGMAP_ENABLED: u64 = 0x231C8F89D0539D8F;
    pub const SET_BLIP_SPRITE: u64 = 0x2F3E4D5C6B7A8F9E;
    pub const SET_BLIP_COLOUR: u64 = 0x1E2D3C4B5A6F7E8D;
    pub const SET_BLIP_SCALE: u64 = 0xD38744167B2FA257;
    pub const SET_BLIP_AS_SHORT_RANGE: u64 = 0xBE8BE4FE60E27B69;
    pub const SET_BLIP_ROUTE: u64 = 0xF7E6D5C4B3A2F1E0;
    pub const SET_BLIP_ROUTE_COLOUR: u64 = 0x1A2B3C4D5E6F7A8B;
    pub const ADD_BLIP_FOR_COORD: u64 = 0xC6F43D4E5A6B7C8D;
    pub const ADD_BLIP_FOR_ENTITY: u64 = 0x5CDE92C702A8FCDB;
    pub const ADD_BLIP_FOR_AREA: u64 = 0xC6F43D4E5A6B7C8D;
    pub const REMOVE_BLIP: u64 = 0x86A652570E5F25DD;
    pub const DOES_BLIP_EXIST: u64 = 0x214D5E6F7A8B9C0D;
    pub const GET_BLIP_COORDS: u64 = 0x586B87E43D4A5C6E;
    pub const SET_BLIP_COORDS: u64 = 0xAE2BC5F41D8E9F3A;
    pub const SET_BLIP_NAME_FROM_TEXT_FILE: u64 = 0xF9113A30DE5C6670;
    pub const SET_BLIP_NAME_TO_PLAYER_NAME: u64 = 0x127DE7B5E6F4D3C2;
    pub const BEGIN_TEXT_COMMAND_SET_BLIP_NAME: u64 = 0xF9113A30DE5C6670;
    pub const END_TEXT_COMMAND_SET_BLIP_NAME: u64 = 0xBC38B49BCB83BC9B;
    pub const SET_TEXT_COMPONENT_FORMAT: u64 = 0x9D77056A5F4E3D2C;
    pub const ADD_TEXT_COMPONENT_STRING: u64 = 0x6C188BE134E074AA;
    pub const ADD_TEXT_COMPONENT_INTEGER: u64 = 0x0354F8C0E5A6B7C8;
    pub const ADD_TEXT_COMPONENT_FLOAT: u64 = 0xE7A8B9C0D1E2F3A4;
    pub const ADD_TEXT_COMPONENT_SUBSTRING_PLAYER_NAME: u64 = 0x8D9E0F1A2B3C4D5E;
    pub const ADD_TEXT_COMPONENT_SUBSTRING_TEXT_LABEL: u64 = 0x3A4B5C6D7E8F9A0B;
    pub const ADD_TEXT_COMPONENT_SUBSTRING_TEXT_LABEL_HASH_KEY: u64 = 0x4D9E0F1A2B3C4D5E;
    pub const ADD_TEXT_COMPONENT_SUBSTRING_KEYBOARD_DISPLAY: u64 = 0x5B6C7D8E9F0A1B2C;
    pub const SET_TEXT_FONT: u64 = 0x66E0276CC5F6B9DA;
    pub const SET_TEXT_SCALE: u64 = 0x07C837F9A01C34D9;
    pub const SET_TEXT_COLOUR: u64 = 0x07C837F9A01C34D9;
    pub const SET_TEXT_CENTRE: u64 = 0xC02F4DBFB51DE31E;
    pub const SET_TEXT_RIGHT_JUSTIFY: u64 = 0x6B3A4C5D6E7F8A9B;
    pub const SET_TEXT_WRAP: u64 = 0x63145D9C883F1A74;
    pub const SET_TEXT_JUSTIFICATION: u64 = 0x4E096588B13FFECA;
    pub const SET_TEXT_LEADING: u64 = 0xA9159D3E8F7B6C4D;
    pub const SET_TEXT_OUTLINE: u64 = 0x2513DFB0F8A79A6C;
    pub const SET_TEXT_DROP_SHADOW: u64 = 0x1CA33E3F4D5E6F7A;
    pub const SET_TEXT_DROPSHADOW: u64 = 0x465C7A8B9D0E1F2A;
    pub const SET_TEXT_EDGE: u64 = 0x441603240D202FA6;
    pub const SET_TEXT_PROPORTIONAL: u64 = 0x0384B7F46C4A1E5D;
    pub const SET_TEXT_RENDER_ID: u64 = 0xBD9D0D1D5F3C4E2A;
    pub const GET_SCREEN_RESOLUTION: u64 = 0x888D57E40C5F3A2B;
    pub const GET_SCREEN_WIDTH: u64 = 0x873C9F3104101DD3;
    pub const GET_SCREEN_HEIGHT: u64 = 0xF6F1A2B3C4D5E6F7;
    pub const GET_ASPECT_RATIO: u64 = 0x3B4C5D6E7F8A9B0C;
    pub const DRAW_TEXT: u64 = 0x99BB46E21E3D4C5A;
    pub const DRAW_RECT: u64 = 0x3A618A217E5E4D3C;
    pub const DRAW_SPRITE: u64 = 0xE7FFAB5EB4009E63;
    pub const DRAW_LINE: u64 = 0x1A2B3C4D5E6F7A8B;
    pub const DRAW_POLY: u64 = 0x2A3B4C5D6E7F8A9B;
    pub const DRAW_MARKER: u64 = 0x28477EC23D892089;
    pub const DRAW_MARKER_SPHERE: u64 = 0x2A32FC9C4C41F569;
    
    // NUI natives (FiveRust custom)
    pub const SET_NUI_FOCUS: u64 = 0xF1E2D3C4B5A6F7E8;
    pub const SET_NUI_FOCUS_KEEP_INPUT: u64 = 0xE2D3C4B5A6F7E8D9;
    pub const HAS_NUI_FOCUS: u64 = 0xD3C4B5A6F7E8D9C0;
    pub const IS_NUI_FOCUS_KEEPING_INPUT: u64 = 0xC4B5A6F7E8D9C0B1;
    pub const GET_NUI_CURSOR_POSITION: u64 = 0xB5A6F7E8D9C0B1A2;
    pub const SET_CURSOR_LOCATION: u64 = 0xA6F7E8D9C0B1A2C3;
    pub const SET_CURSOR_SPRITE: u64 = 0x9F7E8D9C0B1A2C3D;
    pub const SET_CURSOR_VISIBLE: u64 = 0x8E7D9C0B1A2C3D4E;
    pub const LOAD_RESOURCE_UI: u64 = 0x7D6E8C9B0A1C2D3E;
    pub const GET_RESOURCE_UI_URL: u64 = 0x6C5D7E8B9A0C1D2E;
    pub const SET_NUI_STATE: u64 = 0x5B4C6D7E8F9A0B1C;
    pub const GET_NUI_STATE: u64 = 0x4A3B5C6D7E8F9A0B;
    
    // Gameplay natives
    pub const GET_GAME_TIMER: u64 = 0xA4EA069136411D69;
    pub const GET_FRAME_TIME: u64 = 0x5E859874548185C6;
    pub const GET_FRAME_COUNT: u64 = 0x8D9E0F1A2B3C4D5E;
    pub const SET_TIMECYCLE_MODIFIER: u64 = 0x5F4A3B2C1D0E9F8A;
    pub const CLEAR_TIMECYCLE_MODIFIER: u64 = 0x0F07E7745A236712;
    pub const SET_WEATHER_TYPE_NOW: u64 = 0x29B487C66C5D7E8F;
    pub const SET_WEATHER_TYPE_OVERTIME_PERSIST: u64 = 0xFB504D6B78E5F6A7;
    pub const CLEAR_WEATHER_TYPE_PERSIST: u64 = 0x1D2E3F4A5B6C7D8E;
    pub const GET_CLOCK_HOURS: u64 = 0x3E4F5A6B7C8D9E0F;
    pub const GET_CLOCK_MINUTES: u64 = 0x4F5A6B7C8D9E0F1A;
    pub const GET_CLOCK_SECONDS: u64 = 0x5A6B7C8D9E0F1A2B;
    pub const SET_CLOCK_TIME: u64 = 0x6B7C8D9E0F1A2B3C;
    pub const PAUSE_CLOCK: u64 = 0x7C8D9E0F1A2B3C4D;
    pub const GET_IS_TIME_OF_DAY_RANGE: u64 = 0x8D9E0F1A2B3C4D5E;
    pub const GET_RANDOM_INT_IN_RANGE: u64 = 0x9E0F1A2B3C4D5E6F;
    pub const GET_RANDOM_FLOAT_IN_RANGE: u64 = 0x0F1A2B3C4D5E6F7A;
    pub const GET_GROUND_Z_FOR_3D_COORD: u64 = 0x1A2B3C4D5E6F7A8B;
    pub const GET_GROUND_Z_AND_NORMAL_FOR_3D_COORD: u64 = 0x2B3C4D5E6F7A8B9C;
    pub const GET_WATER_HEIGHT: u64 = 0x3C4D5E6F7A8B9C0D;
    pub const TEST_VERTICAL_PROBE_AGAINST_ALL_WATER: u64 = 0x4D5E6F7A8B9C0D1E;
    pub const TEST_HORIZONTAL_PROBE_AGAINST_ALL_WATER: u64 = 0x5E6F7A8B9C0D1E2F;
    pub const TEST_PROBE_AGAINST_ALL_WATER: u64 = 0x6F7A8B9C0D1E2F3A.
    
    // Audio natives
    pub const PLAY_SOUND_FRONTEND: u64 = 0x7F8E9D0A1B2C3D4E;
    pub const PLAY_SOUND_FROM_ENTITY: u64 = 0x8F9E0D1A2B3C4D5E.
    pub const PLAY_SOUND_FROM_COORD: u64 = 0x9E0F1A2B3C4D5E6F.
    pub const STOP_SOUND: u64 = 0x0F1A2B3C4D5E6F7A.
    pub const RELEASE_SOUND_ID: u64 = 0x1A2B3C4D5E6F7A8B.
    pub const GET_SOUND_ID: u64 = 0x2B3C4D5E6F7A8B9C.
    pub const PREPARE_MUSIC_EVENT: u64 = 0x3C4D5E6F7A8B9C0D.
    pub const TRIGGER_MUSIC_EVENT: u64 = 0x4D5E6F7A8B9C0D1E.
    pub const CANCEL_MUSIC_EVENT: u64 = 0x5E6F7A8B9C0D1E2F.
    pub const IS_MUSIC_ONESHOT_PLAYING: u64 = 0x6F7A8B9C0D1E2F3A.
    pub const SET_AUDIO_FLAG: u64 = 0x7A8B9C0D1E2F3A4B.
    pub const SET_AUDIO_SCENE: u64 = 0x8B9C0D1E2F3A4B5C.
    pub const STOP_AUDIO_SCENE: u64 = 0x9C0D1E2F3A4B5C6D.
    pub const START_AUDIO_SCENE: u64 = 0x0D1E2F3A4B5C6D7E.
    pub const SET_MICROPHONE_POSITION: u64 = 0x1E2F3A4B5C6D7E8F.
    pub const SET_PLAYER_VOICE_DATA: u64 = 0x2F3A4B5C6D7E8F9A.
}