//! MarkClaw - Hybrid AI Agent OS
//! 
//! A Rust-based agent operating system combining performance, security, and autonomy.

#![allow(unused)]

use axum::{
    extract::State,
    http::StatusCode,
    response::Json,
    routing::{get, post},
    Router,
};
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::Mutex;
use tower_http::cors::{Any, CorsLayer};
use tower_http::trace::TraceLayer;
use tower_http::services::ServeDir;
use tracing::{info, error, Level};
use tracing_subscriber::FmtSubscriber;

// Runtime components
mod core;
mod runtime;
mod skills;

// Application state
#[derive(Clone)]
struct AppState {
    executor: Arc<Mutex<runtime::Executor>>,
    scheduler: Arc<Mutex<runtime::Scheduler>>,
    memory: Arc<dyn core::Memory>,
    frontend_path: PathBuf,
}

// API Types
#[derive(Serialize, Deserialize, Clone)]
struct HealthResponse {
    status: String,
    version: String,
    uptime: u64,
}

#[derive(Serialize, Deserialize, Clone)]
struct ApiResponse<T> {
    success: bool,
    data: Option<T>,
    error: Option<String>,
}

impl<T> ApiResponse<T> {
    fn ok(data: T) -> Self {
        Self {
            success: true,
            data: Some(data),
            error: None,
        }
    }
    
    fn err(msg: &str) -> Self {
        Self {
            success: false,
            data: None,
            error: Some(msg.to_string()),
        }
    }
}

#[derive(Serialize, Deserialize, Clone)]
struct StatusResponse {
    agent: AgentStatus,
    skills: Vec<SkillStatus>,
    channels: Vec<ChannelStatus>,
}

#[derive(Serialize, Deserialize, Clone)]
struct AgentStatus {
    status: String,
    version: String,
    uptime: u64,
    sessions: usize,
}

#[derive(Serialize, Deserialize, Clone)]
struct SkillStatus {
    name: String,
    status: String,
    description: String,
}

#[derive(Serialize, Deserialize, Clone)]
struct ChannelStatus {
    id: String,
    name: String,
    channel_type: String,
    status: String,
    messages_today: u64,
}

#[derive(Serialize, Deserialize)]
struct ExecuteRequest {
    message: String,
    session_id: Option<String>,
    user_id: String,
}

#[derive(Serialize, Deserialize)]
struct ExecuteResponse {
    session_id: String,
    message: String,
}

#[derive(Serialize, Deserialize)]
struct KnowledgeQuery {
    query: String,
}

// API Handlers

async fn health() -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "healthy".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        uptime: 0,
    })
}

async fn status(State(state): State<AppState>) -> Json<ApiResponse<StatusResponse>> {
    let executor = state.executor.lock().await;
    let scheduler = state.scheduler.lock().await;
    
    let sessions = executor.list_sessions();
    let jobs = scheduler.list_jobs();
    
    let skill_statuses: Vec<SkillStatus> = jobs.iter().map(|job| {
        SkillStatus {
            name: job.skill_name.clone(),
            status: "inactive".to_string(),
            description: format!("Scheduled: {:?}", job.schedule),
        }
    }).collect();
    
    let status = StatusResponse {
        agent: AgentStatus {
            status: "running".to_string(),
            version: env!("CARGO_PKG_VERSION").to_string(),
            uptime: 0,
            sessions: sessions.len(),
        },
        skills: skill_statuses,
        channels: vec![],
    };
    
    Json(ApiResponse::ok(status))
}

async fn execute(
    State(state): State<AppState>,
    Json(req): Json<ExecuteRequest>,
) -> Json<ApiResponse<ExecuteResponse>> {
    let session_id = req.session_id.unwrap_or_else(|| uuid::Uuid::new_v4().to_string());
    
    let request = runtime::AgentRequest {
        session_id: session_id.clone(),
        user_id: req.user_id,
        channel: "api".to_string(),
        message: req.message,
        metadata: None,
    };
    
    match state.executor.lock().await.execute(request).await {
        Ok(response) => Json(ApiResponse::ok(ExecuteResponse {
            session_id,
            message: response.message,
        })),
        Err(e) => Json(ApiResponse::err(&e.to_string())),
    }
}

async fn sessions(State(state): State<AppState>) -> Json<ApiResponse<Vec<runtime::Session>>> {
    let executor = state.executor.lock().await;
    let sessions = executor.list_sessions();
    Json(ApiResponse::ok(sessions.into_iter().cloned().collect()))
}

async fn knowledge_graph_query(
    State(state): State<AppState>,
    Json(query): Json<KnowledgeQuery>,
) -> Json<ApiResponse<core::SearchResult>> {
    match state.memory.query(&query.query).await {
        Ok(result) => Json(ApiResponse::ok(result)),
        Err(e) => Json(ApiResponse::err(&e.to_string())),
    }
}

