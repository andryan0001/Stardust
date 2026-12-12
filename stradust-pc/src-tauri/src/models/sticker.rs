use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Sticker {
    pub id: String,
    pub name: String,
    pub file_path: String,
    pub thumbnail: Option<String>,
    pub tags: Vec<String>,
    pub category: Option<String>,
    pub is_animated: bool,
    pub width: Option<i32>,
    pub height: Option<i32>,
    pub file_size: Option<i64>,
    pub created_at: NaiveDateTime,
}
