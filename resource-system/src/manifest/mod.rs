//! Resource Manifest - Parsing and validation of fxmanifest.lua / resource.toml

use std::path::PathBuf;
use anyhow::Result;
use tracing::{debug, warn};
use serde::{Deserialize, Serialize};
use mlua::{Lua, Table, Value as LuaValue};

use crate::{ResourceMetadata, Dependency, GameType, ScriptType, FileType};

/// Resource Manifest
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Manifest {
    pub metadata: ResourceMetadata,
    pub files: FileManifest,
    pub scripts: ScriptManifest,
    pub ui: UiManifest,
    pub data: DataManifest,
    pub exports: Vec<String>,
    pub events: Vec<EventManifest>,
    pub permissions: PermissionManifest,
    pub config: ConfigManifest,
    pub build: BuildManifest,
}

impl Manifest {
    /// Load manifest from resource directory
    pub async fn load(path: &PathBuf) -> Result<Self> {
        // Try fxmanifest.lua first (FiveM compatibility)
        let fxmanifest = path.join("fxmanifest.lua");
        let resource_toml = path.join("resource.toml");
        let resource_ron = path.join("resource.ron");
        
        if fxmanifest.exists() {
            Self::load_fxmanifest(&fxmanifest).await
        } else if resource_toml.exists() {
            Self::load_toml(&resource_toml).await
        } else if resource_ron.exists() {
            Self::load_ron(&resource_ron).await
        } else {
            Err(anyhow::anyhow!("No manifest found in: {}", path.display()))
        }
    }

    /// Load fxmanifest.lua (FiveM compatible)
    async fn load_fxmanifest(path: &PathBuf) -> Result<Self> {
        let lua = Lua::new();
        let content = tokio::fs::read_to_string(path).await?;
        
        // Execute manifest in sandboxed environment
        lua.load(&content).exec().await?;
        
        let globals = lua.globals();
        
        // Extract metadata
        let metadata = Self::extract_metadata(&globals)?;
        
        // Extract file lists
        let files = Self::extract_files(&globals)?;
        let scripts = Self::extract_scripts(&globals)?;
        let ui = Self::extract_ui(&globals)?;
        let data = Self::extract_data(&globals)?;
        let exports = Self::extract_exports(&globals)?;
        let events = Self::extract_events(&globals)?;
        let permissions = Self::extract_permissions(&globals)?;
        let config = Self::extract_config(&globals)?;
        let build = Self::extract_build(&globals)?;
        
        Ok(Self {
            metadata,
            files,
            scripts,
            ui,
            data,
            exports,
            events,
            permissions,
            config,
            build,
        })
    }

    /// Load resource.toml
    async fn load_toml(path: &PathBuf) -> Result<Self> {
        let content = tokio::fs::read_to_string(path).await?;
        let manifest: TomlManifest = toml::from_str(&content)?;
        Ok(manifest.into())
    }

    /// Load resource.ron
    async fn load_ron(path: &PathBuf) -> Result<Self> {
        let content = tokio::fs::read_to_string(path).await?;
        let manifest: RonManifest = ron::from_str(&content)?;
        Ok(manifest.into())
    }

    // Lua extraction helpers
    fn extract_metadata(globals: &Table) -> Result<ResourceMetadata> {
        let name = globals.get::<_, String>("resource_name").unwrap_or_default();
        let version = globals.get::<_, String>("resource_version").unwrap_or_else(|_| "1.0.0".to_string());
        let author = globals.get::<_, String>("resource_author").ok();
        let description = globals.get::<_, String>("resource_description").ok();
        let repository = globals.get::<_, String>("resource_repository").ok();
        let license = globals.get::<_, String>("resource_license").ok();
        
        let game_str = globals.get::<_, String>("game").unwrap_or_else(|_| "gta5".to_string());
        let game = match game_str.to_lowercase().as_str() {
            "gta5" => GameType::Gta5,
            "rdr2" => GameType::Rdr2,
            _ => GameType::Common,
        };
        
        let api_version = globals.get::<_, String>("api_version").unwrap_or_else(|_| "1.0.0".to_string());
        
        // Dependencies
        let deps_table: Option<Table> = globals.get("dependencies").ok();
        let mut dependencies = Vec::new();
        if let Some(deps) = deps_table {
            for pair in deps.pairs::<String, LuaValue>() {
                let (name, value) = pair?;
                let dep = if let Ok(version) = LuaValue::as_str(&value) {
                    Dependency { name, version: Some(version.to_string()), optional: false, repository: None }
                } else if let Ok(table) = LuaValue::as_table(&value) {
                    let version = table.get("version").ok();
                    let optional = table.get("optional").unwrap_or(false);
                    let repository = table.get("repository").ok();
                    Dependency { name, version, optional, repository }
                } else {
                    Dependency { name, version: None, optional: false, repository: None }
                };
                dependencies.push(dep);
            }
        }
        
        Ok(ResourceMetadata {
            name,
            version,
            author,
            description,
            repository,
            license,
            game,
            api_version,
            dependencies,
            provides: Vec::new(),
            tags: Vec::new(),
        })
    }

