crate::domain::macros::bounded_string! {
    /// A validated account name.
    pub struct AccountName;
    /// Error returned when an [`AccountName`] cannot be created.
    pub enum AccountNameError;
    label = "account name";
    max = 100;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_a_valid_account_name() {
        let name = AccountName::new("Checking account").unwrap();

        assert_eq!(name.value(), "Checking account");
    }

    #[test]
    fn trims_account_name() {
        let name = AccountName::new("  Checking account  ").unwrap();

        assert_eq!(name.value(), "Checking account");
    }

    #[test]
    fn rejects_empty_account_name() {
        let err = AccountName::new("   ").unwrap_err();

        assert_eq!(err, AccountNameError::Empty);
    }

    #[test]
    fn rejects_too_long_account_name() {
        let value = "a".repeat(AccountName::MAX_LEN + 1);
        let err = AccountName::new(value).unwrap_err();

        assert_eq!(
            err,
            AccountNameError::TooLong {
                max: AccountName::MAX_LEN,
                actual: AccountName::MAX_LEN + 1
            }
        );
    }

    #[test]
    fn accepts_account_name_with_exactly_max_length() {
        let value = "a".repeat(AccountName::MAX_LEN);
        let name = AccountName::new(value.clone()).unwrap();

        assert_eq!(name.value(), value);
    }

    #[test]
    fn can_be_created_from_str_and_string() {
        let from_str = AccountName::try_from("Cash").unwrap();
        let from_string = AccountName::try_from(String::from("Cash")).unwrap();

        assert_eq!(from_str, from_string);
        assert_eq!(from_str.to_string(), "Cash");
    }
}
