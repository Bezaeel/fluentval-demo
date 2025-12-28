use super::{CreateCustomerRequest};
use fluentval::{RuleBuilder, Validator, ValidatorBuilder};

pub fn create_customer_validator() -> impl Validator<CreateCustomerRequest> {
    ValidatorBuilder::new()
        .rule_for(
            "name",
            |c: &CreateCustomerRequest| &c.name,
            RuleBuilder::for_property("name")
                .not_empty(None::<String>)
                .min_length(1, None::<String>)
        )
        .rule_for(
            "email",
            |c: &CreateCustomerRequest| &c.email,
            RuleBuilder::for_property("email")
                .not_empty(None::<String>)
                .email(None::<String>),
        )
        .rule_for(
            "phone",
            |c: &CreateCustomerRequest| &c.phone,
            RuleBuilder::for_property("phone")
                .not_empty(None::<String>)
        )
        .rule_for(
            "alt_phone",
            |c: &CreateCustomerRequest| &c.alt_phone,
            RuleBuilder::for_property("alternative_phone")
                .not_empty(None::<String>)
        )
        .must(
            "alt_phone",
            |c: &CreateCustomerRequest| &c.alt_phone,
            |command: &CreateCustomerRequest, _| command.alt_phone != command.phone,
            "Alternative phone cannot be the same as phone",
        )
        .build()
}