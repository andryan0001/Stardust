use serde::{Deserialize, Deserializer, Serialize};

fn deserialize_opt_trigger_events<'de, D>(deserializer: D) -> Result<Option<String>, D::Error>
where
    D: Deserializer<'de>,
{
    let val = Option::<serde_json::Value>::deserialize(deserializer)?;
    match val {
        None | Some(serde_json::Value::Null) => Ok(None),
        Some(serde_json::Value::String(s)) => Ok(Some(s)),
        Some(other) => serde_json::to_string(&other).map(Some).map_err(serde::de::Error::custom),
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PixelPet {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub reference_image_path: Option<String>,
    pub base_prompt: String,
    pub negative_prompt: Option<String>,
    pub sprite_width: i32,
    pub sprite_height: i32,
    pub fps: i32,
    pub scale: f64,
    pub render_mode: String,
    pub is_active: bool,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreatePetRequest {
    pub name: String,
    pub description: Option<String>,
    pub reference_image_path: Option<String>,
    pub base_prompt: String,
    pub negative_prompt: Option<String>,
    pub sprite_width: Option<i32>,
    pub sprite_height: Option<i32>,
    pub fps: Option<i32>,
    pub scale: Option<f64>,
    pub render_mode: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PixelFrame {
    pub id: String,
    pub action_id: String,
    pub frame_index: i32,
    pub image_path: String,
    pub image_hash: Option<String>,
    pub prompt_used: String,
    pub status: String,
    pub generated_at: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PetAction {
    pub id: String,
    pub pet_id: String,
    pub name: String,
    pub display_name: String,
    pub description: Option<String>,
    pub prompt: String,
    pub frame_count: i32,
    pub frame_duration: i32,
    pub loop_mode: String,
    pub is_builtin: bool,
    #[serde(default, deserialize_with = "deserialize_opt_trigger_events")]
    pub trigger_events: Option<String>,
    pub sort_order: i32,
    pub created_at: i64,
    #[serde(default)]
    pub frames: Vec<PixelFrame>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateActionRequest {
    pub pet_id: String,
    pub name: String,
    pub display_name: String,
    pub description: Option<String>,
    pub prompt: String,
    pub frame_count: Option<i32>,
    pub frame_duration: Option<i32>,
    pub loop_mode: Option<String>,
    pub trigger_events: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PixelGenConfig {
    pub provider: String,
    pub api_url: Option<String>,
    pub api_key: Option<String>,
    pub model: Option<String>,
    pub style_prompt: String,
    pub size: String,
    pub steps: i32,
    pub cfg_scale: f64,
    pub batch_size: i32,
}

impl Default for PixelGenConfig {
    fn default() -> Self {
        Self {
            provider: "custom".to_string(),
            api_url: None,
            api_key: None,
            model: None,
            style_prompt: String::new(),
            size: "64x64".to_string(),
            steps: 20,
            cfg_scale: 7.0,
            batch_size: 1,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateGenConfigRequest {
    pub provider: Option<String>,
    pub api_url: Option<String>,
    pub api_key: Option<String>,
    pub model: Option<String>,
    pub style_prompt: Option<String>,
    pub size: Option<String>,
    pub steps: Option<i32>,
    pub cfg_scale: Option<f64>,
    pub batch_size: Option<i32>,
}
