use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimeCapsule {
    pub id: String,
    pub persona_id: String,
    pub title: String,
    pub content: String,
    pub mood: Option<String>,
    pub images: Vec<String>,
    pub sealed_at: NaiveDateTime,
    pub open_at: NaiveDateTime,
    pub is_opened: bool,
    pub opened_at: Option<NaiveDateTime>,
    pub created_at: NaiveDateTime,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateCapsuleRequest {
    pub persona_id: String,
    pub title: String,
    pub content: String,
    pub mood: Option<String>,
    pub images: Option<Vec<String>>,
    pub open_at: String,
}
