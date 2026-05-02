use actix_web::{web, HttpResponse, Scope};
use actix_web_httpauth::extractors::bearer::BearerAuth;
use uuid::Uuid;

use mitra_models::{
    ads::queries::{create_ad, delete_ad, get_ad_by_id, get_ads_by_user, update_ad},
    ads::types::{AdCreateData, AdUpdateData, AdStatus},
    database::{db_client_await, get_database_client, DatabaseConnectionPool},
};
use mitra_services::ads::launch_ad_logic;

use crate::mastodon_api::{auth::get_current_user, errors::MastodonError};

async fn list_ads(
    auth: BearerAuth,
    db_pool: web::Data<DatabaseConnectionPool>,
) -> Result<HttpResponse, MastodonError> {
    let db_client = db_client_await!(&db_pool);
    let user = get_current_user(db_client, auth.token()).await?;
    let ads = get_ads_by_user(db_client, user.id).await?;
    Ok(HttpResponse::Ok().json(ads))
}

async fn create_ad_view(
    auth: BearerAuth,
    db_pool: web::Data<DatabaseConnectionPool>,
    data: web::Json<AdCreateData>,
) -> Result<HttpResponse, MastodonError> {
    let db_client = db_client_await!(&db_pool);
    let user = get_current_user(db_client, auth.token()).await?;
    let ad = create_ad(db_client, user.id, data.into_inner()).await?;
    Ok(HttpResponse::Ok().json(ad))
}

async fn get_ad_view(
    auth: BearerAuth,
    db_pool: web::Data<DatabaseConnectionPool>,
    ad_id: web::Path<Uuid>,
) -> Result<HttpResponse, MastodonError> {
    let db_client = db_client_await!(&db_pool);
    let user = get_current_user(db_client, auth.token()).await?;
    let ad = get_ad_by_id(db_client, *ad_id).await?;
    if ad.user_id != user.id {
        return Err(MastodonError::PermissionError);
    }
    Ok(HttpResponse::Ok().json(ad))
}

async fn update_ad_view(
    auth: BearerAuth,
    db_pool: web::Data<DatabaseConnectionPool>,
    ad_id: web::Path<Uuid>,
    data: web::Json<AdUpdateData>,
) -> Result<HttpResponse, MastodonError> {
    let db_client = db_client_await!(&db_pool);
    let user = get_current_user(db_client, auth.token()).await?;
    let ad = get_ad_by_id(db_client, *ad_id).await?;
    if ad.user_id != user.id {
        return Err(MastodonError::PermissionError);
    }
    let ad = update_ad(db_client, *ad_id, data.into_inner()).await?;
    Ok(HttpResponse::Ok().json(ad))
}

async fn delete_ad_view(
    auth: BearerAuth,
    db_pool: web::Data<DatabaseConnectionPool>,
    ad_id: web::Path<Uuid>,
) -> Result<HttpResponse, MastodonError> {
    let db_client = db_client_await!(&db_pool);
    let user = get_current_user(db_client, auth.token()).await?;
    let ad = get_ad_by_id(db_client, *ad_id).await?;
    if ad.user_id != user.id {
        return Err(MastodonError::PermissionError);
    }
    delete_ad(db_client, *ad_id).await?;
    Ok(HttpResponse::NoContent().finish())
}

async fn launch_ad_view(
    auth: BearerAuth,
    db_pool: web::Data<DatabaseConnectionPool>,
    ad_id: web::Path<Uuid>,
) -> Result<HttpResponse, MastodonError> {
    let db_client = db_client_await!(&db_pool);
    let user = get_current_user(db_client, auth.token()).await?;
    let ad = get_ad_by_id(db_client, *ad_id).await?;
    if ad.user_id != user.id {
        return Err(MastodonError::PermissionError);
    }
    
    // Update status to Launched
    let update_data = AdUpdateData {
        search_terms: None,
        qualifying_instructions: None,
        outreach_instructions: None,
        auto_send: None,
        status: Some(AdStatus::Launched),
    };
    let ad = update_ad(db_client, *ad_id, update_data).await?;
    
    // Trigger logic
    launch_ad_logic(db_client, &ad)
        .await
        .map_err(|e| MastodonError::InternalError(e.to_string()))?;
    
    Ok(HttpResponse::Ok().json(ad))
}

pub fn ads_api_scope() -> Scope {
    web::scope("/v1/ads")
        .route("", web::get().to(list_ads))
        .route("", web::post().to(create_ad_view))
        .route("/{id}", web::get().to(get_ad_view))
        .route("/{id}", web::put().to(update_ad_view))
        .route("/{id}", web::delete().to(delete_ad_view))
        .route("/{id}/launch", web::post().to(launch_ad_view))
}
