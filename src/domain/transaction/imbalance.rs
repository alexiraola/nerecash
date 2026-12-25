use crate::domain::money::Money;

use super::direction::Direction;

/// The unbalanced remainder of a transaction.
///
/// An imbalance is derived by [`Transaction`](super::transaction::Transaction)
/// from its assigned splits. It has no account, is read-only and is not
/// persisted: repositories store only assigned splits and reconstruct it on
/// load.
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
