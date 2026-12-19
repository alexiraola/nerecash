crate::domain::macros::uuid_id! {
    /// Unique identifier for a [`Transaction`](super::transaction::Transaction).
    pub struct TransactionId;
    /// Error returned when a [`TransactionId`] cannot be parsed.
    pub enum TransactionIdError;
    label = "transaction id";
}

#[cfg(test)]
mod tests {
    use std::str::FromStr;

    use super::*;

    #[test]
    fn generates_transaction_id() {
        let id = TransactionId::new();

        assert_eq!(id.to_string().len(), 36);
    }

    #[test]
    fn parses_transaction_id_from_uuid_string() {
        let id = TransactionId::new();
        let parsed = TransactionId::from_str(&id.to_string()).unwrap();

        assert_eq!(parsed, id);
    }

    #[test]
    fn rejects_invalid_transaction_id() {
        let err = TransactionId::from_str("not-a-uuid").unwrap_err();

        assert_eq!(err, TransactionIdError::InvalidFormat);
    }
}
