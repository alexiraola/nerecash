crate::domain::macros::bounded_string! {
    /// A validated account code, such as an account number.
    pub struct AccountCode;
    /// Error returned when an [`AccountCode`] cannot be created.
    pub enum AccountCodeError;
    label = "account code";
    max = 32;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_a_valid_account_code() {
        let code = AccountCode::new("1000").unwrap();

        assert_eq!(code.value(), "1000");
    }

    #[test]
    fn trims_account_code() {
        let code = AccountCode::new("  1000  ").unwrap();

        assert_eq!(code.value(), "1000");
    }

    #[test]
    fn rejects_empty_account_code() {
        let err = AccountCode::new("   ").unwrap_err();

        assert_eq!(err, AccountCodeError::Empty);
    }

    #[test]
    fn rejects_too_long_account_code() {
        let value = "a".repeat(AccountCode::MAX_LEN + 1);
        let err = AccountCode::new(value).unwrap_err();

        assert_eq!(
            err,
            AccountCodeError::TooLong {
                max: AccountCode::MAX_LEN,
                actual: AccountCode::MAX_LEN + 1
            }
        );
    }

    #[test]
    fn accepts_account_code_with_exactly_max_length() {
        let value = "a".repeat(AccountCode::MAX_LEN);
        let code = AccountCode::new(value.clone()).unwrap();

        assert_eq!(code.value(), value);
    }

    #[test]
    fn can_be_created_from_str_and_string() {
        let from_str = AccountCode::try_from("1000").unwrap();
        let from_string = AccountCode::try_from(String::from("1000")).unwrap();

        assert_eq!(from_str, from_string);
        assert_eq!(from_str.to_string(), "1000");
    }
}
