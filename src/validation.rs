//! Field checks `validator` no longer ships.

use validator::ValidationError;

/// A phone number in international form, as `validator` 0.16's `phone`
/// accepted it: parsed with no default region, then checked against the
/// number plan. The error code stays `phone`.
pub fn validate_phone(phone: &str) -> Result<(), ValidationError> {
    match phonenumber::parse(None, phone) {
        Ok(parsed) if phonenumber::is_valid(&parsed) => Ok(()),
        _ => Err(ValidationError::new("phone")),
    }
}

#[cfg(test)]
mod tests {
    use super::validate_phone;

    #[test]
    fn a_phone_number_must_be_international_and_valid() {
        assert!(validate_phone("+2348031200001").is_ok());
        assert!(validate_phone("+233244100008").is_ok());
        // No country code: there is no region to read it against.
        assert!(validate_phone("08031200001").is_err());
        assert!(validate_phone("+234123").is_err());
        assert!(validate_phone("not a phone").is_err());
    }
}

#[cfg(test)]
mod derive_tests {
    use crate::charge::bank_transfer::BankTransferReq;
    use validator::Validate;

    fn request(phone: Option<&str>) -> BankTransferReq {
        serde_json::from_value(serde_json::json!({
            "amount": 100,
            "email": "ada@example.com",
            "currency": "NGN",
            "tx_ref": "ref-1",
            "phone_number": phone,
            "meta": {},
            "subaccounts": [],
            "is_permanent": false,
        }))
        .expect("a bank transfer request")
    }

    /// The derive still runs the phone check, and only when a number is given.
    #[test]
    fn a_request_checks_its_phone_number() {
        assert!(request(Some("+2348031200001")).validate().is_ok());
        assert!(request(None).validate().is_ok());
        let errors = request(Some("08031200001")).validate().unwrap_err();
        assert!(errors.field_errors().contains_key("phone_number"));
    }
}
