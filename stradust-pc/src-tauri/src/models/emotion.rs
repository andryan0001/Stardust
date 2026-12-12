use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Emotion {
    Happy,
    Sad,
    Angry,
    Surprised,
    Tsundere,
    Shy,
    Excited,
    Calm,
    Worried,
    Neutral,
}

impl Emotion {
    pub fn from_str(s: &str) -> Option<Self> {
        match s.trim().to_lowercase().as_str() {
            "happy" | "glad" | "开心" | "高兴" | "快乐" => Some(Emotion::Happy),
            "sad" | "难过" | "伤心" => Some(Emotion::Sad),
            "angry" | "mad" | "生气" | "愤怒" => Some(Emotion::Angry),
            "surprised" | "wow" | "惊讶" => Some(Emotion::Surprised),
            "tsundere" | "傲娇" => Some(Emotion::Tsundere),
            "shy" | "害羞" => Some(Emotion::Shy),
            "excited" | "兴奋" | "激动" => Some(Emotion::Excited),
            "calm" | "平静" => Some(Emotion::Calm),
            "worried" | "担心" | "忧虑" => Some(Emotion::Worried),
            "neutral" | "中性" | "平常" => Some(Emotion::Neutral),
            _ => None,
        }
    }

    pub fn to_chinese(&self) -> &'static str {
        match self {
            Emotion::Happy => "开心",
            Emotion::Sad => "难过",
            Emotion::Angry => "生气",
            Emotion::Surprised => "惊讶",
            Emotion::Tsundere => "傲娇",
            Emotion::Shy => "害羞",
            Emotion::Excited => "兴奋",
            Emotion::Calm => "平静",
            Emotion::Worried => "担心",
            Emotion::Neutral => "平常",
        }
    }

    pub fn intensity(&self) -> f32 {
        match self {
            Emotion::Happy | Emotion::Shy | Emotion::Tsundere => 0.75,
            Emotion::Sad | Emotion::Angry | Emotion::Excited | Emotion::Surprised => 0.9,
            Emotion::Worried => 0.65,
            Emotion::Calm | Emotion::Neutral => 0.4,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Action {
    Idle,
    Talk,
    Nod,
    ShakeHead,
    Wave,
    Think,
    Smile,
    Cry,
    Angry,
    Surprise,
    Shy,
    Tsundere,
    Hug,
    Clap,
    Yawn,
    Stretch,
    Dance,
    Eat,
    Drink,
    Read,
    Sleep,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Live2DAction {
    pub motion_group: String,
    pub motion_index: u32,
    pub expression_name: String,
    pub duration_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmotionAnalysisResult {
    pub emotion: Emotion,
    pub confidence: f32,
    pub secondary_emotion: Option<Emotion>,
    pub intensity: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmotionGuardResult {
    pub original_emotion: Emotion,
    pub adjusted_emotion: Emotion,
    pub was_adjusted: bool,
    pub reason: Option<String>,
}
