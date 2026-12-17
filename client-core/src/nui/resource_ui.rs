//! Resource UI Manager - Handle per-resource NUI files

use std::sync::Arc;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use anyhow::Result;
use tracing::{debug, info, warn};
use tokio::sync::RwLock;
use tokio::fs;

/// Resource UI Manager
pub struct ResourceUiManager {
    resources: Arc<RwLock<HashMap<String, ResourceUi>>>,
    base_paths: Arc<RwLock<Vec<PathBuf>>>,
    // URL scheme handler
    scheme: String,
}

impl ResourceUiManager {
    pub fn new() -> Self {
        Self {
            resources: Arc::new(RwLock::new(HashMap::new())),
            base_paths: Arc::new(RwLock::new(Vec::new())),
            scheme: "nui".to_string(),
        }
    }

    /// Register a resource's NUI files
    pub async fn register(&self, resource: &str, root_path: PathBuf) -> Result<()> {
        let nui_path = root_path.join("ui");
        let web_path = root_path.join("web");
        let dist_path = root_path.join("dist");
        let build_path = root_path.join("build");
        
        let mut valid_paths = Vec::new();
        
        for path in [&nui_path, &web_path, &dist_path, &build_path, &root_path] {
            if path.exists() && path.is_dir() {
                // Check for index.html or similar
                if Self::has_entry_point(path).await {
                    valid_paths.push(path.clone());
                }
            }
        }
        
        if valid_paths.is_empty() {
            warn!("No valid NUI entry point found for resource: {}", resource);
        }
        
        let resource_ui = ResourceUi {
            name: resource.to_string(),
            root: root_path,
            entry_paths: valid_paths,
            files: HashMap::new(),
        };
        
        // Index files
        let mut indexed = resource_ui.clone();
        for path in &indexed.entry_paths {
            Self::index_files(path, &mut indexed.files).await?;
        }
        
        self.resources.write().await.insert(resource.to_string(), indexed);
        
        info!("Registered NUI for resource: {} ({} entry points)", resource, indexed.entry_paths.len());
        Ok(())
    }

    /// Unregister a resource
    pub async fn unregister(&self, resource: &str) -> Result<()> {
        self.resources.write().await.remove(resource);
        info!("Unregistered NUI for resource: {}", resource);
        Ok(())
    }

    /// Resolve a resource UI path to a URL
    pub async fn resolve_url(&self, resource: &str, path: &str) -> Result<String> {
        let resources = self.resources.read().await;
        
        if let Some(resource_ui) = resources.get(resource) {
            // Try exact match first
            if let Some(file_path) = resource_ui.files.get(path) {
                return Ok(self.file_to_url(file_path));
            }
            
            // Try with index.html
            let index_path = format!("{}/index.html", path.trim_end_matches('/'));
            if let Some(file_path) = resource_ui.files.get(&index_path) {
                return Ok(self.file_to_url(file_path));
            }
            
            // Try entry paths
            for entry_path in &resource_ui.entry_paths {
                let full_path = entry_path.join(path);
                if full_path.exists() {
                    return Ok(self.file_to_url(&full_path));
                }
            }
        }
        
        // Fallback: treat as direct URL
        if path.starts_with("http://") || path.starts_with("https://") || path.starts_with("file://") {
            return Ok(path.to_string());
        }
        
        Err(anyhow::anyhow!("UI path not found: {} in resource {}", path, resource))
    }

    /// Get resource UI info
    pub async fn get_resource_ui(&self, resource: &str) -> Option<ResourceUi> {
        self.resources.read().await.get(resource).cloned()
    }

    /// List all registered resources
    pub async fn list_resources(&self) -> Vec<String> {
        self.resources.read().await.keys().cloned().collect()
    }

    /// Add a base path for NUI files
    pub async fn add_base_path(&self, path: PathBuf) {
        self.base_paths.write().await.push(path);
    }

    /// Convert file path to nui:// URL
    fn file_to_url(&self, path: &Path) -> String {
        format!("{}://{}", self.scheme, path.to_string_lossy().replace('\\', "/"))
    }

    /// Check if directory has entry point
    async fn has_entry_point(path: &Path) -> bool {
        let entries = ["index.html", "index.htm", "main.html", "app.html", "ui.html"];
        for entry in entries {
            if path.join(entry).exists() {
                return true;
            }
        }
        false
    }

    /// Index files in directory
    async fn index_files(dir: &Path, files: &mut HashMap<String, PathBuf>) -> Result<()> {
        let mut entries = fs::read_dir(dir).await?;
        
        while let Some(entry) = entries.next_entry().await? {
            let path = entry.path();
            let relative = path.strip_prefix(dir).unwrap_or(&path);
            let key = relative.to_string_lossy().replace('\\', "/");
            
            if path.is_dir() {
                Self::index_files(&path, files).await?;
            } else {
                files.insert(key, path);
            }
        }
        
        Ok(())
    }
}

/// Resource UI info
#[derive(Debug, Clone)]
pub struct ResourceUi {
    pub name: String,
    pub root: PathBuf,
    pub entry_paths: Vec<PathBuf>,
    pub files: HashMap<String, PathBuf>,
}

impl Default for ResourceUiManager {
    fn default() -> Self {
        Self::new()
    }
}