async fn knowledge_graph(State(state): State<AppState>) -> Json<ApiResponse<core::SearchResult>> {
    match state.memory.query("").await {
        Ok(result) => Json(ApiResponse::ok(result)),
        Err(e) => Json(ApiResponse::err(&e.to_string())),
    }
}

async fn skills_list(State(state): State<AppState>) -> Json<ApiResponse<Vec<skills::SkillInfo>>> {
    let scheduler = state.scheduler.lock().await;
    let jobs = scheduler.list_jobs();
    
    let skill_infos: Vec<skills::SkillInfo> = jobs.iter().map(|job| {
        skills::SkillInfo {
            name: job.skill_name.clone(),
            description: format!("Scheduled: {:?}", job.schedule),
            version: "0.1.0".to_string(),
            author: None,
            config_schema: serde_json::json!({}),
        }
    }).collect();
    
    Json(ApiResponse::ok(skill_infos))
}

#[derive(Serialize, Deserialize)]
struct SkillActionRequest {
    config: Option<serde_json::Value>,
}

async fn skill_activate(
    State(state): State<AppState>,
    axum::extract::Path(skill_name): axum::extract::Path<String>,
    Json(_req): Json<SkillActionRequest>,
) -> Json<ApiResponse<String>> {
    info!("Activating skill: {}", skill_name);
    Json(ApiResponse::ok(format!("Skill {} activated", skill_name)))
}

async fn skill_pause(
    State(state): State<AppState>,
    axum::extract::Path(skill_name): axum::extract::Path<String>,
    Json(_req): Json<SkillActionRequest>,
) -> Json<ApiResponse<String>> {
    info!("Pausing skill: {}", skill_name);
    Json(ApiResponse::ok(format!("Skill {} paused", skill_name)))
}

#[derive(Serialize, Deserialize)]
struct ScheduleRequest {
    skill_name: String,
    schedule: String,
    config: Option<serde_json::Value>,
}

async fn skills_schedule(
    State(state): State<AppState>,
    Json(req): Json<ScheduleRequest>,
) -> Json<ApiResponse<String>> {
    let mut scheduler = state.scheduler.lock().await;
    
    let schedule = runtime::Schedule::Interval(3600);
    let job = runtime::ScheduledJob::new(req.skill_name, schedule);
    scheduler.add_job(job);
    
    Json(ApiResponse::ok("Job scheduled".to_string()))
}

async fn channels_list(State(state): State<AppState>) -> Json<ApiResponse<Vec<ChannelStatus>>> {
    // Return empty for now - channels would be registered at startup
    Json(ApiResponse::ok(vec![]))
}

// Main entry point
#[tokio::main]
async fn main() {
    // Initialize logging
    let subscriber = FmtSubscriber::builder()
        .with_max_level(Level::INFO)
        .with_target(false)
        .finish();
    
    tracing::subscriber::set_global_default(subscriber)
        .expect("Failed to set tracing subscriber");
    
    info!("Starting MarkClaw v{}", env!("CARGO_PKG_VERSION"));
    
    // Determine data directory
    let data_dir = PathBuf::from(std::env::var("MARKCLAW_DATA")
        .unwrap_or_else(|_| "./data".to_string()));
    
    // Determine frontend path - check multiple locations
    let frontend_path = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|p| p.to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("."))
        .join("frontend/dist");
    
    // Fallback paths in order of preference
    let frontend_path = if frontend_path.join("index.html").exists() {
        frontend_path
    } else if PathBuf::from("./frontend/dist").join("index.html").exists() {
        PathBuf::from("./frontend/dist")
    } else if PathBuf::from("./frontend").join("index.html").exists() {
        PathBuf::from("./frontend")
    } else {
        PathBuf::from("./dist")
    };
    
    info!("Frontend path: {:?}", frontend_path);
    
    // Initialize memory (knowledge graph)
    let memory: Arc<dyn core::Memory> = match core::SqliteMemory::new(data_dir.clone()) {
        Ok(m) => Arc::new(m),
        Err(e) => {
            error!("Failed to initialize memory: {}", e);
            std::process::exit(1);
        }
    };
    
    // Create a simple provider (Ollama with fallback)
    let provider: Arc<dyn core::Provider> = Arc::new(OllamaProvider::new(
        std::env::var("OLLAMA_URL")
            .unwrap_or_else(|_| "http://localhost:11434".to_string())
    ));
    
    // Initialize executor
    let executor = Arc::new(Mutex::new(runtime::Executor::new(
        provider,
        memory.clone(),
    )));
    
    // Initialize scheduler
    let scheduler = Arc::new(Mutex::new(runtime::Scheduler::new()));
    
    // Build application state
    let app_state = AppState {
        executor: executor.clone(),
        scheduler: scheduler.clone(),
        memory: memory.clone(),
        frontend_path: frontend_path.clone(),
    };
    
    // Build router
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);
    
    let app = Router::new()
        .route("/health", get(health))
        .route("/api/status", get(status))
        .route("/api/execute", post(execute))
        .route("/api/sessions", get(sessions))
        .route("/api/knowledge", post(knowledge_graph_query))
        .route("/api/knowledge-graph", get(knowledge_graph))
        .route("/api/skills", get(skills_list))
        .route("/api/skills/schedule", post(skills_schedule))
        .route("/api/skills/:name/activate", post(skill_activate))
        .route("/api/skills/:name/pause", post(skill_pause))
        .route("/api/channels", get(channels_list))
        .fallback_service(ServeDir::new(&frontend_path))
        .layer(cors)
        .layer(TraceLayer::new_for_http())
        .with_state(app_state);
    
    // Start API server on port 8090
    let addr = SocketAddr::from(([0, 0, 0, 0], 8090));
    info!("MarkClaw server listening on http://localhost:8090");
    
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

