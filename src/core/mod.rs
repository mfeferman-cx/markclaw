//! MarkClaw Core Module
//! 
//! Provides trait definitions for swappable providers, channels, tools, and memory systems.

pub mod provider;
pub mod channel;
pub mod tool;
pub mod memory;

// Re-exports with explicit names to avoid ambiguity
pub use provider::{
    Provider, ProviderError, ProviderConfig, ProviderType,
    Message as ProviderMessage, MessageRole, ChatCompletion, Choice, Usage, ModelInfo,
    ToolDefinition as ProviderToolDefinition,
};
pub use channel::{
    Channel, ChannelError, ChannelConfig, ChannelType, ChannelInfo, ChannelCapability,
    Message as ChannelMessage,
};
pub use tool::{Tool, ToolError, ToolDefinition, ToolCall, ToolResult, ToolRegistry, builtin};
pub use memory::{Memory, MemoryError, Entity, Relationship, MemoryContext, SearchResult, SqliteMemory};