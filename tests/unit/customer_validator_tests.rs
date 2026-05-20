use fluentval::Validator;
use fluentval_demo::customer::{create_customer_validator, CreateCustomerRequest};
use rstest::rstest;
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
fn request_when_all_fields_valid_should_pass() {
    let validator = create_customer_validator();
    let request = valid_request();

    let result = validator.validate(&request);

    assert!(result.is_valid());
    assert!(result.errors().is_empty());
}

// Name validation tests

#[test]
fn name_when_empty_should_fail() {
    let validator = create_customer_validator();
    let mut request = valid_request();
    request.name = "".to_string();

    let result = validator.validate(&request);

    assert!(!result.is_valid());
    let errors: Vec<String> = result.errors().iter().map(|e| e.to_string()).collect();
    assert!(errors.iter().any(|e| e.to_lowercase().contains("name")));
}

#[test]
fn name_when_whitespace_only_should_fail() {
    let validator = create_customer_validator();
    let mut request = valid_request();
    request.name = "   ".to_string();

    let result = validator.validate(&request);

    assert!(!result.is_valid());
}

// Email validation tests

#[rstest]
#[case::valid("john@example.com", true, None)]
#[case::empty("", false, Some("email"))]
#[case::no_at_or_domain("not-an-email", false, Some("email"))]
#[case::missing_domain("john@", false, Some("email"))]
#[case::missing_at_symbol("john.example.com", false, Some("email"))]
fn email_when_provided_should_be_validated(
    #[case] email: &str,
    #[case] expected_valid: bool,
    #[case] expected_error: Option<&str>,
) {
    let validator = create_customer_validator();
    let mut request = valid_request();
    request.email = email.to_string();

    let result = validator.validate(&request);

    assert_eq!(result.is_valid(), expected_valid);
    if let Some(substring) = expected_error {
        let errors: Vec<String> = result.errors().iter().map(|e| e.to_string()).collect();
        assert!(
            errors.iter().any(|e| e.to_lowercase().contains(substring)),
            "expected an error containing {substring:?}, got {errors:?}"
        );
    }
}

// Phone validation tests

#[rstest]
#[case::valid("1234567890", true, None)]
#[case::empty("", false, Some("phone"))]
fn phone_when_provided_should_be_validated(
    #[case] phone: &str,
    #[case] expected_valid: bool,
    #[case] expected_error: Option<&str>,
) {
    let validator = create_customer_validator();
    let mut request = valid_request();
    request.phone = phone.to_string();

    let result = validator.validate(&request);

    assert_eq!(result.is_valid(), expected_valid);
    if let Some(substring) = expected_error {
        let errors: Vec<String> = result.errors().iter().map(|e| e.to_string()).collect();
        assert!(
            errors.iter().any(|e| e.to_lowercase().contains(substring)),
            "expected an error containing {substring:?}, got {errors:?}"
        );
    }
}

// Alt phone validation tests

#[test]
fn alt_phone_when_empty_should_fail() {
    let validator = create_customer_validator();
    let mut request = valid_request();
    request.alt_phone = "".to_string();

    let result = validator.validate(&request);

    assert!(!result.is_valid());
}

#[test]
fn alt_phone_when_same_as_phone_should_fail() {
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
fn alt_phone_when_different_from_phone_should_pass() {
    let validator = create_customer_validator();
    let mut request = valid_request();
    request.phone = "1234567890".to_string();
    request.alt_phone = "0987654321".to_string();

    let result = validator.validate(&request);

    assert!(result.is_valid());
}

// Multiple validation errors

#[test]
fn request_when_multiple_fields_invalid_should_return_multiple_errors() {
    let validator = create_customer_validator();
    let mut request = valid_request();
    request.name = "".to_string();
    request.email = "invalid".to_string();
    request.phone = "".to_string();

    let result = validator.validate(&request);

    assert!(!result.is_valid());
    assert!(result.errors().len() >= 3);
}

#[rstest]
#[case::valid_number(Some("1234567890"), true)]
#[case::another_valid_number(Some("0987654321"), true)]
#[case::empty_string(Some(""), false)]
#[case::none_is_skipped(None, true)]
fn referral_phone_when_provided_should_be_validated(
    #[case] referral_phone: Option<&str>,
    #[case] expected_valid: bool,
) {
    let validator = create_customer_validator();
    let mut request = valid_request();
    request.referral_phone = referral_phone.map(|s| s.to_string());

    let result = validator.validate(&request);

    assert_eq!(result.is_valid(), expected_valid);
}