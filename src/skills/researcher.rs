//! Researcher skill - deep research with source citation

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use tracing::info;

use super::{SkillError, SkillInfo, SkillResult, SkillStatus, Artifact};

/// Researcher configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResearcherConfig {
    pub max_sources: usize,
    pub search_depth: String,
    pub output_format: String,
}

impl Default for ResearcherConfig {
    fn default() -> Self {
        Self {
            max_sources: 10,
            search_depth: "normal".to_string(),
            output_format: "detailed".to_string(),
        }
    }
}

/// Researcher skill - performs deep research
#[derive(Clone)]
pub struct ResearcherSkill {
    config: ResearcherConfig,
    status: SkillStatus,
}

impl ResearcherSkill {
    pub fn new() -> Self {
        Self {
            config: ResearcherConfig::default(),
            status: SkillStatus::Ready,
        }
    }
    
    /// Search for information on a topic
    async fn search(&self, query: &str) -> Result<Vec<SearchResult>, SkillError> {
        let client = reqwest::Client::new();
        
        let url = format!(
            "https://html.duckduckgo.com/html/?q={}",
            urlencoding::encode(query)
        );
        
        let response = client
            .get(&url)
            .timeout(std::time::Duration::from_secs(30))
            .header("User-Agent", "Mozilla/5.0")
            .send()
            .await
            .map_err(|e| SkillError::NetworkError(e.to_string()))?;
        
        let html = response
            .text()
            .await
            .map_err(|e| SkillError::NetworkError(e.to_string()))?;
        
        let mut results = Vec::new();
        let mut current_pos = 0;
        
        for _ in 0..self.config.max_sources {
            if let Some(title_start) = html[current_pos..].find("result__title") {
                let title_end = html[current_pos + title_start..].find("</a>")
                    .map(|e| current_pos + title_start + e)
                    .unwrap_or(current_pos + title_start + 100);
                
                let title = &html[title_start..title_end.min(html.len())];
                let title = title.split('>').last().unwrap_or(title).trim();
                
                if !title.is_empty() && title.len() < 200 {
                    results.push(SearchResult {
                        title: title.to_string(),
                        url: "".to_string(),
                        snippet: "Click to view".to_string(),
                    });
                }
                
                current_pos += title_start + 10;
            } else {
                break;
            }
        }
        
        Ok(results)
    }
    
    fn generate_report(&self, query: &str, sources: &[SearchResult]) -> String {
        let mut report = String::new();
        
        report.push_str(&format!("# Research: {}\n\n", query));
        report.push_str(&format!("**Sources consulted:** {}\n\n", sources.len()));
        
        for (i, source) in sources.iter().enumerate() {
            report.push_str(&format!("{}. **{}**\n", i + 1, source.title));
            if !source.url.is_empty() {
                report.push_str(&format!("   URL: {}\n", source.url));
            }
            report.push_str(&format!("   {}\n\n", source.snippet));
        }
        
        report
    }
}

#[derive(Debug, Clone)]
struct SearchResult {
    title: String,
    url: String,
    snippet: String,
}

#[async_trait]
impl super::Skill for ResearcherSkill {
    fn info(&self) -> SkillInfo {
        SkillInfo {
            name: "researcher".to_string(),
            description: "Deep research with source citation".to_string(),
            version: "0.1.0".to_string(),
            author: Some("MarkClaw Team".to_string()),
            config_schema: serde_json::to_value(&ResearcherConfig::default()).unwrap(),
        }
    }
    
    async fn init(&self, _config: serde_json::Value) -> Result<(), SkillError> {
        info!("Researcher skill initialized");
        Ok(())
    }
    
    async fn execute(&self, params: serde_json::Value) -> Result<SkillResult, SkillError> {
        let query = params.get("query")
            .and_then(|v| v.as_str())
            .ok_or(SkillError::ExecutionError("No query provided".to_string()))?;
        
        info!("Researching: {}", query);
        
        let sources = self.search(query).await?;
        let report = self.generate_report(query, &sources);
        
        let artifact = Artifact {
            name: format!("research_{}.md", query.replace(' ', "_")),
            content_type: "text/markdown".to_string(),
            data: serde_json::json!(report),
        };
        
        Ok(SkillResult {
            success: true,
            output: format!("Research complete. Found {} sources.", sources.len()),
            artifacts: vec![artifact],
            error: None,
        })
    }
    
    fn is_ready(&self) -> bool {
        self.status == SkillStatus::Ready
    }
    
    fn status(&self) -> SkillStatus {
        self.status.clone()
    }
}

impl Default for ResearcherSkill {
    fn default() -> Self {
        Self::new()
    }
}