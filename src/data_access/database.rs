use sqlx::{PgConnection, PgPool};
use thiserror::Error;

use crate::data_access::postgres::{PostgresConnection, PostgresOptions};

pub type DbContext = PgPool;
pub type DatabaseConnection = PgConnection;

#[derive(Clone, Debug)]
pub struct DatabaseOptions {
    pub postgres: PostgresOptions,
}

pub struct Database;

impl Database {
    pub async fn connect(options: DatabaseOptions) -> Result<DbContext, DatabaseError> {
        let db = PostgresConnection::connect(options).await?;
        Ok(db.pool().clone())
    }
}

#[derive(Error, Debug)]
pub enum DatabaseError {
    #[error(transparent)]
    SQLxError(#[from] sqlx::Error),
    #[error(transparent)]
    SQLxMigrateError(#[from] sqlx::migrate::MigrateError),
}
