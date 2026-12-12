use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MemoryCategory {
    Fact,
    Event,
    UserPreference,
    Emotion,
    ConversationSummary,
    WorldKnowledge,
    Habit,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryEntry {
    pub id: String,
    pub persona_id: String,
    pub content: String,
    pub category: MemoryCategory,
    pub importance: f32,
    pub source: String,
    pub event_time: Option<String>,
    pub event_place: Option<String>,
    pub event_people: Option<Vec<String>>,
    pub event: Option<String>,
    pub scene: Option<String>,
    pub details: Option<String>,
    pub relationships: Option<String>,
    pub created_at: NaiveDateTime,
    pub last_accessed: NaiveDateTime,
    pub access_count: u32,
    pub is_active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryPool {
    pub id: String,
    pub persona_id: String,
    pub session_id: String,
    pub core_memories: Vec<MemoryEntry>,
    pub recent_memories: Vec<MemoryEntry>,
    pub summary_memories: Vec<MemoryEntry>,
    pub total_tokens: u32,
    pub max_tokens: u32,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryPoolBlock {
    pub core_block: String,
    pub detail_block: String,
    pub total_token_estimate: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemorySearchResult {
    pub memory: MemoryEntry,
    pub relevance: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemorableMoment {
    pub id: String,
    pub persona_id: String,
    pub session_id: String,
    pub content: String,
    pub score: f32,
    pub emotion: Option<String>,
    pub created_at: NaiveDateTime,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionContext {
    pub session_id: String,
    pub persona_id: String,
    pub turn_count: u32,
    pub inherited_memory: Vec<String>,
    pub created_at: NaiveDateTime,
}
