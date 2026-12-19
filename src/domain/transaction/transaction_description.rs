crate::domain::macros::bounded_string! {
    /// A validated transaction description.
    pub struct TransactionDescription;
    /// Error returned when a [`TransactionDescription`] cannot be created.
    pub enum TransactionDescriptionError;
    label = "transaction description";
    max = 500;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_a_valid_transaction_description() {
        let description = TransactionDescription::new("Groceries").unwrap();

        assert_eq!(description.value(), "Groceries");
    }

    #[test]
    fn trims_transaction_description() {
        let description = TransactionDescription::new("  Groceries  ").unwrap();

        assert_eq!(description.value(), "Groceries");
    }

    #[test]
    fn rejects_empty_transaction_description() {
        let err = TransactionDescription::new("   ").unwrap_err();

        assert_eq!(err, TransactionDescriptionError::Empty);
    }

    #[test]
    fn rejects_too_long_transaction_description() {
        let value = "a".repeat(TransactionDescription::MAX_LEN + 1);
        let err = TransactionDescription::new(value).unwrap_err();

        assert_eq!(
            err,
            TransactionDescriptionError::TooLong {
                max: TransactionDescription::MAX_LEN,
                actual: TransactionDescription::MAX_LEN + 1
            }
        );
    }

    #[test]
    fn accepts_description_with_exactly_max_length() {
        let value = "a".repeat(TransactionDescription::MAX_LEN);
        let description = TransactionDescription::new(value.clone()).unwrap();

        assert_eq!(description.value(), value);
    }

    #[test]
    fn can_be_created_from_str_and_string() {
        let from_str = TransactionDescription::try_from("Rent").unwrap();
        let from_string = TransactionDescription::try_from(String::from("Rent")).unwrap();

        assert_eq!(from_str, from_string);
        assert_eq!(from_str.to_string(), "Rent");
    }
}
