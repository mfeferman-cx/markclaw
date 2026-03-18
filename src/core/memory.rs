//! Memory system with SQLite-based knowledge graph

use async_trait::async_trait;
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Mutex;
use thiserror::Error;
use tracing::info;

#[derive(Debug, Error)]
pub enum MemoryError {
    #[error("Database error: {0}")]
    DatabaseError(String),
    #[error("Entity not found: {0}")]
    NotFound(String),
    #[error("Query failed: {0}")]
    QueryFailed(String),
    #[error("Lock error")]
    LockError,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Entity {
    pub id: String,
    pub entity_type: String,
    pub name: String,
    pub properties: serde_json::Value,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Relationship {
    pub id: String,
    pub source_id: String,
    pub target_id: String,
    pub relationship_type: String,
    pub properties: serde_json::Value,
    pub created_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryContext {
    pub entities: Vec<Entity>,
    pub relationships: Vec<Relationship>,
    pub recent_messages: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResult {
    pub entities: Vec<Entity>,
    pub relationships: Vec<Relationship>,
}

/// Memory trait for knowledge graph and context management
#[async_trait]
pub trait Memory: Send + Sync {
    /// Store an entity
    async fn store_entity(&self, entity: Entity) -> Result<(), MemoryError>;
    
    /// Get an entity by ID
    async fn get_entity(&self, id: &str) -> Result<Entity, MemoryError>;
    
    /// Search entities
    async fn search_entities(&self, query: &str, limit: usize) -> Result<Vec<Entity>, MemoryError>;
    
    /// Store a relationship
    async fn store_relationship(&self, rel: Relationship) -> Result<(), MemoryError>;
    
    /// Get relationships for an entity
    async fn get_relationships(&self, entity_id: &str) -> Result<Vec<Relationship>, MemoryError>;
    
    /// Query knowledge graph
    async fn query(&self, query: &str) -> Result<SearchResult, MemoryError>;
    
    /// Get recent context
    async fn get_context(&self, limit: usize) -> Result<MemoryContext, MemoryError>;
    
    /// Extract and store entities from text
    async fn extract(&self, text: &str) -> Result<Vec<Entity>, MemoryError>;
}

/// SQLite-based knowledge graph implementation
pub struct SqliteMemory {
    conn: Mutex<Connection>,
}

impl SqliteMemory {
    pub fn new(data_dir: PathBuf) -> Result<Self, MemoryError> {
        std::fs::create_dir_all(&data_dir).map_err(|e| MemoryError::DatabaseError(e.to_string()))?;
        
        let db_path = data_dir.join("knowledge.db");
        let conn = Connection::open(&db_path)
            .map_err(|e| MemoryError::DatabaseError(e.to_string()))?;
        
        // Initialize schema
        conn.execute_batch(
            r#"
            CREATE TABLE IF NOT EXISTS entities (
                id TEXT PRIMARY KEY,
                entity_type TEXT NOT NULL,
                name TEXT NOT NULL,
                properties TEXT NOT NULL,
                created_at INTEGER NOT NULL,
                updated_at INTEGER NOT NULL
            );
            
            CREATE TABLE IF NOT EXISTS relationships (
                id TEXT PRIMARY KEY,
                source_id TEXT NOT NULL,
                target_id TEXT NOT NULL,
                relationship_type TEXT NOT NULL,
                properties TEXT NOT NULL,
                created_at INTEGER NOT NULL,
                FOREIGN KEY (source_id) REFERENCES entities(id),
                FOREIGN KEY (target_id) REFERENCES entities(id)
            );
            
            CREATE INDEX IF NOT EXISTS idx_entities_type ON entities(entity_type);
            CREATE INDEX IF NOT EXISTS idx_entities_name ON entities(name);
            CREATE INDEX IF NOT EXISTS idx_relationships_source ON relationships(source_id);
            CREATE INDEX IF NOT EXISTS idx_relationships_target ON relationships(target_id);
            "#,
        )
        .map_err(|e| MemoryError::DatabaseError(e.to_string()))?;
        
        info!("Knowledge graph initialized at {:?}", db_path);
        
        Ok(Self {
            conn: Mutex::new(conn),
        })
    }
}

#[async_trait]
impl Memory for SqliteMemory {
    async fn store_entity(&self, entity: Entity) -> Result<(), MemoryError> {
        let conn = self.conn.lock().map_err(|_| MemoryError::LockError)?;
        
        conn.execute(
            "INSERT OR REPLACE INTO entities (id, entity_type, name, properties, created_at, updated_at) 
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                entity.id,
                entity.entity_type,
                entity.name,
                entity.properties.to_string(),
                entity.created_at,
                entity.updated_at
            ],
        )
        .map_err(|e| MemoryError::DatabaseError(e.to_string()))?;
        
        Ok(())
    }
    
    async fn get_entity(&self, id: &str) -> Result<Entity, MemoryError> {
        let conn = self.conn.lock().map_err(|_| MemoryError::LockError)?;
        
        let entity = conn
            .query_row(
                "SELECT id, entity_type, name, properties, created_at, updated_at FROM entities WHERE id = ?1",
                params![id],
                |row| {
                    Ok(Entity {
                        id: row.get(0)?,
                        entity_type: row.get(1)?,
                        name: row.get(2)?,
                        properties: serde_json::from_str(&row.get::<_, String>(3)?).unwrap_or(serde_json::json!({})),
                        created_at: row.get(4)?,
                        updated_at: row.get(5)?,
                    })
                },
            )
            .map_err(|e| match e {
                rusqlite::Error::QueryReturnedNoRows => MemoryError::NotFound(id.to_string()),
                _ => MemoryError::DatabaseError(e.to_string()),
            })?;
        
        Ok(entity)
    }
    
    async fn search_entities(&self, query: &str, limit: usize) -> Result<Vec<Entity>, MemoryError> {
        let conn = self.conn.lock().map_err(|_| MemoryError::LockError)?;
        
        let search_pattern = format!("%{}%", query);
        let mut stmt = conn
            .prepare("SELECT id, entity_type, name, properties, created_at, updated_at FROM entities WHERE name LIKE ?1 OR entity_type LIKE ?1 LIMIT ?2")
            .map_err(|e| MemoryError::DatabaseError(e.to_string()))?;
        
        let entities = stmt
            .query_map(params![search_pattern, limit as i64], |row| {
                Ok(Entity {
                    id: row.get(0)?,
                    entity_type: row.get(1)?,
                    name: row.get(2)?,
                    properties: serde_json::from_str(&row.get::<_, String>(3)?).unwrap_or(serde_json::json!({})),
                    created_at: row.get(4)?,
                    updated_at: row.get(5)?,
                })
            })
            .map_err(|e| MemoryError::DatabaseError(e.to_string()))?
            .filter_map(|r| r.ok())
            .collect();
        
        Ok(entities)
    }
    
    async fn store_relationship(&self, rel: Relationship) -> Result<(), MemoryError> {
        let conn = self.conn.lock().map_err(|_| MemoryError::LockError)?;
        
        conn.execute(
            "INSERT OR REPLACE INTO relationships (id, source_id, target_id, relationship_type, properties, created_at) 
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                rel.id,
                rel.source_id,
                rel.target_id,
                rel.relationship_type,
                rel.properties.to_string(),
                rel.created_at
            ],
        )
        .map_err(|e| MemoryError::DatabaseError(e.to_string()))?;
        
        Ok(())
    }
    
    async fn get_relationships(&self, entity_id: &str) -> Result<Vec<Relationship>, MemoryError> {
        let conn = self.conn.lock().map_err(|_| MemoryError::LockError)?;
        
        let mut stmt = conn
            .prepare("SELECT id, source_id, target_id, relationship_type, properties, created_at FROM relationships WHERE source_id = ?1 OR target_id = ?1")
            .map_err(|e| MemoryError::DatabaseError(e.to_string()))?;
        
        let relationships = stmt
            .query_map(params![entity_id], |row| {
                Ok(Relationship {
                    id: row.get(0)?,
                    source_id: row.get(1)?,
                    target_id: row.get(2)?,
                    relationship_type: row.get(3)?,
                    properties: serde_json::from_str(&row.get::<_, String>(4)?).unwrap_or(serde_json::json!({})),
                    created_at: row.get(5)?,
                })
            })
            .map_err(|e| MemoryError::DatabaseError(e.to_string()))?
            .filter_map(|r| r.ok())
            .collect();
        
        Ok(relationships)
    }
    
    async fn query(&self, _query: &str) -> Result<SearchResult, MemoryError> {
        let conn = self.conn.lock().map_err(|_| MemoryError::LockError)?;
        
        let mut entity_stmt = conn
            .prepare("SELECT id, entity_type, name, properties, created_at, updated_at FROM entities LIMIT 50")
            .map_err(|e| MemoryError::DatabaseError(e.to_string()))?;
        
        let entities: Vec<Entity> = entity_stmt
            .query_map([], |row| {
                Ok(Entity {
                    id: row.get(0)?,
                    entity_type: row.get(1)?,
                    name: row.get(2)?,
                    properties: serde_json::from_str(&row.get::<_, String>(3)?).unwrap_or(serde_json::json!({})),
                    created_at: row.get(4)?,
                    updated_at: row.get(5)?,
                })
            })
            .map_err(|e| MemoryError::DatabaseError(e.to_string()))?
            .filter_map(|r| r.ok())
            .collect();
        
        let mut rel_stmt = conn
            .prepare("SELECT id, source_id, target_id, relationship_type, properties, created_at FROM relationships LIMIT 50")
            .map_err(|e| MemoryError::DatabaseError(e.to_string()))?;
        
        let relationships: Vec<Relationship> = rel_stmt
            .query_map([], |row| {
                Ok(Relationship {
                    id: row.get(0)?,
                    source_id: row.get(1)?,
                    target_id: row.get(2)?,
                    relationship_type: row.get(3)?,
                    properties: serde_json::from_str(&row.get::<_, String>(4)?).unwrap_or(serde_json::json!({})),
                    created_at: row.get(5)?,
                })
            })
            .map_err(|e| MemoryError::DatabaseError(e.to_string()))?
            .filter_map(|r| r.ok())
            .collect();
        
        Ok(SearchResult {
            entities,
            relationships,
        })
    }
    
    async fn get_context(&self, limit: usize) -> Result<MemoryContext, MemoryError> {
        let result = self.query("").await?;
        
        Ok(MemoryContext {
            entities: result.entities.into_iter().take(limit).collect(),
            relationships: result.relationships.into_iter().take(limit).collect(),
            recent_messages: vec![],
        })
    }
    
    async fn extract(&self, text: &str) -> Result<Vec<Entity>, MemoryError> {
        let mut entities = Vec::new();
        let now = chrono::Utc::now().timestamp();
        
        // Simple pattern: look for capitalized words
        let words: Vec<&str> = text.split_whitespace().collect();
        for word in words {
            let clean = word.trim_matches(|c| c == '.' || c == ',' || c == ':' || c == '(' || c == ')');
            if clean.chars().next().map(|c| c.is_uppercase()).unwrap_or(false) && clean.len() > 2 {
                entities.push(Entity {
                    id: uuid::Uuid::new_v4().to_string(),
                    entity_type: "extracted".to_string(),
                    name: clean.to_string(),
                    properties: serde_json::json!({ "source_text": text }),
                    created_at: now,
                    updated_at: now,
                });
            }
        }
        
        for entity in &entities {
            self.store_entity(entity.clone()).await?;
        }
        
        Ok(entities)
    }
}