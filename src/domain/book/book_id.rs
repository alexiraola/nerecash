crate::domain::macros::uuid_id! {
    /// Unique identifier for a [`Book`](super::book::Book).
    pub struct BookId;
    /// Error returned when a [`BookId`] cannot be parsed.
    pub enum BookIdError;
    label = "book id";
}

#[cfg(test)]
mod tests {
    use std::str::FromStr;

    use super::*;

    #[test]
    fn generates_book_id() {
        let id = BookId::new();

        assert_eq!(id.to_string().len(), 36);
    }

    #[test]
    fn parses_book_id_from_uuid_string() {
        let id = BookId::new();
        let parsed = BookId::from_str(&id.to_string()).unwrap();

        assert_eq!(parsed, id);
    }

    #[test]
    fn rejects_invalid_book_id() {
        let err = BookId::from_str("not-a-uuid").unwrap_err();

        assert_eq!(err, BookIdError::InvalidFormat);
    }
}
