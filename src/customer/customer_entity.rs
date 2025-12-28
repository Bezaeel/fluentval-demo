use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, FromRow, Clone, Deserialize, Serialize)]
pub struct Customer {
    pub id: uuid::Uuid,
    pub name: String,
    pub email: String,
    pub primary_phone: String,
    pub alt_phone: String,
    pub address: String,
    pub tenure: i8,
    pub rank: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub enum CustomerRank {
    Bronze, Silver, Gold, Platinum
}

impl CustomerRank {
    pub fn to_string(&self) -> String {
        match self {
            CustomerRank::Bronze => "Bronze".to_string(),
            CustomerRank::Silver => "Silver".to_string(),
            CustomerRank::Gold => "Gold".to_string(),
            CustomerRank::Platinum => "Platinum".to_string(),
        }
    }
}