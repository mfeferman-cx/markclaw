//! Collector skill - OSINT monitoring, change detection, alerts

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tracing::{info, warn};

use super::{SkillError, SkillInfo, SkillResult, SkillStatus, Artifact};
use crate::core::tool::{Tool, ToolDefinition, ToolError};

/// Collector configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CollectorConfig {
    pub targets: Vec<String>,
    pub interval_seconds: u64,
    pub change_threshold: f64,
    pub alert_channels: Vec<String>,
}

impl Default for CollectorConfig {
    fn default() -> Self {
        Self {
            targets: vec![],
            interval_seconds: 3600,
            change_threshold: 0.1,
            alert_channels: vec![],
        }
    }
}

/// Collector skill - monitors targets for changes
#[derive(Clone)]
pub struct CollectorSkill {
    config: CollectorConfig,
    status: SkillStatus,
    last_state: HashMap<String, String>,
}

impl CollectorSkill {
    pub fn new() -> Self {
        Self {
            config: CollectorConfig::default(),
            status: SkillStatus::Ready,
            last_state: HashMap::new(),
        }
    }
    
    /// Check a target for changes
    async fn check_target(&self, url: &str) -> Result<String, SkillError> {
        let client = reqwest::Client::new();
        
        let response = client
            .get(url)
            .timeout(std::time::Duration::from_secs(30))
            .send()
            .await
            .map_err(|e| SkillError::NetworkError(e.to_string()))?;
        
        let content = response
            .text()
            .await
            .map_err(|e| SkillError::NetworkError(e.to_string()))?;
        
        Ok(content)
    }
    
    /// Detect changes between states
    fn detect_change(&self, old: &str, new: &str) -> Option<f64> {
        if old == new {
            return None;
        }
        
        let old_chars: Vec<char> = old.chars().collect();
        let new_chars: Vec<char> = new.chars().collect();
        
        if old_chars.is_empty() {
            return Some(1.0);
        }
        
        let intersection: usize = old_chars.iter()
            .filter(|c| new_chars.contains(c))
            .count();
        
        let similarity = intersection as f64 / old_chars.len().max(new_chars.len()) as f64;
        Some(1.0 - similarity)
    }
}

#[async_trait]
impl Tool for CollectorSkill {
    fn definition(&self) -> ToolDefinition {
        ToolDefinition {
            name: "collector".to_string(),
            description: "Monitor targets for changes and alert on differences".to_string(),
            input_schema: serde_json::json!({
                "type": "object",
                "properties": {
                    "action": {
                        "type": "string",
                        "enum": ["check", "status", "add_target", "remove_target"]
                    },
                    "target": { "type": "string" }
                }
            }),
        }
    }
    
    async fn execute(&self, input: serde_json::Value) -> Result<serde_json::Value, ToolError> {
        let action = input.get("action").and_then(|v| v.as_str()).unwrap_or("check");
        
        match action {
            "status" => Ok(serde_json::json!({
                "status": "ready",
                "targets": self.config.targets.len()
            })),
            "check" => {
                Ok(serde_json::json!({ "changes": Vec::<String>::new() }))
            }
            _ => Ok(serde_json::json!({ "error": "Unknown action" })),
        }
    }
    
    fn is_available(&self) -> bool {
        self.status == SkillStatus::Ready
    }
}

#[async_trait]
impl super::Skill for CollectorSkill {
    fn info(&self) -> SkillInfo {
        SkillInfo {
            name: "collector".to_string(),
            description: "Monitor targets for changes and alert".to_string(),
            version: "0.1.0".to_string(),
            author: Some("MarkClaw Team".to_string()),
            config_schema: serde_json::to_value(&CollectorConfig::default()).unwrap(),
        }
    }
    
    async fn init(&self, _config: serde_json::Value) -> Result<(), SkillError> {
        info!("Collector skill initialized");
        Ok(())
    }
    
    async fn execute(&self, params: serde_json::Value) -> Result<SkillResult, SkillError> {
        let action = params.get("action").and_then(|v| v.as_str()).unwrap_or("check");
        
        match action {
            "check" => {
                let mut changes = Vec::new();
                
                for target in &self.config.targets {
                    match self.check_target(target).await {
                        Ok(content) => {
                            if let Some(old) = self.last_state.get(target) {
                                if let Some(change) = self.detect_change(old, &content) {
                                    if change > self.config.change_threshold {
                                        changes.push(format!("{}: {:.1}% change", target, change * 100.0));
                                    }
                                }
                            }
                        }
                        Err(e) => {
                            warn!("Failed to check {}: {}", target, e);
                        }
                    }
                }
                
                Ok(SkillResult {
                    success: true,
                    output: if changes.is_empty() {
                        "No changes detected".to_string()
                    } else {
                        format!("Changes detected:\n{}", changes.join("\n"))
                    },
                    artifacts: vec![],
                    error: None,
                })
            }
            _ => Ok(SkillResult {
                success: false,
                output: format!("Unknown action: {}", action),
                artifacts: vec![],
                error: Some("Unknown action".to_string()),
            }),
        }
    }
    
    fn is_ready(&self) -> bool {
        self.status == SkillStatus::Ready
    }
    
    fn status(&self) -> SkillStatus {
        self.status.clone()
    }
}

impl Default for CollectorSkill {
    fn default() -> Self {
        Self::new()
    }
}