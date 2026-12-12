use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlbumEntry {
    pub id: String,
    pub persona_id: String,
    pub title: String,
    pub description: Option<String>,
    pub image_path: String,
    pub thumbnail: Option<String>,
    pub tags: Vec<String>,
    pub mood: Option<String>,
    pub is_milestone: bool,
    pub event_date: Option<NaiveDateTime>,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AddAlbumEntryRequest {
    pub persona_id: String,
    pub title: String,
    pub description: Option<String>,
    pub image_path: String,
    pub tags: Option<Vec<String>>,
    pub mood: Option<String>,
    pub is_milestone: Option<bool>,
    pub event_date: Option<String>,
}
