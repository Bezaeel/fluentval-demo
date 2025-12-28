use std::sync::Arc;
use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use tower::ServiceExt;
use fluentval_demo::{
    AppState,
    core::BezResult,
    customer::{CreateCustomerRequest, CustomerEndpoint, MockCustomerHandlerTrait},
    data_access::DbContext,
};
use sqlx::postgres::PgPoolOptions;

/// Helper to create a mock database pool for testing
fn create_test_pool() -> DbContext {
    // Use a dummy connection string - we won't actually connect in unit tests
    // The mock handler will intercept calls before they reach the database
    PgPoolOptions::new()
        .max_connections(1)
        .connect_lazy("postgres://test:test@localhost:5432/test")
        .expect("Failed to create lazy pool")
}

/// Helper to create test AppState with a mocked handler
fn create_test_app_state(
    pool: DbContext,
    mock_handler: MockCustomerHandlerTrait,
) -> AppState {
    AppState {
        db_context: pool,
        customer_handler: Arc::new(mock_handler),
    }
}

/// Helper to create a test request body
fn create_test_request() -> CreateCustomerRequest {
    CreateCustomerRequest {
        id: uuid::Uuid::new_v4(),
        name: "John Doe".to_string(),
        email: "john@example.com".to_string(),
        phone: "1234567890".to_string(),
        alt_phone: "0987654321".to_string(),
        referral_phone: None,
        address: "123 Test Street".to_string(),
        tenure: 12,
    }
}

#[tokio::test]
async fn create_customer_returns_success_when_handler_succeeds() {
    // Arrange
    let pool = create_test_pool();
    let mut mock_handler = MockCustomerHandlerTrait::new();

    mock_handler
        .expect_create_customer()
        .times(1)
        .returning(|_| BezResult::success_with_message(None, Some("Customer created".to_string())));

    let app_state = create_test_app_state(pool, mock_handler);
    let app = CustomerEndpoint::routes().with_state(app_state);

    let request_body = create_test_request();

    // Act
    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/prospects")
                .header("content-type", "application/json")
                .body(Body::from(serde_json::to_string(&request_body).unwrap()))
                .unwrap(),
        )
        .await
        .unwrap();

    // Assert - Success with no value returns just OK status
    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn create_customer_returns_bad_request_when_validation_fails() {
    // Arrange
    let pool = create_test_pool();
    let mut mock_handler = MockCustomerHandlerTrait::new();

    mock_handler
        .expect_create_customer()
        .times(1)
        .returning(|_| {
            BezResult::invalid_with_message(
                "Validation failed".to_string(),
                Some(fluentval_demo::core::ValidationError {
                    errors: vec!["Email is invalid".to_string()],
                }),
            )
        });

    let app_state = create_test_app_state(pool, mock_handler);
    let app = CustomerEndpoint::routes().with_state(app_state);

    let request_body = create_test_request();

    // Act
    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/prospects")
                .header("content-type", "application/json")
                .body(Body::from(serde_json::to_string(&request_body).unwrap()))
                .unwrap(),
        )
        .await
        .unwrap();

    // Assert - Invalid returns BAD_REQUEST
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);

    let body = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let body_str = String::from_utf8(body.to_vec()).unwrap();
    assert!(body_str.contains("Validation failed"));
    assert!(body_str.contains("Email is invalid"));
}

#[tokio::test]
async fn create_customer_returns_internal_error_when_handler_fails() {
    // Arrange
    let pool = create_test_pool();
    let mut mock_handler = MockCustomerHandlerTrait::new();

    mock_handler
        .expect_create_customer()
        .times(1)
        .returning(|_| {
            BezResult::error(
                vec!["Database connection failed".to_string()],
                Some("Internal error".to_string()),
            )
        });

    let app_state = create_test_app_state(pool, mock_handler);
    let app = CustomerEndpoint::routes().with_state(app_state);

    let request_body = create_test_request();

    // Act
    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/prospects")
                .header("content-type", "application/json")
                .body(Body::from(serde_json::to_string(&request_body).unwrap()))
                .unwrap(),
        )
        .await
        .unwrap();

    // Assert - Error returns INTERNAL_SERVER_ERROR
    assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);

    let body = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let body_str = String::from_utf8(body.to_vec()).unwrap();
    assert!(body_str.contains("Database connection failed"));
}

#[tokio::test]
async fn create_customer_returns_bad_request_for_invalid_json() {
    // Arrange
    let pool = create_test_pool();
    let mock_handler = MockCustomerHandlerTrait::new();
    // Handler should not be called for invalid JSON

    let app_state = create_test_app_state(pool, mock_handler);
    let app = CustomerEndpoint::routes().with_state(app_state);

    // Act
    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/prospects")
                .header("content-type", "application/json")
                .body(Body::from("{ invalid json }"))
                .unwrap(),
        )
        .await
        .unwrap();

    // Assert - Invalid JSON returns BAD_REQUEST (400)
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn create_customer_calls_handler_with_correct_request() {
    // Arrange
    let pool = create_test_pool();
    let mut mock_handler = MockCustomerHandlerTrait::new();

    let expected_email = "test@example.com".to_string();
    let expected_email_clone = expected_email.clone();

    mock_handler
        .expect_create_customer()
        .times(1)
        .withf(move |req| req.email == expected_email_clone)
        .returning(|_| BezResult::success(None));

    let app_state = create_test_app_state(pool, mock_handler);
    let app = CustomerEndpoint::routes().with_state(app_state);

    let mut request_body = create_test_request();
    request_body.email = expected_email;

    // Act
    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/prospects")
                .header("content-type", "application/json")
                .body(Body::from(serde_json::to_string(&request_body).unwrap()))
                .unwrap(),
        )
        .await
        .unwrap();

    // Assert
    assert_eq!(response.status(), StatusCode::OK);
}
