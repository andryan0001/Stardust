use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StoryEventType {
    Daily,
    Social,
    Adventure,
    Conflict,
    Milestone,
    Random,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoryEvent {
    pub id: String,
    pub world_id: String,
    pub tick_number: u32,
    pub event_type: StoryEventType,
    pub title: String,
    pub description: String,
    pub participants: Vec<String>,
    pub impact: f32,
    pub timestamp: NaiveDateTime,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorldConfig {
    pub id: String,
    pub persona_id: String,
    pub name: String,
    pub description: String,
    pub rules: Vec<String>,
    pub era: Option<String>,
    pub genre: Option<String>,
    pub auto_tick_enabled: bool,
    pub tick_interval_minutes: u32,
    pub max_events_per_tick: u32,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorldState {
    pub id: String,
    pub world_id: String,
    pub persona_id: String,
    pub current_situation: String,
    pub characters: serde_json::Value,
    pub environment: serde_json::Value,
    pub timeline: Vec<StoryEvent>,
    pub tick_count: u32,
    pub last_tick_at: NaiveDateTime,
    pub is_running: bool,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateWorldConfigRequest {
    pub id: String,
    pub name: Option<String>,
    pub description: Option<String>,
    pub rules: Option<Vec<String>>,
    pub era: Option<String>,
    pub genre: Option<String>,
    pub auto_tick_enabled: Option<bool>,
    pub tick_interval_minutes: Option<u32>,
    pub max_events_per_tick: Option<u32>,
}
