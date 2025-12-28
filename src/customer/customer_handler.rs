use async_trait::async_trait;
use fluentval::Validator;
use mockall::automock;
use std::sync::Arc;
use crate::core::{BezResult, ValidationError};
use crate::customer::customer_dto::CreateCustomerRequest;
use crate::customer::customer_entity::Customer;
use crate::customer::customer_validator::create_customer_validator;
use crate::data_access::DbContext;
use chrono::{Utc};

/// Trait for handling customer creation
#[automock]
#[async_trait]
pub trait CustomerHandlerTrait: Send + Sync {
    async fn create_customer(&self, command: CreateCustomerRequest) -> BezResult<()>;
}

pub struct CustomerHandler {
    db_context: Arc<DbContext>,
}

// methods for this trait
impl CustomerHandler {
    pub fn new(db_context: Arc<DbContext>) -> Self {
        Self { db_context }
    }
}

// trait implementation
#[async_trait]
impl CustomerHandlerTrait for CustomerHandler {
    async fn create_customer(&self, command: CreateCustomerRequest) -> BezResult<()> {
        let validation_result = create_customer_validator().validate(&command);
        if !validation_result.is_valid() {
            let errors: Vec<String> = validation_result
                .errors()
                .iter()
                .map(|error| error.to_string())
                .collect();

            return BezResult::invalid_with_message(
                "Validation failed".to_string(),
                Some(ValidationError { errors }),
            );
        }

        // Check if customer exists by ID or email
        let existing_customer =
            match sqlx::query_as::<_, Customer>("SELECT * FROM customers WHERE email = $1")
                .bind(&command.email)
                .fetch_optional(self.db_context.as_ref())
                .await
            {
                Ok(customer) => customer,
                Err(e) => {
                    return BezResult::error(
                        vec![format!("Database error: {}", e)],
                        Some("Failed to check if customer exists".to_string()),
                    );
                }
            };

        if let Some(existing) = existing_customer {
            let mut errors = Vec::new();
            if existing.email == command.email {
                errors.push("A customer with this email already exists".to_string());
            }

            return BezResult::invalid_with_message(
                "Customer already exists".to_string(),
                Some(ValidationError { errors }),
            );
        }

        // Insert new customer
        let entity = command.map_to_entity();
        match sqlx::query(
            r#"
            INSERT INTO customers (id, name, email, phone, alternative_phone, created_by, created_at, updated_by, updated_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
            "#,
        )
            .bind(entity.id)
            .bind(entity.name)
            .bind(entity.email)
            .bind(entity.primary_phone)
            .bind(entity.alt_phone)
            .bind(entity.address)
            .bind(entity.tenure)
            .bind(entity.rank.to_string())
            .bind(entity.created_at)
            .bind(entity.updated_at.unwrap_or(Utc::now()))
            .execute(self.db_context.as_ref())
            .await
        {
            Ok(_) => {}
            Err(e) => {
                return BezResult::error(
                    vec![format!("Database error: {}", e)],
                    Some("Failed to create customer".to_string()),
                );
            }
        };

        BezResult::success_with_message(None, Some("Customer created successfully".to_string()))
    }
}
