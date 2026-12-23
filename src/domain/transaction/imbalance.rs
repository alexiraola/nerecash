use crate::domain::money::Money;

use super::direction::Direction;

/// The unbalanced remainder of a transaction.
///
/// An imbalance is derived by [`Transaction`](super::transaction::Transaction)
/// from its assigned splits. It has no account and is read-only; when present,
/// it is persisted as a split with a null account id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Imbalance {
    direction: Direction,
    amount: Money,
}

impl Imbalance {
    /// Creates a new [`Imbalance`].
    pub(crate) fn new(direction: Direction, amount: Money) -> Self {
        debug_assert!(amount.is_positive());
        Self { direction, amount }
    }

    /// Returns the direction of the missing movement.
    pub fn direction(&self) -> Direction {
        self.direction
    }

    /// Returns the positive amount of the missing movement.
    pub fn amount(&self) -> Money {
        self.amount
    }
}
