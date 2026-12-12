use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ThemeMode {
    Light,
    Dark,
    System,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThemeSettings {
    pub mode: ThemeMode,
    pub primary_color: String,
    pub accent_color: String,
    pub background: String,
    pub font_size: u32,
    pub custom_css: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VoiceSettings {
    pub asr_enabled: bool,
    pub asr_provider: String,
    pub asr_language: String,
    pub tts_enabled: bool,
    pub tts_provider: String,
    pub tts_voice_id: Option<String>,
    pub tts_speed: f32,
    pub tts_pitch: f32,
    pub auto_speak: bool,
    pub vad_enabled: bool,
    pub vad_threshold: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemorySettings {
    pub max_pool_tokens: u32,
    pub consolidation_threshold: u32,
    pub auto_consolidate: bool,
    pub memorable_threshold: f32,
    pub max_core_memories: u32,
    pub rag_enabled: bool,
    pub rag_chunk_size: u32,
    pub rag_overlap: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InteractionSettings {
    pub proactive_enabled: bool,
    pub min_interval_minutes: u32,
    pub max_interval_minutes: u32,
    pub nag_enabled: bool,
    pub nag_interval_minutes: u32,
    pub greeting_enabled: bool,
    pub idle_timeout_minutes: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SafetyLevel {
    Off,
    Low,
    Medium,
    High,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SafetySettings {
    pub content_filter_enabled: bool,
    pub filter_level: SafetyLevel,
    pub custom_blocked_words: Vec<String>,
    pub custom_blocked_patterns: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    pub active_persona_id: Option<String>,
    pub active_provider_id: Option<String>,
    pub theme: ThemeSettings,
    pub voice: VoiceSettings,
    pub memory: MemorySettings,
    pub interaction: InteractionSettings,
    pub safety: SafetySettings,
    pub auto_start: bool,
    pub minimize_to_tray: bool,
    pub global_shortcut: Option<String>,
    pub language: String,
    pub updated_at: NaiveDateTime,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProviderType {
    #[serde(rename = "openai")]
    OpenAI,
    Anthropic,
    Google,
    Local,
    Ollama,
    #[serde(rename = "deepseek")]
    DeepSeek,
    Zhipu,
    Tongyi,
    Baidu,
    Doubao,
    Moonshot,
    Minimax,
    Yiwanyiwu,
    Custom,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderProfile {
    pub id: String,
    pub name: String,
    pub provider_type: ProviderType,
    pub api_key: Option<String>,
    pub base_url: String,
    pub model_name: String,
    pub temperature: f32,
    pub max_tokens: u32,
    pub top_p: f32,
    pub frequency_penalty: f32,
    pub presence_penalty: f32,
    pub is_default: bool,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectionTestResult {
    pub success: bool,
    pub message: String,
    pub latency_ms: Option<u64>,
    pub model_info: Option<String>,
}
