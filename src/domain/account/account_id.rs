crate::domain::macros::uuid_id! {
    /// Unique identifier for an [`Account`](super::account::Account).
    pub struct AccountId;
    /// Error returned when an [`AccountId`] cannot be parsed.
    pub enum AccountIdError;
    label = "account id";
}

#[cfg(test)]
mod tests {
    use std::str::FromStr;

    use super::*;

    #[test]
    fn generates_account_id() {
        let id = AccountId::new();

        assert_eq!(id.to_string().len(), 36);
    }

    #[test]
    fn parses_account_id_from_uuid_string() {
        let id = AccountId::new();
        let parsed = AccountId::from_str(&id.to_string()).unwrap();

        assert_eq!(parsed, id);
    }

    #[test]
    fn rejects_invalid_account_id() {
        let err = AccountId::from_str("not-a-uuid").unwrap_err();

        assert_eq!(err, AccountIdError::InvalidFormat);
    }
}
