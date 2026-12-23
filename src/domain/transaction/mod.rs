// The aggregate lives in its own module next to its value objects.
#[allow(clippy::module_inception)]
pub mod transaction;

pub mod direction;
pub mod imbalance;
pub mod split;
pub mod split_id;
pub mod transaction_description;
pub mod transaction_id;
