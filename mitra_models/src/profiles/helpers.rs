use uuid::Uuid;

use crate::database::{DatabaseClient, DatabaseError};

use super::queries::{
    get_profile_by_acct,
    get_profile_by_alias,
    get_profile_by_id,
    get_remote_profile_by_actor_id,
    search_profiles_by_did_only,
};
use super::types::DbActorProfile;

pub async fn get_profile_by_id_or_acct(
    db_client: &impl DatabaseClient,
    profile_id_or_acct: &str,
) -> Result<DbActorProfile, DatabaseError> {
    if let Ok(profile_id) = Uuid::parse_str(profile_id_or_acct) {
        if let Ok(profile) = get_profile_by_id(db_client, profile_id).await {
            return Ok(profile);
        }
    }
    if let Ok(profile) = get_profile_by_acct(db_client, profile_id_or_acct).await {
        return Ok(profile);
    }
    if profile_id_or_acct.starts_with("http") {
        if let Ok(profile) = get_remote_profile_by_actor_id(db_client, profile_id_or_acct).await {
            return Ok(profile);
        }
        if let Ok(profile) = get_profile_by_alias(db_client, profile_id_or_acct).await {
            return Ok(profile);
        }
    }
    // Fallback to searching by username
    let maybe_row = db_client.query_opt(
        "SELECT actor_profile FROM actor_profile WHERE username = $1",
        &[&profile_id_or_acct],
    ).await?;
    if let Some(row) = maybe_row {
        return Ok(DbActorProfile::try_from(&row)?);
    }
    Err(DatabaseError::NotFound("profile"))
}

pub async fn find_declared_aliases(
    db_client: &impl DatabaseClient,
    profile: &DbActorProfile,
) -> Result<Vec<(String, Option<DbActorProfile>)>, DatabaseError> {
    let mut aliases = vec![];
    for actor_id in profile.aliases.clone().into_actor_ids() {
        let maybe_alias = match get_remote_profile_by_actor_id(
            db_client,
            &actor_id,
        ).await {
            Ok(alias) => Some(alias),
            // Unknown or local actor
            Err(DatabaseError::NotFound(_)) => None,
            Err(other_error) => return Err(other_error),
        };
        aliases.push((actor_id, maybe_alias));
    };
    Ok(aliases)
}

pub async fn find_verified_aliases(
    db_client: &impl DatabaseClient,
    profile: &DbActorProfile,
) -> Result<Vec<DbActorProfile>, DatabaseError> {
    let mut aliases: Vec<DbActorProfile> = vec![];
    for identity_proof in profile.identity_proofs.inner() {
        let profiles = search_profiles_by_did_only(
            db_client,
            &identity_proof.issuer,
        ).await?;
        for linked_profile in profiles {
            if linked_profile.id == profile.id {
                continue;
            };
            if aliases.iter().any(|alias| alias.id == linked_profile.id) {
                continue;
            };
            aliases.push(linked_profile);
        };
    };
    Ok(aliases)
}
