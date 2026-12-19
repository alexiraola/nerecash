use crate::domain::currency::Currency;
use crate::domain::timestamp::Timestamp;

use super::book_id::BookId;
use super::book_name::BookName;

/// A book of accounts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Book {
    id: BookId,
    name: BookName,
    base_currency: Currency,
    created_at: Timestamp,
}

impl Book {
    /// Creates a new [`Book`].
    pub fn new(id: BookId, name: BookName, base_currency: Currency, created_at: Timestamp) -> Self {
        Self {
            id,
            name,
            base_currency,
            created_at,
        }
    }

    /// Returns the book identifier.
    pub fn id(&self) -> BookId {
        self.id
    }

    /// Returns the book name.
    pub fn name(&self) -> &BookName {
        &self.name
    }

    /// Returns the base currency of the book.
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

    #[test]
    fn creates_a_book() {
        let id = BookId::new();
        let name = BookName::new("My book").unwrap();
        let currency = Currency::new("EUR").unwrap();
        let created_at = Timestamp::from_unix_seconds(1_777_550_400);

        let book = Book::new(id, name.clone(), currency.clone(), created_at);

        assert_eq!(book.id(), id);
        assert_eq!(book.name(), &name);
        assert_eq!(book.base_currency(), &currency);
        assert_eq!(book.created_at(), created_at);
    }
}
