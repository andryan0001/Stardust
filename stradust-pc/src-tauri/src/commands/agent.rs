// Agent 智能体命令集
// 安全共享 AppState 中的 Arc<PluginRegistry>，并持久化会话与技能状态

use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::{Emitter, State};

use crate::agents::agent_engine::AgentEngine;
use crate::models::agent::{AgentEvent, AgentMessage, AgentSession, SkillCategory};
use crate::state::AppState;

/// 列出所有可用技能（含分类和元数据）
#[tauri::command]
pub async fn list_agent_skills(
    state: State<'_, AppState>,
) -> Result<Vec<crate::models::agent::SkillMeta>, String> {
    let engine = AgentEngine::new(Arc::clone(&state.plugin_registry));
    Ok(engine.list_all_skills())
}

/// 切换单个 Agent 技能的启用状态
#[tauri::command]
pub async fn toggle_agent_skill(
    state: State<'_, AppState>,
    skill_id: String,
    enabled: bool,
) -> Result<bool, String> {
    if !state.plugin_registry.toggle_plugin(&skill_id, enabled) {
        return Err(format!("未找到技能: {}", skill_id));
    }
    Ok(enabled)
}

/// 获取分类下的技能定义（按需注入核心API）
#[tauri::command]
pub async fn get_skill_definitions_by_category(
    state: State<'_, AppState>,
    category: String,
) -> Result<Vec<crate::models::chat::ToolDefinition>, String> {
    let engine = AgentEngine::new(Arc::clone(&state.plugin_registry));
    match SkillCategory::from_str_opt(&category) {
        None => Ok(engine.get_all_skill_definitions()),
        Some(cat) => Ok(engine.get_skills_by_category(&cat)),
    }
}

/// 发送 Agent 对话消息（带真实 LLM 多轮工具调用循环）
#[tauri::command]
pub async fn agent_chat(
    state: State<'_, AppState>,
    app_handle: tauri::AppHandle,
    session_id: Option<String>,
    message: String,
    category: String,
    history: Option<Vec<AgentMessage>>,
) -> Result<String, String> {
    let cat = SkillCategory::from_str_opt(&category);
    let history_messages = history.unwrap_or_default();

    // 读取激活的 LLM 供应商（块内获取锁并在 await 前释放）
    let provider = {
        let db = state.db.lock().map_err(|e| e.to_string())?;
        let conn = db.conn.lock().map_err(|e| e.to_string())?;
        let settings = crate::db::settings_repo::get_all_settings(&conn)
            .map_err(|e| e.to_string())?;
        match settings.active_provider_id {
            Some(ref id) => crate::db::settings_repo::get_provider(&conn, id).ok(),
            None => None,
        }
        .or_else(|| {
            let providers = crate::db::settings_repo::list_providers(&conn).ok()?;
            providers.iter().find(|p| p.is_default).cloned().or_else(|| providers.into_iter().next())
        })
    };

    let Some(provider) = provider else {
        let msg = "未配置LLM供应商，请先在设置中配置可用模型供应商".to_string();
        let _ = app_handle.emit("agent-stream", AgentEvent::Error { message: msg.clone() });
        return Err(msg);
    };

    let engine = AgentEngine::new(Arc::clone(&state.plugin_registry));
    let response = engine
        .chat(
            &app_handle,
            &state.llm_service,
            &provider,
            history_messages,
            message.clone(),
            cat,
            None,
            "agent-stream",
        )
        .await?;

    if let Some(sid) = session_id {
        let now_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as i64;
        let new_msgs = vec![
            AgentMessage {
                id: format!("msg_{}_u", now_ms),
                role: "user".to_string(),
                content: message,
                tool_calls: None,
                tool_call_id: None,
                tool_name: None,
                timestamp: now_ms,
            },
            AgentMessage {
                id: format!("msg_{}_a", now_ms + 1),
                role: "assistant".to_string(),
                content: response.clone(),
                tool_calls: None,
                tool_call_id: None,
                tool_name: None,
                timestamp: now_ms + 1,
            },
        ];
        let db = state.db.lock().map_err(|e| e.to_string())?;
        let conn = db.conn.lock().map_err(|e| e.to_string())?;
        let _ = crate::db::agent_repo::append_messages(&conn, &sid, &new_msgs, now_ms);
    }

    Ok(response)
}

/// 创建新的 Agent 会话并持久化到数据库
#[tauri::command]
pub async fn create_agent_session(
    state: State<'_, AppState>,
    title: String,
    category: String,
) -> Result<AgentSession, String> {
    let cat = SkillCategory::from_str_opt(&category).unwrap_or(SkillCategory::AiAssistant);
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as i64;

    let session = AgentSession {
        id: format!("session_{}", crate::utils::helpers::new_uuid()),
        title,
        messages: Vec::new(),
        created_at: now,
        updated_at: now,
        active_category: cat,
    };

    let db = state.db.lock().map_err(|e| e.to_string())?;
    let conn = db.conn.lock().map_err(|e| e.to_string())?;
    crate::db::agent_repo::create_session(&conn, &session).map_err(|e| e.to_string())?;

    Ok(session)
}

/// 从数据库读取所有 Agent 会话列表
#[tauri::command]
pub async fn list_agent_sessions(
    state: State<'_, AppState>,
) -> Result<Vec<AgentSession>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let conn = db.conn.lock().map_err(|e| e.to_string())?;
    crate::db::agent_repo::list_sessions(&conn).map_err(|e| e.to_string())
}

/// 检查 CLI 工具是否可用
#[tauri::command]
pub async fn check_cli_tool(tool_name: String) -> Result<bool, String> {
    use crate::agents::cli_executor::CliExecutor;
    Ok(CliExecutor::check_available(&tool_name))
}
