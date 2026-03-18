//! Container sandbox for agent session isolation

use std::path::PathBuf;
use thiserror::Error;
use tracing::{info, warn};

#[derive(Debug, Error)]
pub enum SandboxError {
    #[error("Container error: {0}")]
    ContainerError(String),
    #[error("Not available")]
    NotAvailable,
    #[error("Permission denied: {0}")]
    PermissionDenied(String),
    #[error("Execution failed: {0}")]
    ExecutionFailed(String),
}

/// Sandbox configuration
#[derive(Debug, Clone)]
pub struct SandboxConfig {
    pub enabled: bool,
    pub image: String,
    pub memory_limit_mb: u64,
    pub cpu_limit: f64,
    pub allowed_paths: Vec<PathBuf>,
    pub network_access: bool,
}

impl Default for SandboxConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            image: "rust:alpine".to_string(),
            memory_limit_mb: 512,
            cpu_limit: 0.5,
            allowed_paths: vec![],
            network_access: true,
        }
    }
}

/// Container sandbox wrapper
/// Uses bollard for Docker operations when available
pub struct Sandbox {
    config: SandboxConfig,
    container_id: Option<String>,
}

impl Sandbox {
    pub fn new(config: SandboxConfig) -> Self {
        Self {
            config,
            container_id: None,
        }
    }
    
    /// Check if sandbox is available (Docker running)
    pub fn is_available() -> bool {
        // In a full implementation, we'd check if Docker is available
        // For now, return false to enable graceful degradation
        false
    }
    
    /// Start a new sandboxed session
    pub async fn start(&mut self) -> Result<&str, SandboxError> {
        if !self.config.enabled {
            info!("Sandbox disabled, running in-process");
            return Ok("in-process");
        }
        
        if !Self::is_available() {
            warn!("Docker not available, running in-process");
            return Ok("in-process");
        }
        
        // Full implementation would use bollard to:
        // 1. Pull the configured image
        // 2. Create a container with limits
        // 3. Mount allowed paths
        // 4. Start the container
        
        info!("Starting sandboxed session");
        Ok("sandbox")
    }
    
    /// Execute a command in the sandbox
    pub async fn execute(&self, _command: &str) -> Result<String, SandboxError> {
        if !self.config.enabled {
            return Err(SandboxError::NotAvailable);
        }
        
        // Full implementation would execute command in container
        Err(SandboxError::NotAvailable)
    }
    
    /// Stop the sandbox
    pub async fn stop(&mut self) -> Result<(), SandboxError> {
        if let Some(id) = self.container_id.take() {
            info!("Stopping sandbox: {}", id);
            // Full implementation would stop and remove container
        }
        Ok(())
    }
    
    /// Check if a path is allowed
    pub fn is_path_allowed(&self, path: &PathBuf) -> bool {
        if self.config.allowed_paths.is_empty() {
            return true; // Allow all if no restrictions
        }
        
        self.config.allowed_paths.iter().any(|allowed| {
            path.starts_with(allowed)
        })
    }
    
    /// Get config
    pub fn config(&self) -> &SandboxConfig {
        &self.config
    }
}

impl Default for Sandbox {
    fn default() -> Self {
        Self::new(SandboxConfig::default())
    }
}