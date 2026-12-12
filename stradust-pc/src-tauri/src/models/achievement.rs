use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AchievementType {
    ChatCount,
    CheckInStreak,
    MemoryCount,
    DiaryCount,
    AffectionLevel,
    Special,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Achievement {
    pub id: String,
    pub persona_id: String,
    pub achievement_type: AchievementType,
    pub title: String,
    pub description: String,
    pub icon: Option<String>,
    pub is_unlocked: bool,
    pub progress: f32,
    pub target: f32,
    pub unlocked_at: Option<NaiveDateTime>,
    pub created_at: NaiveDateTime,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CheckIn {
    pub id: String,
    pub persona_id: String,
    pub check_in_date: NaiveDateTime,
    pub streak_count: u32,
    pub reward_exp: u32,
    pub created_at: NaiveDateTime,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AffectionLevel {
    Stranger,
    Acquaintance,
    Friend,
    CloseFriend,
    Soulmate,
}

impl AffectionLevel {
    pub fn from_exp(exp: i32) -> Self {
        match exp {
            e if e >= 4000 => AffectionLevel::Soulmate,
            e if e >= 1500 => AffectionLevel::CloseFriend,
            e if e >= 500 => AffectionLevel::Friend,
            e if e >= 100 => AffectionLevel::Acquaintance,
            _ => AffectionLevel::Stranger,
        }
    }

    pub fn exp_to_next(&self) -> i32 {
        match self {
            AffectionLevel::Stranger => 100,
            AffectionLevel::Acquaintance => 500,
            AffectionLevel::Friend => 1500,
            AffectionLevel::CloseFriend => 4000,
            AffectionLevel::Soulmate => 4000,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AffectionData {
    pub persona_id: String,
    pub level: AffectionLevel,
    pub exp: i32,
    pub exp_to_next_level: i32,
    pub total_exp: i32,
    pub trust_score: f32,
    pub intimacy_score: f32,
    pub updated_at: NaiveDateTime,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AffectionEvaluation {
    pub exp_change: i32,
    pub trust_change: f32,
    pub intimacy_change: f32,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Growth {
    pub persona_id: String,
    pub level: u32,
    pub exp: i32,
    pub exp_to_next_level: i32,
    pub total_exp: i32,
    pub title: String,
}
