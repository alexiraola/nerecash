crate::domain::macros::bounded_string! {
    /// A validated book name.
    ///
    /// A book name must not be empty and must not exceed [`BookName::MAX_LEN`] characters.
    pub struct BookName;
    /// Error returned when a [`BookName`] cannot be created.
    pub enum BookNameError;
    label = "book name";
    max = 100;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_a_valid_book_name() {
        let name = BookName::new("Personal accounts").unwrap();

        assert_eq!(name.value(), "Personal accounts");
    }

    #[test]
    fn trims_book_name() {
        let name = BookName::new("  Personal accounts  ").unwrap();

        assert_eq!(name.value(), "Personal accounts");
    }

    #[test]
    fn rejects_empty_book_name() {
        let err = BookName::new("   ").unwrap_err();

        assert_eq!(err, BookNameError::Empty);
    }

    #[test]
    fn rejects_too_long_book_name() {
        let value = "a".repeat(BookName::MAX_LEN + 1);
        let err = BookName::new(value).unwrap_err();

        assert_eq!(
            err,
            BookNameError::TooLong {
                max: BookName::MAX_LEN,
                actual: BookName::MAX_LEN + 1
            }
        );
    }

    #[test]
    fn accepts_book_name_with_exactly_max_length() {
        let value = "a".repeat(BookName::MAX_LEN);
        let name = BookName::new(value.clone()).unwrap();

        assert_eq!(name.value(), value);
    }
}
