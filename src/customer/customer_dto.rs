use chrono::Utc;
use serde::{Deserialize, Serialize};
use crate::customer::CustomerRank;
use crate::customer::customer_entity::Customer;

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct CreateCustomerRequest {
    pub id: uuid::Uuid,
    pub name: String,
    pub email: String,
    pub phone: String,
    pub alt_phone: String, //create a case where this is optional
    pub referral_phone: Option<String>,
    pub address: String,
    pub tenure: i8
}

impl CreateCustomerRequest {
    pub fn map_to_entity(&self) -> Customer {
        Customer {
            id: self.id,
            name: self.name.clone(),
            email: self.email.clone(),
            primary_phone: self.phone.clone(),
            alt_phone: self.alt_phone.clone(),
            address: self.address.clone(),
            tenure: self.tenure,
            rank: CustomerRank::Bronze.to_string(),
            created_at: Utc::now(),
            updated_at: None,
        }
    }
}

pub struct GetCustomerResponse {
    pub id: uuid::Uuid
}