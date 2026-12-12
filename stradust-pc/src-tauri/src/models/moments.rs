use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MomentVisibility {
    Public,
    FriendsOnly,
    Private,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LikeRecord {
    pub liker_id: String,
    pub liker_name: String,
    pub liked_at: NaiveDateTime,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Comment {
    pub id: String,
    pub author_id: String,
    pub author_name: String,
    pub content: String,
    pub reply_to: Option<String>,
    pub created_at: NaiveDateTime,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Moment {
    pub id: String,
    pub persona_id: String,
    pub content: String,
    pub mood: Option<String>,
    pub images: Vec<String>,
    pub likes: Vec<LikeRecord>,
    pub comments: Vec<Comment>,
    pub is_auto_generated: bool,
    pub visibility: MomentVisibility,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateMomentRequest {
    pub persona_id: String,
    pub content: String,
    pub mood: Option<String>,
    pub images: Option<Vec<String>>,
    pub visibility: Option<MomentVisibility>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AddCommentRequest {
    pub moment_id: String,
    pub author_id: String,
    pub author_name: String,
    pub content: String,
    pub reply_to: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToggleLikeRequest {
    pub moment_id: String,
    pub liker_id: String,
    pub liker_name: String,
}
