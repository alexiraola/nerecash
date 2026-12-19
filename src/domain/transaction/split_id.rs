crate::domain::macros::uuid_id! {
    /// Unique identifier for a [`Split`](super::split::Split) within a transaction.
    pub struct SplitId;
    /// Error returned when a [`SplitId`] cannot be parsed.
    pub enum SplitIdError;
    label = "split id";
}

#[cfg(test)]
mod tests {
    use std::str::FromStr;

    use super::*;

    #[test]
    fn generates_split_id() {
        let id = SplitId::new();

        assert_eq!(id.to_string().len(), 36);
    }

    #[test]
    fn parses_split_id_from_uuid_string() {
        let id = SplitId::new();
        let parsed = SplitId::from_str(&id.to_string()).unwrap();

        assert_eq!(parsed, id);
    }

    #[test]
    fn rejects_invalid_split_id() {
        let err = SplitId::from_str("not-a-uuid").unwrap_err();

        assert_eq!(err, SplitIdError::InvalidFormat);
    }
}
