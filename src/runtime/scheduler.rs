//! Scheduler for recurring skill execution

use chrono::Datelike;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::mpsc;
use tokio::time::{interval, Duration};
use tracing::{info, error};

use crate::skills::{Skill, SkillResult, SkillError};

/// Schedule frequency
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Schedule {
    /// Run once at specific time
    Once(i64),
    /// Run at intervals (in seconds)
    Interval(u64),
    /// Cron-like schedule: "0 9 * * *" = daily at 9am
    Cron(String),
    /// Run every weekday at specific time
    Weekday { hour: u32, minute: u32 },
    /// Manual trigger only
    Manual,
}

/// Scheduled job
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScheduledJob {
    pub id: String,
    pub skill_name: String,
    pub schedule: Schedule,
    pub enabled: bool,
    pub last_run: Option<i64>,
    pub next_run: Option<i64>,
    pub config: serde_json::Value,
}

impl ScheduledJob {
    pub fn new(skill_name: String, schedule: Schedule) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            skill_name,
            schedule,
            enabled: true,
            last_run: None,
            next_run: None,
            config: serde_json::json!({}),
        }
    }
    
    /// Calculate next run time
    pub fn calculate_next_run(&mut self) -> Option<i64> {
        let now = chrono::Utc::now().timestamp();
        
        match &self.schedule {
            Schedule::Once(time) => {
                if *time > now {
                    self.next_run = Some(*time);
                } else {
                    self.next_run = None;
                }
            }
            Schedule::Interval(seconds) => {
                let next = self.last_run.unwrap_or(now) + *seconds as i64;
                self.next_run = Some(if next > now { next } else { now + *seconds as i64 });
            }
            Schedule::Cron(cron) => {
                // Simplified cron - just use interval for now
                // Full implementation would use cron parser
                info!("Cron schedule '{}' - using interval approximation", cron);
                self.next_run = Some(now + 3600); // Default to hourly
            }
            Schedule::Weekday { hour, minute } => {
                let mut next = chrono::Utc::now().date_naive()
                    .and_hms_opt(*hour, *minute, 0)
                    .unwrap()
                    .and_utc()
                    .timestamp();
                
                // Move to next weekday if needed
                let weekday = chrono::Utc::now().date_naive().weekday().num_days_from_monday();
                if weekday >= 5 || next <= now { // Weekend or past
                    next += (7 - weekday as i64) * 86400;
                }
                
                self.next_run = Some(next);
            }
            Schedule::Manual => {
                self.next_run = None;
            }
        }
        
        self.next_run
    }
}

/// Scheduler for running skills on schedules
pub struct Scheduler {
    jobs: std::collections::HashMap<String, ScheduledJob>,
    skills: std::collections::HashMap<String, Arc<dyn Skill>>,
    sender: Option<mpsc::Sender<JobEvent>>,
}

#[derive(Debug, Clone)]
pub enum JobEvent {
    Triggered(String), // job_id
    Completed(String, Result<SkillResult, SkillError>),
    Failed(String, String),
}

impl Scheduler {
    pub fn new() -> Self {
        Self {
            jobs: std::collections::HashMap::new(),
            skills: std::collections::HashMap::new(),
            sender: None,
        }
    }
    
    /// Register a skill
    pub fn register_skill(&mut self, name: String, skill: Arc<dyn Skill>) {
        self.skills.insert(name, skill);
    }
    
    /// Add a scheduled job
    pub fn add_job(&mut self, mut job: ScheduledJob) {
        job.calculate_next_run();
        info!("Added scheduled job: {} ({:?})", job.id, job.schedule);
        self.jobs.insert(job.id.clone(), job);
    }
    
    /// Remove a job
    pub fn remove_job(&mut self, job_id: &str) -> Option<ScheduledJob> {
        self.jobs.remove(job_id)
    }
    
    /// Enable/disable a job
    pub fn set_job_enabled(&mut self, job_id: &str, enabled: bool) -> bool {
        if let Some(job) = self.jobs.get_mut(job_id) {
            job.enabled = enabled;
            if enabled {
                job.calculate_next_run();
            }
            return true;
        }
        false
    }
    
    /// Get all jobs
    pub fn list_jobs(&self) -> Vec<&ScheduledJob> {
        self.jobs.values().collect()
    }
    
    /// Get job by ID
    pub fn get_job(&self, job_id: &str) -> Option<&ScheduledJob> {
        self.jobs.get(job_id)
    }
    
    /// Get jobs that should run now
    pub fn get_due_jobs(&self) -> Vec<&ScheduledJob> {
        let now = chrono::Utc::now().timestamp();
        
        self.jobs.values()
            .filter(|job| job.enabled && job.next_run.map(|t| t <= now).unwrap_or(false))
            .collect()
    }
    
    /// Set event channel
    pub fn set_event_sender(&mut self, sender: mpsc::Sender<JobEvent>) {
        self.sender = Some(sender);
    }
    
    /// Run a job
    pub async fn run_job(&mut self, job_id: &str) -> Result<SkillResult, SkillError> {
        let job = self.jobs.get(job_id).ok_or(SkillError::ExecutionError("Job not found".to_string()))?;
        
        let skill = self.skills.get(&job.skill_name)
            .ok_or(SkillError::NotFound(format!("Skill not found: {}", job.skill_name)))?.clone();
        
        info!("Running scheduled job: {}", job_id);
        
        // Execute skill
        let result = skill.execute(job.config.clone()).await;
        
        // Update job state
        if let Some(job) = self.jobs.get_mut(job_id) {
            job.last_run = Some(chrono::Utc::now().timestamp());
            job.calculate_next_run();
        }
        
        // Send event
        if let Some(sender) = &self.sender {
            let _ = sender.send(JobEvent::Completed(job_id.to_string(), result.clone())).await;
        }
        
        result
    }
    
    /// Run the scheduler loop
    pub async fn run_loop(&mut self) {
        let mut check_interval = interval(Duration::from_secs(60));
        
        loop {
            check_interval.tick().await;
            
            // Get job IDs that are due (not the jobs themselves, to avoid borrow issues)
            let due_job_ids: Vec<String> = {
                let now = chrono::Utc::now().timestamp();
                self.jobs.values()
                    .filter(|job| job.enabled && job.next_run.map(|t| t <= now).unwrap_or(false))
                    .map(|job| job.id.clone())
                    .collect()
            };
            
            for job_id in due_job_ids {
                info!("Triggering job: {}", job_id);
                
                match self.run_job(&job_id).await {
                    Ok(_) => {
                        if let Some(sender) = &self.sender {
                            let _ = sender.send(JobEvent::Triggered(job_id)).await;
                        }
                    }
                    Err(e) => {
                        error!("Job {} failed: {}", job_id, e);
                        
                        if let Some(sender) = &self.sender {
                            let _ = sender.send(JobEvent::Failed(job_id, e.to_string())).await;
                        }
                    }
                }
            }
        }
    }
}

impl Default for Scheduler {
    fn default() -> Self {
        Self::new()
    }
}