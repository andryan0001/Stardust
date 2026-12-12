// Agent 引擎 — 智能体核心：按需注入技能 + Tool Loop + 事件流

use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::json;
use tauri::{AppHandle, Emitter};

use crate::agents::cli_executor::CliExecutor;
use crate::models::agent::{
    AgentEvent, AgentMessage, AgentToolCall, SkillCategory, ToolCallStatus,
};
use crate::models::chat::{
    ApiMessage, ToolDefinition,
};
use crate::models::settings::ProviderProfile;
use crate::plugins::plugin_trait::PluginContext;
use crate::plugins::plugin_registry::PluginRegistry;
use crate::services::llm_service::LlmService;

/// Agent 引擎配置
pub struct AgentConfig {
    /// 最大工具调用轮次
    pub max_tool_rounds: u32,
    /// 单次执行超时（毫秒）
    pub execution_timeout_ms: u64,
}

impl Default for AgentConfig {
    fn default() -> Self {
        AgentConfig {
            max_tool_rounds: 5,
            execution_timeout_ms: 30_000,
        }
    }
}

/// Agent 引擎：管理技能路由、LLM对话、工具循环、事件推送
pub struct AgentEngine {
    registry: Arc<PluginRegistry>,
    config: AgentConfig,
}

impl AgentEngine {
    pub fn new(registry: Arc<PluginRegistry>) -> Self {
        AgentEngine {
            registry,
            config: AgentConfig::default(),
        }
    }

    /// 根据分类获取可用的技能定义（按需注入的核心）
    pub fn get_skills_by_category(&self, category: &SkillCategory) -> Vec<ToolDefinition> {
        self.registry
            .get_enabled_definitions()
            .into_iter()
            .filter(|def| Self::skill_belongs_to_category(&def.function.name, category))
            .collect()
    }

    /// 获取所有已启用技能的定义（用于"全部"分类）
    pub fn get_all_skill_definitions(&self) -> Vec<ToolDefinition> {
        self.registry.get_enabled_definitions()
    }

    /// 判断某个技能是否属于指定分类（复用 infer_skill_meta_from_name，避免两份分类表漂移）
    pub fn skill_belongs_to_category(skill_name: &str, category: &SkillCategory) -> bool {
        Self::infer_skill_meta_from_name(skill_name).0 == *category
    }

