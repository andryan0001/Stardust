use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CalendarEventType {
    Schedule,
    Anniversary,
    Birthday,
    Reminder,
    Alarm,
    Custom,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CalendarEvent {
    pub id: String,
    pub persona_id: String,
    pub title: String,
    pub description: Option<String>,
    pub event_type: CalendarEventType,
    pub start_time: NaiveDateTime,
    pub end_time: Option<NaiveDateTime>,
    pub is_all_day: bool,
    pub recurrence: Option<String>,
    pub reminder_minutes: Option<i32>,
    pub color: Option<String>,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AddEventRequest {
    pub persona_id: String,
    pub title: String,
    pub description: Option<String>,
    pub event_type: CalendarEventType,
    pub start_time: String,
    pub end_time: Option<String>,
    pub is_all_day: Option<bool>,
    pub recurrence: Option<String>,
    pub reminder_minutes: Option<i32>,
    pub color: Option<String>,
}
