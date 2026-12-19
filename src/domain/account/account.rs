use crate::domain::currency::Currency;
use crate::domain::timestamp::Timestamp;

use super::account_code::AccountCode;
use super::account_description::AccountDescription;
use super::account_id::AccountId;
use super::account_name::AccountName;
use super::account_type::AccountType;

/// An account in a book of accounts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Account {
    id: AccountId,
    code: Option<AccountCode>,
    name: AccountName,
    description: Option<AccountDescription>,
    parent: Option<AccountId>,
    account_type: AccountType,
    base_currency: Currency,
    created_at: Timestamp,
}

impl Account {
    /// Creates a new [`Account`].
    ///
    /// Cycle detection for `parent` and uniqueness of code and name among
    /// siblings are application-level rules, not domain invariants of a
    /// single account.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        id: AccountId,
        code: Option<AccountCode>,
        name: AccountName,
        description: Option<AccountDescription>,
        parent: Option<AccountId>,
        account_type: AccountType,
        base_currency: Currency,
        created_at: Timestamp,
    ) -> Self {
        Self {
            id,
            code,
            name,
            description,
            parent,
            account_type,
            base_currency,
            created_at,
        }
    }

    /// Returns the account identifier.
    pub fn id(&self) -> AccountId {
        self.id
    }

    /// Returns the account code, if any.
    pub fn code(&self) -> Option<&AccountCode> {
        self.code.as_ref()
    }

    /// Returns the account name.
    pub fn name(&self) -> &AccountName {
        &self.name
    }

    /// Returns the account description, if any.
    pub fn description(&self) -> Option<&AccountDescription> {
        self.description.as_ref()
    }

    /// Returns the identifier of the parent account, if any.
    pub fn parent(&self) -> Option<AccountId> {
        self.parent
    }

    /// Returns the account type.
    pub fn account_type(&self) -> AccountType {
        self.account_type
    }

    /// Returns the base currency of the account.
    pub fn base_currency(&self) -> &Currency {
        &self.base_currency
    }

    /// Returns the creation timestamp.
    pub fn created_at(&self) -> Timestamp {
        self.created_at
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_account() -> Account {
        Account::new(
            AccountId::new(),
            None,
            AccountName::new("Checking account").unwrap(),
            None,
            None,
            AccountType::Asset,
            Currency::new("EUR").unwrap(),
            Timestamp::from_unix_seconds(1_777_550_400),
        )
    }

    #[test]
    fn creates_an_account() {
        let id = AccountId::new();
        let code = AccountCode::new("1000").unwrap();
        let name = AccountName::new("Checking account").unwrap();
        let description = AccountDescription::new("Main account").unwrap();
        let parent = AccountId::new();
        let currency = Currency::new("EUR").unwrap();
        let created_at = Timestamp::from_unix_seconds(1_777_550_400);

        let account = Account::new(
            id,
            Some(code.clone()),
            name.clone(),
            Some(description.clone()),
            Some(parent),
            AccountType::Asset,
            currency.clone(),
            created_at,
        );

        assert_eq!(account.id(), id);
        assert_eq!(account.code(), Some(&code));
        assert_eq!(account.name(), &name);
        assert_eq!(account.description(), Some(&description));
        assert_eq!(account.parent(), Some(parent));
        assert_eq!(account.account_type(), AccountType::Asset);
        assert_eq!(account.base_currency(), &currency);
        assert_eq!(account.created_at(), created_at);
    }

    #[test]
    fn creates_an_account_without_code_description_or_parent() {
        let account = sample_account();

        assert_eq!(account.code(), None);
        assert_eq!(account.description(), None);
        assert_eq!(account.parent(), None);
    }
}