    /// 执行 Agent 对话（接入真实 LlmService 与多轮 Tool Loop）
    pub async fn chat(
        &self,
        app_handle: &AppHandle,
        llm_service: &LlmService,
        provider: &ProviderProfile,
        messages: Vec<AgentMessage>,
        user_message: String,
        category: Option<SkillCategory>,
        system_prompt: Option<String>,
        event_name: &str,
    ) -> Result<String, String> {
        // 1. 按分类筛选工具；None 表示全部分类 ("all")
        let tools = match &category {
            None => self.get_all_skill_definitions(),
            Some(cat) => self.get_skills_by_category(cat),
        };
        let cat_label = category.as_ref().map(|c| c.display_name()).unwrap_or("全部");

        // 2. 构建消息历史（转换为 ApiMessage 格式）
        let mut api_messages: Vec<ApiMessage> = Vec::new();
        let agent_system_prompt = system_prompt.unwrap_or_else(|| {
            format!(
                "你是一个智能体助手，当前专注领域：{}\n\
                 当用户提出需求时，优先使用提供的工具完成任务，工具执行后根据真实结果回答。\n\
                 如果参数不足或工具执行失败，请明确告知原因。回复使用中文。",
                cat_label
            )
        });
        api_messages.push(ApiMessage {
            role: "system".to_string(),
            content: Some(agent_system_prompt),
            tool_calls: None,
            tool_call_id: None,
            name: None,
        });

        for msg in &messages {
            match msg.role.as_str() {
                "user" | "assistant" => {
                    api_messages.push(ApiMessage {
                        role: msg.role.clone(),
                        content: Some(msg.content.clone()),
                        tool_calls: None,
                        tool_call_id: None,
                        name: None,
                    });
                }
                "tool" => {
                    api_messages.push(ApiMessage {
                        role: "tool".to_string(),
                        content: Some(msg.content.clone()),
                        tool_calls: None,
                        tool_call_id: msg.tool_call_id.clone(),
                        name: msg.tool_name.clone(),
                    });
                }
                _ => {}
            }
        }

        api_messages.push(ApiMessage {
            role: "user".to_string(),
            content: Some(user_message),
            tool_calls: None,
            tool_call_id: None,
            name: None,
        });

        // 3. 多轮 Tool Loop
        let mut round = 0u32;
        let mut executed_tool_calls: Vec<AgentToolCall> = Vec::new();
        let now_secs = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        let context = PluginContext {
            persona_id: "agent".to_string(),
            session_id: format!("agent_{}", now_secs),
            extra: std::collections::HashMap::new(),
        };

        let tools_opt = if tools.is_empty() { None } else { Some(tools) };

        loop {
            if round >= self.config.max_tool_rounds {
                let msg = "工具调用轮次已达上限".to_string();
                Self::emit_event(app_handle, event_name, AgentEvent::Error { message: msg.clone() });
                return Err(msg);
            }
            round += 1;

            let response = match llm_service.send_chat(provider, api_messages.clone(), tools_opt.clone()).await {
                Ok(resp) => resp,
                Err(e) => {
                    let msg = e.to_string();
                    Self::emit_event(app_handle, event_name, AgentEvent::Error { message: msg.clone() });
                    return Err(msg);
                }
            };

            let Some(choice) = response.choices.first() else {
                let msg = "LLM 返回空响应".to_string();
                Self::emit_event(app_handle, event_name, AgentEvent::Error { message: msg.clone() });
                return Err(msg);
            };

            let tool_calls = choice.message.tool_calls.clone().unwrap_or_default();
            if tool_calls.is_empty() {
                let final_text = choice.message.content.clone().unwrap_or_default();
                if !final_text.is_empty() {
                    let chars: Vec<char> = final_text.chars().collect();
                    for chunk in chars.chunks(16) {
                        Self::emit_event(
                            app_handle,
                            event_name,
                            AgentEvent::Content(chunk.iter().collect()),
                        );
                    }
                }
                Self::emit_event(
                    app_handle,
                    event_name,
                    AgentEvent::Done { tool_calls: executed_tool_calls },
                );
                return Ok(final_text);
            }

            // 将助手的工具调用请求写入上下文
            api_messages.push(ApiMessage {
                role: "assistant".to_string(),
                content: choice.message.content.clone(),
                tool_calls: Some(tool_calls.clone()),
                tool_call_id: None,
                name: None,
            });

            for tc in tool_calls {
                let tool_name = tc.function.name.clone();
                let parsed_args: serde_json::Value = serde_json::from_str(&tc.function.arguments)
                    .unwrap_or_else(|_| json!({}));
                let started_at = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_millis() as i64;

                Self::emit_event(
                    app_handle,
                    event_name,
                    AgentEvent::ToolStart {
                        name: tool_name.clone(),
                        args: parsed_args.clone(),
                    },
                );

                let result = self.registry.execute_plugin(&tool_name, &parsed_args, &context).await;
                let finished_at = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_millis() as i64;

                Self::emit_event(
                    app_handle,
                    event_name,
                    AgentEvent::ToolResult {
                        name: tool_name.clone(),
                        result: result.content.clone(),
                        success: result.success,
                    },
                );

                executed_tool_calls.push(AgentToolCall {
                    id: tc.id.clone(),
                    name: tool_name.clone(),
                    arguments: parsed_args,
                    status: if result.success { ToolCallStatus::Success } else { ToolCallStatus::Failed },
                    result: Some(result.content.clone()),
                    started_at,
                    finished_at: Some(finished_at),
                });

                api_messages.push(ApiMessage {
                    role: "tool".to_string(),
                    content: Some(result.content),
                    tool_calls: None,
                    tool_call_id: Some(tc.id),
                    name: Some(tool_name),
                });
            }
        }
    }

    /// 列出所有技能元数据
    pub fn list_all_skills(&self) -> Vec<crate::models::agent::SkillMeta> {
        let plugins = self.registry.list_plugins();
        plugins.iter().map(|p| {
            let name = &p.name;
            let (category, cli_deps, desc) = Self::infer_skill_meta_from_name(name);

            crate::models::agent::SkillMeta {
                id: name.clone(),
                name: Self::skill_display_name(name),
                description: desc,
                category,
                cli_deps,
                enabled: p.is_enabled,
                is_builtin: true,
                version: "0.1.0".to_string(),
            }
        }).collect()
    }