    fn extract_files(globals: &Table) -> Result<FileManifest> {
        let mut files = FileManifest::default();
        
        // client_files
        if let Ok(table) = globals.get::<_, Table>("client_files") {
            for pair in table.pairs::<String, LuaValue>() {
                let (_, value) = pair?;
                if let Ok(path) = LuaValue::as_str(&value) {
                    files.client.push(path.to_string());
                }
            }
        }
        
        // server_files
        if let Ok(table) = globals.get::<_, Table>("server_files") {
            for pair in table.pairs::<String, LuaValue>() {
                let (_, value) = pair?;
                if let Ok(path) = LuaValue::as_str(&value) {
                    files.server.push(path.to_string());
                }
            }
        }
        
        // shared_files
        if let Ok(table) = globals.get::<_, Table>("shared_files") {
            for pair in table.pairs::<String, LuaValue>() {
                let (_, value) = pair?;
                if let Ok(path) = LuaValue::as_str(&value) {
                    files.shared.push(path.to_string());
                }
            }
        }
        
        // files (generic)
        if let Ok(table) = globals.get::<_, Table>("files") {
            for pair in table.pairs::<String, LuaValue>() {
                let (_, value) = pair?;
                if let Ok(path) = LuaValue::as_str(&value) {
                    files.other.push(path.to_string());
                }
            }
        }
        
        Ok(files)
    }

    fn extract_scripts(globals: &Table) -> Result<ScriptManifest> {
        let mut scripts = ScriptManifest::default();
        
        // client_scripts
        if let Ok(table) = globals.get::<_, Table>("client_scripts") {
            for pair in table.pairs::<String, LuaValue>() {
                let (_, value) = pair?;
                if let Ok(path) = LuaValue::as_str(&value) {
                    scripts.client.push(ScriptEntry {
                        path: path.to_string(),
                        script_type: Self::detect_script_type(path),
                        entry_point: None,
                    });
                }
            }
        }
        
        // server_scripts
        if let Ok(table) = globals.get::<_, Table>("server_scripts") {
            for pair in table.pairs::<String, LuaValue>() {
                let (_, value) = pair?;
                if let Ok(path) = LuaValue::as_str(&value) {
                    scripts.server.push(ScriptEntry {
                        path: path.to_string(),
                        script_type: Self::detect_script_type(path),
                        entry_point: None,
                    });
                }
            }
        }
        
        // shared_scripts
        if let Ok(table) = globals.get::<_, Table>("shared_scripts") {
            for pair in table.pairs::<String, LuaValue>() {
                let (_, value) = pair?;
                if let Ok(path) = LuaValue::as_str(&value) {
                    scripts.shared.push(ScriptEntry {
                        path: path.to_string(),
                        script_type: Self::detect_script_type(path),
                        entry_point: None,
                    });
                }
            }
        }
        
        Ok(scripts)
    }

    fn extract_ui(globals: &Table) -> Result<UiManifest> {
        let mut ui = UiManifest::default();
        
        // ui_page
        if let Ok(page) = globals.get::<_, String>("ui_page") {
            ui.page = Some(page);
        }
        
        // ui_files
        if let Ok(table) = globals.get::<_, Table>("ui_files") {
            for pair in table.pairs::<String, LuaValue>() {
                let (_, value) = pair?;
                if let Ok(path) = LuaValue::as_str(&value) {
                    ui.files.push(path.to_string());
                }
            }
        }
        
        Ok(ui)
    }

