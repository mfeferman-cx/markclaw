//! Agent executor - core agent loop (receive → reason → act → respond)

use crate::core::{
    Channel, ChannelError, Memory, MemoryError, ProviderMessage, MessageRole,
    Provider, ProviderError, Tool, ToolCall, ToolError, ToolRegistry,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use thiserror::Error;
use tokio::sync::mpsc;
use tracing::{info, warn, error};

#[derive(Debug, Error)]
pub enum ExecutorError {
    #[error("Provider error: {0}")]
    Provider(#[from] ProviderError),
    #[error("Channel error: {0}")]
    Channel(#[from] ChannelError),
    #[error("Memory error: {0}")]
    Memory(#[from] MemoryError),
    #[error("Tool error: {0}")]
    Tool(#[from] ToolError),
    #[error("No provider configured")]
    NoProvider,
    #[error("No channel available")]
    NoChannel,
    #[error("Session not found: {0}")]
    SessionNotFound(String),
    #[error("Execution failed: {0}")]
    ExecutionFailed(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentRequest {
    pub session_id: String,
    pub user_id: String,
    pub channel: String,
    pub message: String,
    pub metadata: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentResponse {
    pub session_id: String,
    pub message: String,
    pub tool_calls: Vec<ToolCall>,
    pub context: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Session {
    pub id: String,
    pub user_id: String,
    pub channel: String,
    pub created_at: i64,
    pub messages: Vec<ProviderMessage>,
    pub metadata: serde_json::Value,
}

/// Agent executor - handles the core receive → reason → act → respond loop
pub struct Executor {
    provider: Arc<dyn Provider>,
    channels: std::collections::HashMap<String, Arc<dyn Channel>>,
    memory: Arc<dyn Memory>,
    tools: ToolRegistry,
    sessions: std::collections::HashMap<String, Session>,
}

impl Executor {
    pub fn new(
        provider: Arc<dyn Provider>,
        memory: Arc<dyn Memory>,
    ) -> Self {
        Self {
            provider,
            channels: std::collections::HashMap::new(),
            memory,
            tools: ToolRegistry::new(),
            sessions: std::collections::HashMap::new(),
        }
    }
    
    /// Register a channel
    pub fn register_channel(&mut self, name: String, channel: Arc<dyn Channel>) {
        self.channels.insert(name, channel);
    }
    
    /// Register a tool
    pub fn register_tool(&mut self, tool: Box<dyn Tool>) {
        self.tools.register(tool);
    }
    
    /// Execute an agent request
    pub async fn execute(&mut self, request: AgentRequest) -> Result<AgentResponse, ExecutorError> {
        info!("Executing request for session: {}", request.session_id);
        
        // Get or create session
        let session = self.get_or_create_session(&request);
        
        // Extract entities from message
        if let Err(e) = self.memory.extract(&request.message).await {
            warn!("Failed to extract entities: {}", e);
        }
        
        // Add user message to session
        let user_message = ProviderMessage {
            role: MessageRole::User,
            content: request.message.clone(),
            name: Some(request.user_id.clone()),
        };
        
        let mut session = self.sessions.get_mut(&request.session_id).unwrap();
        session.messages.push(user_message);
        
        // Build messages for provider
        let tools = self.tools.list();
        let tool_defs: Vec<crate::core::tool::ToolDefinition> = tools.into_iter().map(|t| {
            crate::core::tool::ToolDefinition {
                name: t.name,
                description: t.description,
                input_schema: t.input_schema,
            }
        }).collect();
        
        // Call provider
        let response = self.provider.chat(
            &self.provider.models().first().map(|m| m.id.clone()).unwrap_or_default(),
            session.messages.clone(),
            if tool_defs.is_empty() { None } else { Some(tool_defs) },
            Some(0.7),
            Some(4096),
        ).await?;
        
        // Process response
        let assistant_message = response.choices.first().map(|c| c.message.clone())
            .unwrap_or(ProviderMessage {
                role: MessageRole::Assistant,
                content: String::new(),
                name: None,
            });
        
        session.messages.push(assistant_message.clone());
        
        // Execute any tool calls
        let mut tool_results = Vec::new();
        // Note: In a full implementation, we'd parse tool calls from the response
        
        // Get context from memory
        let context = self.memory.get_context(10).await.ok();
        
        Ok(AgentResponse {
            session_id: request.session_id,
            message: assistant_message.content,
            tool_calls: tool_results,
            context: context.map(|c| serde_json::to_value(c).ok()).flatten(),
        })
    }
    
    fn get_or_create_session(&mut self, request: &AgentRequest) -> &Session {
        if !self.sessions.contains_key(&request.session_id) {
            let session = Session {
                id: request.session_id.clone(),
                user_id: request.user_id.clone(),
                channel: request.channel.clone(),
                created_at: chrono::Utc::now().timestamp(),
                messages: vec![
                    ProviderMessage {
                        role: MessageRole::System,
                        content: "You are MarkClaw, a helpful AI assistant.".to_string(),
                        name: None,
                    },
                ],
                metadata: serde_json::json!({}),
            };
            self.sessions.insert(request.session_id.clone(), session);
        }
        self.sessions.get(&request.session_id).unwrap()
    }
    
    /// Send a message through a channel
    pub async fn send_message(&self, channel: &str, target: &str, message: &str) -> Result<String, ExecutorError> {
        let channel = self.channels.get(channel)
            .ok_or(ExecutorError::NoChannel)?;
        
        Ok(channel.send(target, message).await?)
    }
    
    /// Get session by ID
    pub fn get_session(&self, session_id: &str) -> Option<&Session> {
        self.sessions.get(session_id)
    }
    
    /// List all sessions
    pub fn list_sessions(&self) -> Vec<&Session> {
        self.sessions.values().collect()
    }
}