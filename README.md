# FluentVal Demo

A demonstration project showcasing how to use the [FluentVal](https://crates.io/crates/fluentval) crate for fluent validation in a real-world Rust application.

> **Note**: This project is purely for demonstration purposes. It shows how FluentVal integrates into a typical web API built with Axum, PostgreSQL, and clean architecture patterns.

## What is FluentVal?

FluentVal is a Rust validation library. It provides a fluent, chainable API for building validators with clear, readable syntax.

## Project Overview

This demo implements a simple Customer API to demonstrate:

- **Fluent validation** using FluentVal's `ValidatorBuilder` and `RuleBuilder`
- **Custom validation rules** with the `.must()` method
- **Integration with Axum** web framework
- **Clean architecture** with separated layers (endpoint, handler, validator)
- **Unit testing** validators in isolation

## FluentVal in Action

### Defining a Validator

```rust
use fluentval::{RuleBuilder, Validator, ValidatorBuilder};

pub fn create_customer_validator() -> impl Validator<CreateCustomerRequest> {
    ValidatorBuilder::new()
        // Built-in rules: not_empty, min_length
        .rule_for(
            "name",
            |c: &CreateCustomerRequest| &c.name,
            RuleBuilder::for_property("name")
                .not_empty(None::<String>)
                .min_length(1, None::<String>)
        )
        // Email validation
        .rule_for(
            "email",
            |c: &CreateCustomerRequest| &c.email,
            RuleBuilder::for_property("email")
                .not_empty(None::<String>)
                .email(None::<String>),
        )
        // Custom validation rule
        .must(
            "alt_phone",
            |c: &CreateCustomerRequest| &c.alt_phone,
            |cmd: &CreateCustomerRequest, _| cmd.alt_phone != cmd.phone,
            "Alternative phone cannot be the same as phone",
        )
        .build()
}
```

### Using the Validator

```rust
use fluentval::Validator;

let validator = create_customer_validator();
let result = validator.validate(&request);

if !result.is_valid() {
    let errors: Vec<String> = result
        .errors()
        .iter()
        .map(|e| e.to_string())
        .collect();
    // Handle validation errors
}
```

## Project Structure

```
src/
├── lib.rs                    # App setup and dependency injection
├── main.rs                   # Entry point
├── config.rs                 # Configuration
├── core/
│   ├── bez_result.rs         # Result type with validation errors
│   └── bez_response.rs       # Axum response implementation
├── customer/
│   ├── customer_dto.rs       # Request/Response DTOs
│   ├── customer_entity.rs    # Database entity
│   ├── customer_validator.rs # FluentVal validators ← HERE
│   ├── customer_handler.rs   # Business logic
│   └── customer_endpoint.rs  # HTTP endpoints
└── data_access/
    └── ...                   # Database connection
```

## Running the Project

### Prerequisites

- Rust (edition 2024)
- PostgreSQL database

### Setup

1. Clone the repository
2. Set environment variables:
   ```bash
   export DATABASE_URL="postgres://user:password@localhost:5432/demo"
   export SERVER_ADDRESS="0.0.0.0:3000"
   ```
3. Run the application:
   ```bash
   cargo run
   ```

### Running Tests

```bash
cargo test
```

The test suite includes:
- **Validator tests** - Testing FluentVal validation rules in isolation
- **Endpoint tests** - Testing HTTP endpoints with mocked handlers

## Key FluentVal Features Demonstrated

| Feature | Example |
|---------|---------|
| `not_empty()` | Validates string is not empty |
| `min_length(n)` | Validates minimum string length |
| `email()` | Validates email format |
| `.must()` | Custom validation with closure |
| `ValidatorBuilder` | Fluent API for building validators |
| `RuleBuilder` | Chainable rules for properties |

## Dependencies

- **fluentval** - Fluent validation library
- **axum** - Web framework
- **sqlx** - Async SQL toolkit
- **tokio** - Async runtime
- **mockall** - Mocking for tests

## License

This demo project is provided as-is for educational purposes.

## See Also

- [FluentVal on crates.io](https://crates.io/crates/fluentval)
- [Axum documentation](https://docs.rs/axum)