    fn extract_data(globals: &Table) -> Result<DataManifest> {
        let mut data = DataManifest::default();
        
        // data_file
        if let Ok(table) = globals.get::<_, Table>("data_file") {
            for pair in table.pairs::<String, LuaValue>() {
                let (type_name, value) = pair?;
                if let Ok(path) = LuaValue::as_str(&value) {
                    data.files.push(DataEntry {
                        file_type: type_name,
                        path: path.to_string(),
                    });
                }
            }
        }
        
        Ok(data)
    }

    fn extract_exports(globals: &Table) -> Result<Vec<String>> {
        let mut exports = Vec::new();
        
        // client_exports
        if let Ok(table) = globals.get::<_, Table>("client_exports") {
            for pair in table.pairs::<String, LuaValue>() {
                let (_, value) = pair?;
                if let Ok(name) = LuaValue::as_str(&value) {
                    exports.push(name.to_string());
                }
            }
        }
        
        // server_exports
        if let Ok(table) = globals.get::<_, Table>("server_exports") {
            for pair in table.pairs::<String, LuaValue>() {
                let (_, value) = pair?;
                if let Ok(name) = LuaValue::as_str(&value) {
                    exports.push(name.to_string());
                }
            }
        }
        
        // exports (generic)
        if let Ok(table) = globals.get::<_, Table>("exports") {
            for pair in table.pairs::<String, LuaValue>() {
                let (_, value) = pair?;
                if let Ok(name) = LuaValue::as_str(&value) {
                    exports.push(name.to_string());
                }
            }
        }
        
        Ok(exports)
    }

    fn extract_events(globals: &Table) -> Result<Vec<EventManifest>> {
        let mut events = Vec::new();
        
        // client_events
        if let Ok(table) = globals.get::<_, Table>("client_events") {
            for pair in table.pairs::<String, LuaValue>() {
                let (_, value) = pair?;
                if let Ok(name) = LuaValue::as_str(&value) {
                    events.push(EventManifest {
                        name: name.to_string(),
                        client: true,
                        server: false,
                        net: false,
                    });
                }
            }
        }
        
        // server_events
        if let Ok(table) = globals.get::<_, Table>("server_events") {
            for pair in table.pairs::<String, LuaValue>() {
                let (_, value) = pair?;
                if let Ok(name) = LuaValue::as_str(&value) {
                    events.push(EventManifest {
                        name: name.to_string(),
                        client: false,
                        server: true,
                        net: false,
                    });
                }
            }
        }
        
        // events (generic)
        if let Ok(table) = globals.get::<_, Table>("events") {
            for pair in table.pairs::<String, LuaValue>() {
                let (_, value) = pair?;
                if let Ok(name) = LuaValue::as_str(&value) {
                    events.push(EventManifest {
                        name: name.to_string(),
                        client: true,
                        server: true,
                        net: false,
                    });
                }
            }
        }
        
        Ok(events)
    }

    fn extract_permissions(globals: &Table) -> Result<PermissionManifest> {
        let mut perms = PermissionManifest::default();
        
        // client_permissions
        if let Ok(table) = globals.get::<_, Table>("client_permissions") {
            for pair in table.pairs::<String, LuaValue>() {
                let (_, value) = pair?;
                if let Ok(perm) = LuaValue::as_str(&value) {
                    perms.client.push(perm.to_string());
                }
            }
        }
        
        // server_permissions
        if let Ok(table) = globals.get::<_, Table>("server_permissions") {
            for pair in table.pairs::<String, LuaValue>() {
                let (_, value) = pair?;
                if let Ok(perm) = LuaValue::as_str(&value) {
                    perms.server.push(perm.to_string());
                }
            }
        }
        
        Ok(perms)
    }

    fn extract_config(globals: &Table) -> Result<ConfigManifest> {
        let mut config = ConfigManifest::default();
        
        // config_file
        if let Ok(table) = globals.get::<_, Table>("config_file") {
            for pair in table.pairs::<String, LuaValue>() {
                let (_, value) = pair?;
                if let Ok(path) = LuaValue::as_str(&value) {
                    config.files.push(path.to_string());
                }
            }
        }
        
        // convar
        if let Ok(table) = globals.get::<_, Table>("convar") {
            for pair in table.pairs::<String, LuaValue>() {
                let (key, value) = pair?;
                if let Ok(val) = LuaValue::as_str(&value) {
                    config.convars.insert(key, val.to_string());
                }
            }
        }
        
        Ok(config)
    }

