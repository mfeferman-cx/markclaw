//! Scheduler skill - cron-like job management with natural language specs

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};
use tracing::info;

use super::{SkillError, SkillInfo, SkillResult, SkillStatus};

/// Scheduler skill configuration
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SchedulerSkillConfig {
    pub jobs: Vec<JobConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobConfig {
    pub id: String,
    pub name: String,
    pub schedule: String, // Natural language: "every weekday at 9am"
    pub skill: String,
    pub enabled: bool,
    pub params: serde_json::Value,
}

/// Scheduler skill - manages scheduled tasks
#[derive(Clone)]
pub struct SchedulerSkill {
    config: Arc<Mutex<SchedulerSkillConfig>>,
    status: Arc<Mutex<SkillStatus>>,
}

impl SchedulerSkill {
    pub fn new() -> Self {
        Self {
            config: Arc::new(Mutex::new(SchedulerSkillConfig { jobs: vec![] })),
            status: Arc::new(Mutex::new(SkillStatus::Ready)),
        }
    }
    
    /// Parse natural language schedule to Schedule enum
    pub fn parse_schedule(&self, spec: &str) -> super::super::runtime::scheduler::Schedule {
        let spec = spec.to_lowercase();
        
        if spec.contains("once") {
            // "once at 2024-01-01 09:00"
            super::super::runtime::scheduler::Schedule::Manual
        } else if spec.contains("every") && spec.contains("minute") {
            // "every 5 minutes"
            if let Some(after_every) = spec.split("every").nth(1) {
                if let Some(num_str) = after_every.split(' ').next() {
                    if let Ok(num) = num_str.parse::<u64>() {
                        return super::super::runtime::scheduler::Schedule::Interval(num * 60);
                    }
                }
            }
            super::super::runtime::scheduler::Schedule::Interval(60)
        } else if spec.contains("every") && spec.contains("hour") {
            super::super::runtime::scheduler::Schedule::Interval(3600)
        } else if spec.contains("weekday") || (spec.contains("day") && !spec.contains("week")) {
            // "every weekday at 9am" or "every day at 9am"
            let (hour, minute) = self.parse_time(&spec);
            super::super::runtime::scheduler::Schedule::Weekday { 
                hour, 
                minute
            }
        } else if spec.contains("cron") {
            // "cron: 0 9 * * *"
            super::super::runtime::scheduler::Schedule::Cron(spec.replace("cron:", "").trim().to_string())
        } else {
            // Default: every hour
            super::super::runtime::scheduler::Schedule::Interval(3600)
        }
    }
    
    /// Parse time from natural language (e.g., "9am", "14:30")
    fn parse_time(&self, spec: &str) -> (u32, u32) {
        // Simple parsing for "9am", "9:30am", "14:00"
        let spec = spec.to_lowercase();
        
        // Try "HH:MM" format
        if let Some(time_part) = spec.split("at").last() {
            let time = time_part.trim();
            
            if time.contains(':') {
                let parts: Vec<&str> = time.split(':').collect();
                if parts.len() == 2 {
                    let hour: u32 = parts[0].trim().parse().unwrap_or(9);
                    let minute: u32 = parts[1].trim().trim_end_matches("am").trim_end_matches("pm")
                        .parse().unwrap_or(0);
                    return (hour, minute);
                }
            } else if time.ends_with("am") || time.ends_with("pm") {
                let hour: u32 = time.trim_end_matches("am").trim_end_matches("pm")
                    .parse().unwrap_or(9);
                let is_pm = time.ends_with("pm");
                return (
                    if is_pm && hour != 12 { hour + 12 } else if !is_pm && hour == 12 { 0 } else { hour },
                    0
                );
            }
        }
        
        (9, 0) // Default
    }
    
    /// List all jobs
    pub fn list_jobs(&self) -> Vec<JobConfig> {
        let config = self.config.lock().unwrap();
        config.jobs.clone()
    }
    
    /// Add a job
    pub fn add_job(&self, job: JobConfig) {
        let mut config = self.config.lock().unwrap();
        config.jobs.push(job);
    }
    
    /// Remove a job
    pub fn remove_job(&self, job_id: &str) -> bool {
        let mut config = self.config.lock().unwrap();
        let len = config.jobs.len();
        config.jobs.retain(|j| j.id != job_id);
        config.jobs.len() < len
    }
    
    /// Enable/disable a job
    pub fn set_job_enabled(&self, job_id: &str, enabled: bool) -> bool {
        let mut config = self.config.lock().unwrap();
        if let Some(job) = config.jobs.iter_mut().find(|j| j.id == job_id) {
            job.enabled = enabled;
            return true;
        }
        false
    }
}

#[async_trait]
impl super::Skill for SchedulerSkill {
    fn info(&self) -> SkillInfo {
        SkillInfo {
            name: "scheduler".to_string(),
            description: "Cron-like job scheduling with natural language specs".to_string(),
            version: "0.1.0".to_string(),
            author: Some("MarkClaw Team".to_string()),
            config_schema: serde_json::to_value(&SchedulerSkillConfig::default()).unwrap(),
        }
    }
    
    async fn init(&self, config: serde_json::Value) -> Result<(), SkillError> {
        info!("Scheduler skill initialized");
        Ok(())
    }
    
    async fn execute(&self, params: serde_json::Value) -> Result<SkillResult, SkillError> {
        let action = params.get("action").and_then(|v| v.as_str()).unwrap_or("list");
        
        match action {
            "list" => {
                let config = self.config.lock().unwrap();
                let jobs: Vec<_> = config.jobs.iter().map(|j| {
                    serde_json::json!({
                        "id": j.id,
                        "name": j.name,
                        "schedule": j.schedule,
                        "skill": j.skill,
                        "enabled": j.enabled
                    })
                }).collect();
                
                Ok(SkillResult {
                    success: true,
                    output: format!("Jobs: {}", config.jobs.len()),
                    artifacts: vec![],
                    error: None,
                })
            }
            "add" => {
                let job = JobConfig {
                    id: params.get("id").and_then(|v| v.as_str()).unwrap_or(&uuid::Uuid::new_v4().to_string()).to_string(),
                    name: params.get("name").and_then(|v| v.as_str()).unwrap_or("New Job").to_string(),
                    schedule: params.get("schedule").and_then(|v| v.as_str()).unwrap_or("every hour").to_string(),
                    skill: params.get("skill").and_then(|v| v.as_str()).unwrap_or("collector").to_string(),
                    enabled: true,
                    params: params.get("params").cloned().unwrap_or(serde_json::json!({})),
                };
                
                self.add_job(job);
                
                Ok(SkillResult {
                    success: true,
                    output: "Job added".to_string(),
                    artifacts: vec![],
                    error: None,
                })
            }
            "remove" => {
                let job_id = params.get("id").and_then(|v| v.as_str()).unwrap_or("");
                let removed = self.remove_job(job_id);
                
                Ok(SkillResult {
                    success: removed,
                    output: if removed { "Job removed" } else { "Job not found" }.to_string(),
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
        let status = self.status.lock().unwrap();
        *status == SkillStatus::Ready
    }
    
    fn status(&self) -> SkillStatus {
        self.status.lock().unwrap().clone()
    }
}

impl Default for SchedulerSkill {
    fn default() -> Self {
        Self::new()
    }
}