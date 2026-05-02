use actix_web::{web, HttpResponse, Responder};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use mitra_models::database::DatabaseConnectionPool;
use mitra_models::posts::queries::{create_post, get_posts_by_author};
use mitra_models::posts::types::{PostCreateData, PostContext, Visibility};
use chrono::Utc;
use log::{info, error};

#[derive(Deserialize)]
pub struct CoralCallbackPath {
    pub ad_owner_id: Uuid,
    pub author_id: Uuid,
    pub session_id: String,
    #[allow(dead_code)]
    pub agent_id: String,
}

#[derive(Deserialize)]
pub struct CoralToolCall {
    pub tool: String,
    pub arguments: serde_json::Value,
}

#[derive(Serialize)]
pub struct CoralToolResponse {
    pub result: serde_json::Value,
}

pub async fn coral_callback(
    db_pool: web::Data<DatabaseConnectionPool>,
    path: web::Path<CoralCallbackPath>,
    tool_call: web::Json<CoralToolCall>,
) -> impl Responder {
    let mut db_client = match db_pool.get().await {
        Ok(client) => client,
        Err(e) => {
            error!("Failed to get DB client from pool: {}", e);
            return HttpResponse::InternalServerError().finish();
        }
    };

    info!("Coral tool call: {} for session: {}", tool_call.tool, path.session_id);

    match tool_call.tool.as_str() {
        "send_direct_message" => {
            let text = tool_call.arguments["text"].as_str().unwrap_or("");
            let post_data = PostCreateData {
                id: None,
                content: text.to_string(),
                content_source: None,
                language: None,
                visibility: Visibility::Direct,
                is_sensitive: false,
                poll: None,
                attachments: vec![],
                mentions: vec![path.author_id],
                tags: vec![],
                links: vec![],
                emojis: vec![],
                url: None,
                object_id: None,
                context: PostContext::Top { object_id: None, audience: None },
                created_at: Utc::now(),
            };
            
            match create_post(&mut **db_client, path.ad_owner_id, post_data).await {
                Ok(_) => {
                    info!("Direct message sent to {}", path.author_id);
                    HttpResponse::Ok().json(CoralToolResponse {
                        result: serde_json::json!({"status": "sent"})
                    })
                },
                Err(e) => {
                    error!("Failed to create post: {}", e);
                    HttpResponse::InternalServerError().body(e.to_string())
                },
            }
        }
        "see_past_posts" => {
            match get_posts_by_author(
                &**db_client,
                path.author_id,
                None, // current_user_id
                true, // include_replies
                true, // include_reposts
                false, // only_pinned
                false, // only_media
                None, // max_post_id
                20, // limit
            ).await {
                Ok(posts) => {
                    let contents: Vec<String> = posts.into_iter().map(|p| p.content).collect();
                    HttpResponse::Ok().json(CoralToolResponse {
                        result: serde_json::json!({"posts": contents})
                    })
                }
                Err(e) => {
                    error!("Failed to get posts: {}", e);
                    HttpResponse::InternalServerError().body(e.to_string())
                },
            }
        }
        _ => {
            error!("Unknown tool: {}", tool_call.tool);
            HttpResponse::BadRequest().body("Unknown tool")
        }
    }
}