// Simple Ollama provider implementation
struct OllamaProvider {
    url: String,
}

impl OllamaProvider {
    fn new(url: String) -> Self {
        Self { url }
    }
}

#[async_trait::async_trait]
impl core::Provider for OllamaProvider {
    fn name(&self) -> &str {
        "ollama"
    }
    
    fn models(&self) -> Vec<core::ModelInfo> {
        vec![
            core::ModelInfo {
                id: "llama3.2".to_string(),
                name: "Llama 3.2".to_string(),
                provider: "ollama".to_string(),
                context_window: 128000,
                supports_tools: false,
            },
            core::ModelInfo {
                id: "qwen2.5".to_string(),
                name: "Qwen 2.5".to_string(),
                provider: "ollama".to_string(),
                context_window: 128000,
                supports_tools: false,
            },
            core::ModelInfo {
                id: "mistral".to_string(),
                name: "Mistral".to_string(),
                provider: "ollama".to_string(),
                context_window: 128000,
                supports_tools: false,
            },
        ]
    }
    
    async fn chat(
        &self,
        model: &str,
        messages: Vec<core::ProviderMessage>,
        _tools: Option<Vec<core::ToolDefinition>>,
        _temperature: Option<f32>,
        _max_tokens: Option<usize>,
    ) -> Result<core::ChatCompletion, core::ProviderError> {
        let client = reqwest::Client::new();
        
        let ollama_messages: Vec<serde_json::Value> = messages
            .iter()
            .map(|m| {
                serde_json::json!({
                    "role": match m.role {
                        core::MessageRole::System => "system",
                        core::MessageRole::User => "user",
                        core::MessageRole::Assistant => "assistant",
                        core::MessageRole::Tool => "tool",
                    },
                    "content": m.content,
                })
            })
            .collect();
        
        let request = serde_json::json!({
            "model": model,
            "messages": ollama_messages,
            "stream": false,
        });
        
        let url = format!("{}/api/chat", self.url);
        
        let response = client
            .post(&url)
            .json(&request)
            .timeout(std::time::Duration::from_secs(60))
            .send()
            .await
            .map_err(|e| core::ProviderError::RequestFailed(e.to_string()))?;
        
        if !response.status().is_success() {
            return Err(core::ProviderError::RequestFailed(
                format!("Ollama returned status: {}", response.status())
            ));
        }
        
        let result: serde_json::Value = response
            .json()
            .await
            .map_err(|e| core::ProviderError::ParseError(e.to_string()))?;
        
        let content = result["message"]["content"]
            .as_str()
            .unwrap_or("")
            .to_string();
        
        Ok(core::ChatCompletion {
            id: uuid::Uuid::new_v4().to_string(),
            model: model.to_string(),
            choices: vec![
                core::Choice {
                    index: 0,
                    message: core::ProviderMessage {
                        role: core::MessageRole::Assistant,
                        content,
                        name: None,
                    },
                    finish_reason: "stop".to_string(),
                }
            ],
            usage: core::Usage {
                prompt_tokens: 0,
                completion_tokens: 0,
                total_tokens: 0,
            },
            created: chrono::Utc::now().timestamp(),
        })
    }
    
    async fn validate(&self) -> Result<(), core::ProviderError> {
        let client = reqwest::Client::new();
        
        match client
            .get(format!("{}/api/tags", self.url))
            .timeout(std::time::Duration::from_secs(5))
            .send()
            .await
        {
            Ok(resp) if resp.status().is_success() => Ok(()),
            Ok(resp) => Err(core::ProviderError::RequestFailed(
                format!("Status: {}", resp.status())
            )),
            Err(e) => Err(core::ProviderError::RequestFailed(e.to_string())),
        }
    }
}