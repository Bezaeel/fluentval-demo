// Rust
use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde::Serialize;
use serde_json::json;

use crate::core::bez_result::{BezResult, ResultStatus};

impl<T> IntoResponse for BezResult<T>
where
    T: Serialize,
{
    fn into_response(self) -> Response {
        match self.status {
            ResultStatus::Success => {
                if self.value.is_none() {
                    StatusCode::OK.into_response()
                } else {
                    (StatusCode::OK, Json(self.value.expect("Success must carry value"))).into_response()
                }
            }
            ResultStatus::Invalid => {
                let body = if self.errors.is_empty() {
                    json!({ "message": self.message })
                } else {
                    json!({ "message": self.message, "errors": self.errors })
                };
                (StatusCode::BAD_REQUEST, Json(body)).into_response()
            }
            ResultStatus::NotFound => (
                StatusCode::NOT_FOUND,
                Json(json!({
                    "message": self.message,
                })),
            )
                .into_response(),
            ResultStatus::Error => (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({
                    "errors": self.errors,
                })),
            )
                .into_response(),
        }
    }
}