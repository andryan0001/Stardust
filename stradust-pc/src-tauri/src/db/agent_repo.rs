use rusqlite::{params, Connection};

use crate::db::database::DbError;
use crate::models::agent::{AgentMessage, AgentSession, SkillCategory};

pub fn create_session(conn: &Connection, session: &AgentSession) -> Result<(), DbError> {
    let messages_json = serde_json::to_string(&session.messages).unwrap_or_else(|_| "[]".to_string());
    let category_str = match session.active_category {
        SkillCategory::Office => "office",
        SkillCategory::Media => "media",
        SkillCategory::Dev => "dev",
        SkillCategory::AiAssistant => "ai_assistant",
    };

    conn.execute(
        "INSERT OR REPLACE INTO agent_sessions (id, title, messages, active_category, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![
            session.id,
            session.title,
            messages_json,
            category_str,
            session.created_at,
            session.updated_at
        ],
    )
    .map_err(|e| DbError::QueryFailed(e.to_string()))?;

    Ok(())
}

pub fn list_sessions(conn: &Connection) -> Result<Vec<AgentSession>, DbError> {
    let mut stmt = conn
        .prepare(
            "SELECT id, title, messages, active_category, created_at, updated_at
             FROM agent_sessions ORDER BY updated_at DESC",
        )
        .map_err(|e| DbError::QueryFailed(e.to_string()))?;

    let sessions = stmt
        .query_map([], |row| {
            let messages_str: String = row.get(2)?;
            let cat_str: String = row.get(3)?;
            let messages: Vec<AgentMessage> = serde_json::from_str(&messages_str).unwrap_or_default();
            let active_category = match cat_str.as_str() {
                "office" => SkillCategory::Office,
                "media" => SkillCategory::Media,
                "dev" => SkillCategory::Dev,
                _ => SkillCategory::AiAssistant,
            };
            Ok(AgentSession {
                id: row.get(0)?,
                title: row.get(1)?,
                messages,
                created_at: row.get(4)?,
                updated_at: row.get(5)?,
                active_category,
            })
        })
        .map_err(|e| DbError::QueryFailed(e.to_string()))?
        .filter_map(|s| s.ok())
        .collect();

    Ok(sessions)
}

pub fn append_messages(
    conn: &Connection,
    session_id: &str,
    new_messages: &[AgentMessage],
    updated_at: i64,
) -> Result<(), DbError> {
    let existing: Option<String> = conn
        .query_row(
            "SELECT messages FROM agent_sessions WHERE id = ?1",
            params![session_id],
            |row| row.get(0),
        )
        .ok();

    if let Some(messages_str) = existing {
        let mut messages: Vec<AgentMessage> = serde_json::from_str(&messages_str).unwrap_or_default();
        messages.extend_from_slice(new_messages);
        let json = serde_json::to_string(&messages).unwrap_or_else(|_| "[]".to_string());
        conn.execute(
            "UPDATE agent_sessions SET messages = ?1, updated_at = ?2 WHERE id = ?3",
            params![json, updated_at, session_id],
        )
        .map_err(|e| DbError::QueryFailed(e.to_string()))?;
    }

    Ok(())
}
