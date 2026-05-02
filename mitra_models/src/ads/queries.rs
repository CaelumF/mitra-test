use uuid::Uuid;
use crate::database::{DatabaseClient, DatabaseError};
use crate::ads::types::{Ad, AdCreateData, AdUpdateData};

pub async fn create_ad(
    db_client: &impl DatabaseClient,
    user_id: Uuid,
    data: AdCreateData,
) -> Result<Ad, DatabaseError> {
    let id = Uuid::new_v4();
    let row = db_client
        .query_one(
            "INSERT INTO ad (id, user_id, search_terms, qualifying_instructions, outreach_instructions, auto_send) \
             VALUES ($1, $2, $3, $4, $5, $6) \
             RETURNING *",
            &[
                &id,
                &user_id,
                &data.search_terms,
                &data.qualifying_instructions,
                &data.outreach_instructions,
                &data.auto_send,
            ],
        )
        .await?;
    Ad::try_from(&row)
}

pub async fn get_ad_by_id(
    db_client: &impl DatabaseClient,
    id: Uuid,
) -> Result<Ad, DatabaseError> {
    let row = db_client
        .query_one("SELECT * FROM ad WHERE id = $1", &[&id])
        .await?;
    Ad::try_from(&row)
}

pub async fn get_ads_by_user(
    db_client: &impl DatabaseClient,
    user_id: Uuid,
) -> Result<Vec<Ad>, DatabaseError> {
    let rows = db_client
        .query("SELECT * FROM ad WHERE user_id = $1 ORDER BY created_at DESC", &[&user_id])
        .await?;
    let mut ads = Vec::new();
    for row in rows {
        ads.push(Ad::try_from(&row)?);
    }
    Ok(ads)
}

pub async fn update_ad(
    db_client: &impl DatabaseClient,
    id: Uuid,
    data: AdUpdateData,
) -> Result<Ad, DatabaseError> {
    let ad = get_ad_by_id(db_client, id).await?;
    
    let search_terms = data.search_terms.unwrap_or(ad.search_terms);
    let qualifying_instructions = data.qualifying_instructions.unwrap_or(ad.qualifying_instructions);
    let outreach_instructions = data.outreach_instructions.or(ad.outreach_instructions);
    let auto_send = data.auto_send.unwrap_or(ad.auto_send);
    let status = data.status.unwrap_or(ad.status);

    let row = db_client
        .query_one(
            "UPDATE ad SET search_terms = $1, qualifying_instructions = $2, outreach_instructions = $3, \
             auto_send = $4, status = $5, updated_at = NOW() \
             WHERE id = $6 RETURNING *",
            &[
                &search_terms,
                &qualifying_instructions,
                &outreach_instructions,
                &auto_send,
                &(status as i16),
                &id,
            ],
        )
        .await?;
    Ad::try_from(&row)
}

pub async fn delete_ad(
    db_client: &impl DatabaseClient,
    id: Uuid,
) -> Result<(), DatabaseError> {
    db_client
        .execute("DELETE FROM ad WHERE id = $1", &[&id])
        .await?;
    Ok(())
}

pub async fn search_ads(
    db_client: &impl DatabaseClient,
    query_text: &str,
) -> Result<Vec<Ad>, DatabaseError> {
    let rows = db_client
        .query(
            "SELECT * FROM ad WHERE status = 2 AND similarity(search_terms, $1) > 0.2 ORDER BY similarity(search_terms, $1) DESC LIMIT 10",
            &[&query_text],
        )
        .await?;
    let mut ads = Vec::new();
    for row in rows {
        ads.push(Ad::try_from(&row)?);
    }
    Ok(ads)
}