    /// 根据技能名推断元数据（公开供命令层使用）
    pub fn infer_skill_meta_from_name(name: &str) -> (SkillCategory, Vec<String>, String) {
        match name {
            "doc_convert" => (
                SkillCategory::Office,
                vec!["pandoc".to_string()],
                "文档格式转换（PDF/Word/Markdown/HTML互转）".to_string(),
            ),
            "ppt_generate" => (
                SkillCategory::Office,
                vec!["python".to_string()],
                "根据内容自动生成 PPT 演示文稿".to_string(),
            ),
            "excel_process" => (
                SkillCategory::Office,
                vec!["python".to_string()],
                "Excel 数据处理与分析".to_string(),
            ),
            "pdf_merge" => (
                SkillCategory::Office,
                vec!["pdftk".to_string(), "qpdf".to_string()],
                "多个 PDF 文件合并或拆分".to_string(),
            ),
            "video_trim" => (
                SkillCategory::Media,
                vec!["ffmpeg".to_string()],
                "视频裁剪、片段提取".to_string(),
            ),
            "audio_extract" => (
                SkillCategory::Media,
                vec!["ffmpeg".to_string()],
                "从视频中提取音频".to_string(),
            ),
            "subtitle_gen" => (
                SkillCategory::Media,
                vec!["whisper".to_string()],
                "语音/视频自动生成字幕".to_string(),
            ),
            "gif_create" => (
                SkillCategory::Media,
                vec!["ffmpeg".to_string()],
                "视频片段转 GIF 动图".to_string(),
            ),
            "code_run" => (
                SkillCategory::Dev,
                vec!["python".to_string(), "node".to_string()],
                "运行 Python/JavaScript/Shell 代码片段".to_string(),
            ),
            "git_operation" => (
                SkillCategory::Dev,
                vec!["git".to_string()],
                "Git 操作：提交/分支/合并/日志查看".to_string(),
            ),
            "api_test" => (
                SkillCategory::Dev,
                vec!["curl".to_string()],
                "HTTP API 测试与调试".to_string(),
            ),
            "json_format" => (
                SkillCategory::Dev,
                vec!["jq".to_string(), "python".to_string()],
                "JSON 格式化、校验与转换".to_string(),
            ),
            "web_search" => (
                SkillCategory::AiAssistant,
                vec![],
                "联网搜索信息".to_string(),
            ),
            "summarize" => (
                SkillCategory::AiAssistant,
                vec![],
                "长文摘要与关键点提取".to_string(),
            ),
            "translate" => (
                SkillCategory::AiAssistant,
                vec![],
                "多语言翻译".to_string(),
            ),
            "ocr_recognize" => (
                SkillCategory::AiAssistant,
                vec!["tesseract".to_string()],
                "图片文字识别（OCR）".to_string(),
            ),
            // 现有内置插件
            "alarm" => (
                SkillCategory::AiAssistant,
                vec![],
                "设置定时闹钟提醒".to_string(),
            ),
            "alarm_at_time" => (
                SkillCategory::AiAssistant,
                vec![],
                "在指定时间设置闹钟".to_string(),
            ),
            "schedule" => (
                SkillCategory::Office,
                vec![],
                "添加日程安排".to_string(),
            ),
            "web_search_plugin" => (
                SkillCategory::AiAssistant,
                vec![],
                "互联网搜索".to_string(),
            ),
            "memory_search" => (
                SkillCategory::AiAssistant,
                vec![],
                "搜索记忆库".to_string(),
            ),
            "current_time" => (
                SkillCategory::AiAssistant,
                vec![],
                "获取当前时间".to_string(),
            ),
            "nickname" => (
                SkillCategory::AiAssistant,
                vec![],
                "生成昵称建议".to_string(),
            ),
            "sticker" => (
                SkillCategory::Media,
                vec![],
                "发送表情包".to_string(),
            ),
            "image_gen" => (
                SkillCategory::Media,
                vec![],
                "AI 图片生成".to_string(),
            ),
            _ => (
                SkillCategory::AiAssistant,
                vec![],
                format!("{} 技能", name),
            ),
        }
    }

    /// 技能ID → 显示名称（公开）
    pub fn skill_display_name(name: &str) -> String {
        match name {
            "doc_convert" => "文档转换",
            "ppt_generate" => "PPT 生成",
            "excel_process" => "Excel 处理",
            "pdf_merge" => "PDF 合并",
            "video_trim" => "视频裁剪",
            "audio_extract" => "音频提取",
            "subtitle_gen" => "字幕生成",
            "gif_create" => "GIF 制作",
            "code_run" => "代码执行",
            "git_operation" => "Git 操作",
            "api_test" => "API 测试",
            "json_format" => "JSON 格式化",
            "web_search" => "网络搜索",
            "summarize" => "智能摘要",
            "translate" => "翻译",
            "ocr_recognize" => "文字识别",
            "alarm" => "闹钟提醒",
            "alarm_at_time" => "定时闹钟",
            "schedule" => "日程安排",
            "web_search_plugin" => "网页搜索",
            "memory_search" => "记忆搜索",
            "current_time" => "当前时间",
            "nickname" => "昵称建议",
            "sticker" => "表情包",
            "image_gen" => "AI 生图",
            other => other,
        }.to_string()
    }

    /// 推送事件到前端
    fn emit_event(app_handle: &AppHandle, event_name: &str, event: AgentEvent) {
        let payload = serde_json::to_value(&event).unwrap_or_else(|_| json!({}));
        let _ = app_handle.emit(event_name, payload);
    }
}
