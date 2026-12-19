crate::domain::macros::bounded_string! {
    /// A validated account description.
    ///
    /// An account without a description should be represented by `None` rather
    /// than by an empty [`AccountDescription`].
    pub struct AccountDescription;
    /// Error returned when an [`AccountDescription`] cannot be created.
    pub enum AccountDescriptionError;
    label = "account description";
    max = 500;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_a_valid_account_description() {
        let description = AccountDescription::new("Main checking account").unwrap();

        assert_eq!(description.value(), "Main checking account");
    }

    #[test]
    fn trims_account_description() {
        let description = AccountDescription::new("  Some notes  ").unwrap();

        assert_eq!(description.value(), "Some notes");
    }

    #[test]
    fn rejects_empty_account_description() {
        let err = AccountDescription::new("   ").unwrap_err();

        assert_eq!(err, AccountDescriptionError::Empty);
    }

    #[test]
    fn rejects_too_long_account_description() {
        let value = "a".repeat(AccountDescription::MAX_LEN + 1);
        let err = AccountDescription::new(value).unwrap_err();

        assert_eq!(
            err,
            AccountDescriptionError::TooLong {
                max: AccountDescription::MAX_LEN,
                actual: AccountDescription::MAX_LEN + 1
            }
        );
    }

    #[test]
    fn accepts_account_description_with_exactly_max_length() {
        let value = "a".repeat(AccountDescription::MAX_LEN);
        let description = AccountDescription::new(value.clone()).unwrap();

        assert_eq!(description.value(), value);
    }

    #[test]
    fn can_be_created_from_str_and_string() {
        let from_str = AccountDescription::try_from("Notes").unwrap();
        let from_string = AccountDescription::try_from(String::from("Notes")).unwrap();

        assert_eq!(from_str, from_string);
        assert_eq!(from_str.to_string(), "Notes");
    }
}
