use axum::extract::State;
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::{Json, Router};
use crate::AppState;
use crate::customer::CreateCustomerRequest;

pub struct CustomerEndpoint;

impl CustomerEndpoint {
    pub fn routes() -> Router<AppState> {
        Router::new()
            .route("/prospects", post(Self::create_customer))
    }

    pub async fn create_customer(
        State(state): State<AppState>,
        Json(request): Json<CreateCustomerRequest>,
    ) -> Response {
        state.customer_handler.create_customer(request).await.into_response()
    }
}