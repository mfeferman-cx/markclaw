//! Skill trait definition

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error, Clone)]
pub enum SkillError {
    #[error("Execution failed: {0}")]
    ExecutionError(String),
    #[error("Not configured")]
    NotConfigured,
    #[error("Rate limited")]
    RateLimited,
    #[error("Network error: {0}")]
    NetworkError(String),
    #[error("Not found: {0}")]
    NotFound(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillInfo {
    pub name: String,
    pub description: String,
    pub version: String,
    pub author: Option<String>,
    pub config_schema: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillResult {
    pub success: bool,
    pub output: String,
    pub artifacts: Vec<Artifact>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Artifact {
    pub name: String,
    pub content_type: String,
    pub data: serde_json::Value,
}

/// Skill trait for autonomous capability packages
#[async_trait]
pub trait Skill: Send + Sync {
    /// Get skill info
    fn info(&self) -> SkillInfo;
    
    /// Initialize the skill with configuration
    async fn init(&self, config: serde_json::Value) -> Result<(), SkillError>;
    
    /// Execute the skill
    async fn execute(&self, params: serde_json::Value) -> Result<SkillResult, SkillError>;
    
    /// Check if skill is ready
    fn is_ready(&self) -> bool;
    
    /// Get current status
    fn status(&self) -> SkillStatus;
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum SkillStatus {
    Initializing,
    Ready,
    Running,
    Paused,
    Error,
}

/// Skill registry for managing available skills
pub struct SkillRegistry {
    skills: std::collections::HashMap<String, Box<dyn Skill>>,
}

impl SkillRegistry {
    pub fn new() -> Self {
        Self {
            skills: std::collections::HashMap::new(),
        }
    }
    
    pub fn register(&mut self, skill: Box<dyn Skill>) {
        let name = skill.info().name.clone();
        self.skills.insert(name, skill);
    }
    
    pub fn get(&self, name: &str) -> Option<&dyn Skill> {
        self.skills.get(name).map(|s| s.as_ref())
    }
    
    pub fn list(&self) -> Vec<SkillInfo> {
        self.skills.values().map(|s| s.info()).collect()
    }
    
    pub fn list_names(&self) -> Vec<String> {
        self.skills.keys().cloned().collect()
    }
}

impl Default for SkillRegistry {
    fn default() -> Self {
        Self::new()
    }
}