//! Channel trait and implementations for messaging platforms
//!
//! Supports: WhatsApp, Telegram, Discord, Slack, Signal

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ChannelError {
    #[error("Connection failed: {0}")]
    ConnectionFailed(String),
    #[error("Send failed: {0}")]
    SendFailed(String),
    #[error("Receive failed: {0}")]
    ReceiveFailed(String),
    #[error("Authentication failed")]
    AuthenticationFailed,
    #[error("Rate limited")]
    RateLimited,
    #[error("Channel not configured")]
    NotConfigured,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    pub id: String,
    pub channel: String,
    pub sender: String,
    pub content: String,
    pub timestamp: i64,
    pub metadata: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChannelInfo {
    pub id: String,
    pub channel_type: ChannelType,
    pub name: String,
    pub connected: bool,
    pub capabilities: Vec<ChannelCapability>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum ChannelType {
    WhatsApp,
    Telegram,
    Discord,
    Slack,
    Signal,
    Sms,
    Email,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ChannelCapability {
    Text,
    Media,
    Reactions,
    Threads,
    Polls,
}

/// Channel trait for messaging platform abstraction
#[async_trait]
pub trait Channel: Send + Sync {
    /// Get channel info
    fn info(&self) -> ChannelInfo;
    
    /// Send a message
    async fn send(&self, target: &str, content: &str) -> Result<String, ChannelError>;
    
    /// Send a message with media
    async fn send_media(&self, target: &str, content: &str, media_url: Option<&str>) -> Result<String, ChannelError>;
    
    /// React to a message
    async fn react(&self, message_id: &str, emoji: &str) -> Result<(), ChannelError>;
    
    /// Check if connected
    async fn is_connected(&self) -> bool;
    
    /// Disconnect from channel
    async fn disconnect(&self) -> Result<(), ChannelError>;
}

/// Configuration for channels
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChannelConfig {
    pub channel_type: ChannelType,
    pub enabled: bool,
    pub config: serde_json::Value,
}

impl Default for ChannelConfig {
    fn default() -> Self {
        Self {
            channel_type: ChannelType::Telegram,
            enabled: false,
            config: serde_json::json!({}),
        }
    }
}