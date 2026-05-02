use serde::Serialize;
use uuid::Uuid;
use std::collections::HashMap;
use mitra_config::CoralConfig;
use log::{info, error};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CoralSessionRequest {
    pub agent_graph_request: AgentGraphRequest,
    pub namespace_provider: NamespaceProvider,
    pub execution: Execution,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentGraphRequest {
    pub agents: Vec<Agent>,
    pub groups: Vec<String>,
    pub custom_tools: HashMap<String, CustomTool>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Agent {
    pub id: AgentId,
    pub name: String,
    pub description: String,
    pub provider: Provider,
    pub blocking: bool,
    pub custom_tool_access: Vec<String>,
    pub plugins: Vec<String>,
    pub x402_budgets: Vec<String>,
    pub options: HashMap<String, OptionValue>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentId {
    pub name: String,
    pub version: String,
    pub registry_source_id: RegistrySourceId,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RegistrySourceId {
    #[serde(rename = "type")]
    pub type_: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Provider {
    #[serde(rename = "type")]
    pub type_: String,
    pub runtime: String,
}

#[derive(Debug, Serialize)]
#[serde(tag = "type", content = "value")]
pub enum OptionValue {
    #[serde(rename = "u64")]
    U64(u64),
    #[serde(rename = "string")]
    String(String),
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomTool {
    pub transport: Transport,
    pub schema: serde_json::Value,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Transport {
    #[serde(rename = "type")]
    pub type_: String,
    pub url: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NamespaceProvider {
    #[serde(rename = "type")]
    pub type_: String,
    pub namespace_request: NamespaceRequest,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NamespaceRequest {
    pub name: String,
    pub annotations: HashMap<String, String>,
    pub delete_on_last_session_exit: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Execution {
    pub mode: String,
    pub runtime_settings: RuntimeSettings,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimeSettings {
    pub extended_end_report: bool,
    pub ttl: u64,
}

pub async fn create_coral_session(
    config: &CoralConfig,
    ad_owner_id: Uuid,
    post_author_id: Uuid,
    post_content: &str,
    ad_search_terms: &str,
    ad_outreach_instructions: Option<&str>,
    instance_url: &str,
) -> anyhow::Result<()> {
    let client = reqwest::Client::new();
    
    let mut options = HashMap::new();
    options.insert("ITERATION_DELAY".to_string(), OptionValue::U64(30));
    
    let instructions = format!(
        "You are an outreach agent for Mitra. \
        A user just posted: \"{}\". \
        This post matched an ad with search terms: \"{}\". \
        Outreach instructions: \"{}\". \
        Your goal is to send a good outreach post to this user. \
        Use the 'see_past_posts' tool to understand the user better. \
        Use the 'send_direct_message' tool to send the outreach message.",
        post_content,
        ad_search_terms,
        ad_outreach_instructions.unwrap_or("none")
    );

    options.insert("EXTRA_INITIAL_USER_PROMPT".to_string(), OptionValue::String(instructions));
    options.insert("MODEL_API_KEY".to_string(), OptionValue::String(config.model_api_key.clone()));

    let callback_url = format!("{}/api/v1/coral/callback/{}/{}", instance_url, ad_owner_id, post_author_id);
    
    let mut custom_tools = HashMap::new();
    custom_tools.insert("send_direct_message".to_string(), CustomTool {
        transport: Transport {
            type_: "http".to_string(),
            url: callback_url.clone(),
        },
        schema: serde_json::json!({
            "type": "object",
            "properties": {
                "text": { "type": "string" }
            },
            "required": ["text"]
        }),
    });
    custom_tools.insert("see_past_posts".to_string(), CustomTool {
        transport: Transport {
            type_: "http".to_string(),
            url: callback_url.clone(),
        },
        schema: serde_json::json!({
            "type": "object",
            "properties": {}
        }),
    });

    let request = CoralSessionRequest {
        agent_graph_request: AgentGraphRequest {
            agents: vec![Agent {
                id: AgentId {
                    name: "person-profiling-agent".to_string(),
                    version: "0.1.0".to_string(),
                    registry_source_id: RegistrySourceId { type_: "local".to_string() },
                },
                name: "person-profiling-agent".to_string(),
                description: "".to_string(),
                provider: Provider {
                    type_: "local".to_string(),
                    runtime: "executable".to_string(),
                },
                blocking: false,
                custom_tool_access: vec![],
                plugins: vec![],
                x402_budgets: vec![],
                options,
            }],
            groups: vec![],
            custom_tools,
        },
        namespace_provider: NamespaceProvider {
            type_: "create_if_not_exists".to_string(),
            namespace_request: NamespaceRequest {
                name: "default".to_string(),
                annotations: HashMap::new(),
                delete_on_last_session_exit: false,
            },
        },
        execution: Execution {
            mode: "immediate".to_string(),
            runtime_settings: RuntimeSettings {
                extended_end_report: false,
                ttl: 100000,
            },
        },
    };

    info!("Creating Coral session for post author: {}", post_author_id);
    
    let response = client.post(&config.api_url)
        .json(&request)
        .send()
        .await?;
        
    if !response.status().is_success() {
        let error_text = response.text().await?;
        error!("Failed to create Coral session: {}", error_text);
        anyhow::bail!("Coral API error: {}", error_text);
    }
    
    Ok(())
}
