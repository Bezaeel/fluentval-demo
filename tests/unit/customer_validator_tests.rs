use fluentval::Validator;
use fluentval_demo::customer::{create_customer_validator, CreateCustomerRequest};
use uuid::Uuid;

/// Helper to create a valid request for testing
fn valid_request() -> CreateCustomerRequest {
    CreateCustomerRequest {
        id: Uuid::new_v4(),
        name: "John Doe".to_string(),
        email: "john@example.com".to_string(),
        phone: "1234567890".to_string(),
        alt_phone: "0987654321".to_string(),
        referral_phone: None,
        address: "123 Test Street".to_string(),
        tenure: 12,
    }
}

#[test]
fn valid_request_passes_validation() {
    let validator = create_customer_validator();
    let request = valid_request();

    let result = validator.validate(&request);

    assert!(result.is_valid());
    assert!(result.errors().is_empty());
}

// Name validation tests

#[test]
fn empty_name_fails_validation() {
    let validator = create_customer_validator();
    let mut request = valid_request();
    request.name = "".to_string();

    let result = validator.validate(&request);

    assert!(!result.is_valid());
    let errors: Vec<String> = result.errors().iter().map(|e| e.to_string()).collect();
    assert!(errors.iter().any(|e| e.to_lowercase().contains("name")));
}

#[test]
fn whitespace_only_name_fails_validation() {
    let validator = create_customer_validator();
    let mut request = valid_request();
    request.name = "   ".to_string();

    let result = validator.validate(&request);

    assert!(!result.is_valid());
}

// Email validation tests

#[test]
fn empty_email_fails_validation() {
    let validator = create_customer_validator();
    let mut request = valid_request();
    request.email = "".to_string();

    let result = validator.validate(&request);

    assert!(!result.is_valid());
    let errors: Vec<String> = result.errors().iter().map(|e| e.to_string()).collect();
    assert!(errors.iter().any(|e| e.to_lowercase().contains("email")));
}

#[test]
fn invalid_email_format_fails_validation() {
    let validator = create_customer_validator();
    let mut request = valid_request();
    request.email = "not-an-email".to_string();

    let result = validator.validate(&request);

    assert!(!result.is_valid());
    let errors: Vec<String> = result.errors().iter().map(|e| e.to_string()).collect();
    assert!(errors.iter().any(|e| e.to_lowercase().contains("email")));
}

#[test]
fn email_without_domain_fails_validation() {
    let validator = create_customer_validator();
    let mut request = valid_request();
    request.email = "john@".to_string();

    let result = validator.validate(&request);

    assert!(!result.is_valid());
}

#[test]
fn email_without_at_symbol_fails_validation() {
    let validator = create_customer_validator();
    let mut request = valid_request();
    request.email = "john.example.com".to_string();

    let result = validator.validate(&request);

    assert!(!result.is_valid());
}

// Phone validation tests

#[test]
fn empty_phone_fails_validation() {
    let validator = create_customer_validator();
    let mut request = valid_request();
    request.phone = "".to_string();

    let result = validator.validate(&request);

    assert!(!result.is_valid());
    let errors: Vec<String> = result.errors().iter().map(|e| e.to_string()).collect();
    assert!(errors.iter().any(|e| e.to_lowercase().contains("phone")));
}

// Alt phone validation tests

#[test]
fn empty_alt_phone_fails_validation() {
    let validator = create_customer_validator();
    let mut request = valid_request();
    request.alt_phone = "".to_string();

    let result = validator.validate(&request);

    assert!(!result.is_valid());
}

#[test]
fn alt_phone_same_as_phone_fails_validation() {
    let validator = create_customer_validator();
    let mut request = valid_request();
    request.phone = "1234567890".to_string();
    request.alt_phone = "1234567890".to_string();

    let result = validator.validate(&request);

    assert!(!result.is_valid());
    let errors: Vec<String> = result.errors().iter().map(|e| e.to_string()).collect();
    assert!(errors.iter().any(|e| e.contains("Alternative phone cannot be the same as phone")));
}

#[test]
fn different_alt_phone_passes_validation() {
    let validator = create_customer_validator();
    let mut request = valid_request();
    request.phone = "1234567890".to_string();
    request.alt_phone = "0987654321".to_string();

    let result = validator.validate(&request);

    assert!(result.is_valid());
}

// Multiple validation errors

#[test]
fn multiple_invalid_fields_returns_multiple_errors() {
    let validator = create_customer_validator();
    let mut request = valid_request();
    request.name = "".to_string();
    request.email = "invalid".to_string();
    request.phone = "".to_string();

    let result = validator.validate(&request);

    assert!(!result.is_valid());
    assert!(result.errors().len() >= 3);
}

