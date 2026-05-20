use super::{CreateCustomerRequest};
use fluentval::{ FluentValidator, rule_for};

pub fn create_customer_validator() ->  FluentValidator<CreateCustomerRequest> {
    let validation_builder = FluentValidator::<CreateCustomerRequest>::new();
    
    validation_builder.rule_for("name", |c| &c.name)
        .not_empty(None::<String>)
        .min_length(1, None::<String>);
    
    validation_builder.rule_for("email", |c| &c.email)
        .not_empty(None::<String>)
        .email(None::<String>);
    
    validation_builder.rule_for("phone", |c| &c.phone)
        .not_empty(None::<String>);
    
    rule_for!(validation_builder, |c| &c.phone)
        .not_empty(None::<String>);
    
    rule_for!(validation_builder, |c| &c.alt_phone)
        .not_empty(None::<String>)
        .must(|command: &CreateCustomerRequest, _| command.alt_phone != command.phone, "Alternative phone cannot be the same as phone");
    
    rule_for!(validation_builder, |c| &c.referral_phone)
        .not_empty(None::<String>)
        .when(|c| c.referral_phone.is_some());
    
    
    validation_builder
}