use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Persona {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub avatar: Option<String>,
    pub system_prompt: String,
    pub personality: String,
    pub speaking_style: String,
    pub background_story: Option<String>,
    pub world_lore: Option<String>,
    pub default_emotion: String,
    pub model_id: Option<String>,
    pub voice_id: Option<String>,
    pub live2d_model: Option<String>,
    pub is_default: bool,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreatePersonaRequest {
    pub name: String,
    pub description: Option<String>,
    pub avatar: Option<String>,
    pub system_prompt: Option<String>,
    pub personality: Option<String>,
    pub speaking_style: Option<String>,
    pub background_story: Option<String>,
    pub world_lore: Option<String>,
    pub default_emotion: Option<String>,
    pub model_id: Option<String>,
    pub voice_id: Option<String>,
    pub live2d_model: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdatePersonaRequest {
    pub id: String,
    pub name: Option<String>,
    pub description: Option<String>,
    pub avatar: Option<String>,
    pub system_prompt: Option<String>,
    pub personality: Option<String>,
    pub speaking_style: Option<String>,
    pub background_story: Option<String>,
    pub world_lore: Option<String>,
    pub default_emotion: Option<String>,
    pub model_id: Option<String>,
    pub voice_id: Option<String>,
    pub live2d_model: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PersonaExport {
    pub version: String,
    pub exported_at: NaiveDateTime,
    pub personas: Vec<Persona>,
}
