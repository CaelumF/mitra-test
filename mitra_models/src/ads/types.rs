use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use tokio_postgres::Row;
use uuid::Uuid;

use crate::database::DatabaseError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(i16)]
#[serde(rename_all = "lowercase")]
pub enum AdStatus {
    Draft = 1,
    Launched = 2,
    Stopped = 3,
}

impl From<AdStatus> for i16 {
    fn from(status: AdStatus) -> Self {
        status as i16
    }
}

impl TryFrom<i16> for AdStatus {
    type Error = DatabaseError;

    fn try_from(value: i16) -> Result<Self, Self::Error> {
        match value {
            1 => Ok(AdStatus::Draft),
            2 => Ok(AdStatus::Launched),
            3 => Ok(AdStatus::Stopped),
            _ => Err(DatabaseError::type_error()),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ad {
    pub id: Uuid,
    pub user_id: Uuid,
    pub search_terms: String,
    pub qualifying_instructions: String,
    pub outreach_instructions: Option<String>,
    pub auto_send: bool,
    pub status: AdStatus,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl TryFrom<&Row> for Ad {
    type Error = DatabaseError;

    fn try_from(row: &Row) -> Result<Self, Self::Error> {
        Ok(Self {
            id: row.try_get("id")?,
            user_id: row.try_get("user_id")?,
            search_terms: row.try_get("search_terms")?,
            qualifying_instructions: row.try_get("qualifying_instructions")?,
            outreach_instructions: row.try_get("outreach_instructions")?,
            auto_send: row.try_get("auto_send")?,
            status: AdStatus::try_from(row.try_get::<_, i16>("status")?)?,
            created_at: row.try_get("created_at")?,
            updated_at: row.try_get("updated_at")?,
        })
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct AdCreateData {
    pub search_terms: String,
    pub qualifying_instructions: String,
    pub outreach_instructions: Option<String>,
    pub auto_send: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AdUpdateData {
    pub search_terms: Option<String>,
    pub qualifying_instructions: Option<String>,
    pub outreach_instructions: Option<String>,
    pub auto_send: Option<bool>,
    pub status: Option<AdStatus>,
}
