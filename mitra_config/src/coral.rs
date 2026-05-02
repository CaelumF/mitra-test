use serde::Deserialize;

fn default_coral_api_url() -> String {
    "http://localhost:5555".to_string()
}

fn default_coral_model_api_key() -> String {
    "replaceme".to_string()
}

#[derive(Debug, Clone, Deserialize)]
pub struct CoralConfig {
    #[serde(default = "default_coral_api_url")]
    pub api_url: String,
    #[serde(default = "default_coral_model_api_key")]
    pub model_api_key: String,
}

impl Default for CoralConfig {
    fn default() -> Self {
        Self {
            api_url: default_coral_api_url(),
            model_api_key: default_coral_model_api_key(),
        }
    }
}