    fn extract_build(globals: &Table) -> Result<BuildManifest> {
        let mut build = BuildManifest::default();
        
        // build_commands
        if let Ok(table) = globals.get::<_, Table>("build_commands") {
            for pair in table.pairs::<String, LuaValue>() {
                let (_, value) = pair?;
                if let Ok(cmd) = LuaValue::as_str(&value) {
                    build.commands.push(cmd.to_string());
                }
            }
        }
        
        // build_output
        if let Ok(output) = globals.get::<_, String>("build_output") {
            build.output = Some(output);
        }
        
        Ok(build)
    }

    fn detect_script_type(path: &str) -> ScriptType {
        if path.ends_with(".lua") {
            ScriptType::Lua
        } else if path.ends_with(".js") || path.ends_with(".mjs") {
            ScriptType::JavaScript
        } else if path.ends_with(".rs") {
            ScriptType::Rust
        } else if path.ends_with(".cs") {
            ScriptType::CSharp
        } else if path.ends_with(".wasm") {
            ScriptType::Wasm
        } else {
            ScriptType::Lua
        }
    }
}

/// File manifest
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FileManifest {
    pub client: Vec<String>,
    pub server: Vec<String>,
    pub shared: Vec<String>,
    pub other: Vec<String>,
}

/// Script manifest
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ScriptManifest {
    pub client: Vec<ScriptEntry>,
    pub server: Vec<ScriptEntry>,
    pub shared: Vec<ScriptEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScriptEntry {
    pub path: String,
    pub script_type: ScriptType,
    pub entry_point: Option<String>,
}

/// UI manifest
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UiManifest {
    pub page: Option<String>,
    pub files: Vec<String>,
}

/// Data manifest
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DataManifest {
    pub files: Vec<DataEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DataEntry {
    pub file_type: String,
    pub path: String,
}

/// Event manifest
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventManifest {
    pub name: String,
    pub client: bool,
    pub server: bool,
    pub net: bool,
}

/// Permission manifest
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PermissionManifest {
    pub client: Vec<String>,
    pub server: Vec<String>,
}

/// Config manifest
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ConfigManifest {
    pub files: Vec<String>,
    pub convars: std::collections::HashMap<String, String>,
}

/// Build manifest
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BuildManifest {
    pub commands: Vec<String>,
    pub output: Option<String>,
}

/// TOML manifest format
#[derive(Debug, Deserialize)]
struct TomlManifest {
    resource: ResourceMetadata,
    files: Option<FileManifest>,
    scripts: Option<ScriptManifest>,
    ui: Option<UiManifest>,
    data: Option<DataManifest>,
    exports: Option<Vec<String>>,
    events: Option<Vec<EventManifest>>,
    permissions: Option<PermissionManifest>,
    config: Option<ConfigManifest>,
    build: Option<BuildManifest>,
}

impl From<TomlManifest> for Manifest {
    fn from(t: TomlManifest) -> Self {
        Self {
            metadata: t.resource,
            files: t.files.unwrap_or_default(),
            scripts: t.scripts.unwrap_or_default(),
            ui: t.ui.unwrap_or_default(),
            data: t.data.unwrap_or_default(),
            exports: t.exports.unwrap_or_default(),
            events: t.events.unwrap_or_default(),
            permissions: t.permissions.unwrap_or_default(),
            config: t.config.unwrap_or_default(),
            build: t.build.unwrap_or_default(),
        }
    }
}

/// RON manifest format
#[derive(Debug, Deserialize)]
struct RonManifest {
    resource: ResourceMetadata,
    files: Option<FileManifest>,
    scripts: Option<ScriptManifest>,
    ui: Option<UiManifest>,
    data: Option<DataManifest>,
    exports: Option<Vec<String>>,
    events: Option<Vec<EventManifest>>,
    permissions: Option<PermissionManifest>,
    config: Option<ConfigManifest>,
    build: Option<BuildManifest>,
}

impl From<RonManifest> for Manifest {
    fn from(t: RonManifest) -> Self {
        Self {
            metadata: t.resource,
            files: t.files.unwrap_or_default(),
            scripts: t.scripts.unwrap_or_default(),
            ui: t.ui.unwrap_or_default(),
            data: t.data.unwrap_or_default(),
            exports: t.exports.unwrap_or_default(),
            events: t.events.unwrap_or_default(),
            permissions: t.permissions.unwrap_or_default(),
            config: t.config.unwrap_or_default(),
            build: t.build.unwrap_or_default(),
        }
    }
}