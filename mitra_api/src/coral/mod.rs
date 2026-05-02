pub mod views;

use actix_web::{web, Scope};

pub fn coral_api_scope() -> Scope {
    web::scope("/api/v1/coral")
        .route("/callback/{ad_owner_id}/{author_id}/{session_id}/{agent_id}", web::post().to(views::coral_callback))
}
