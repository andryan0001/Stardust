use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SkillCategory {
    Office,
    Media,
    Dev,
    AiAssistant,
}

impl SkillCategory {
    pub fn from_str_opt(raw: &str) -> Option<Self> {
        match raw.trim().to_lowercase().as_str() {
            "all" | "全部" => None,
            "office" => Some(SkillCategory::Office),
            "media" => Some(SkillCategory::Media),
            "dev" => Some(SkillCategory::Dev),
            _ => Some(SkillCategory::AiAssistant),
        }
    }

    pub fn display_name(&self) -> &'static str {
        match self {
            SkillCategory::Office => "办公效率",
            SkillCategory::Media => "媒体创作",
            SkillCategory::Dev => "开发工具",
            SkillCategory::AiAssistant => "AI助手",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SkillMeta {
    pub id: String,
    pub name: String,
    pub description: String,
    pub category: SkillCategory,
    pub cli_deps: Vec<String>,
    pub enabled: bool,
    pub is_builtin: bool,
    pub version: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ToolCallStatus {
    Pending,
    Running,
    Success,
    Failed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentToolCall {
    pub id: String,
    pub name: String,
    pub arguments: serde_json::Value,
    pub status: ToolCallStatus,
    pub result: Option<String>,
    pub started_at: i64,
    pub finished_at: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentMessage {
    pub id: String,
    pub role: String,
    pub content: String,
    pub tool_calls: Option<Vec<AgentToolCall>>,
    pub tool_call_id: Option<String>,
    pub tool_name: Option<String>,
    pub timestamp: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentSession {
    pub id: String,
    pub title: String,
    pub messages: Vec<AgentMessage>,
    pub created_at: i64,
    pub updated_at: i64,
    pub active_category: SkillCategory,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "data", rename_all = "snake_case")]
pub enum AgentEvent {
    Content(String),
    ToolStart {
        name: String,
        args: serde_json::Value,
    },
    ToolResult {
        name: String,
        result: String,
        success: bool,
    },
    #[serde(rename_all = "camelCase")]
    Done {
        tool_calls: Vec<AgentToolCall>,
    },
    Error {
        message: String,
    },
}
