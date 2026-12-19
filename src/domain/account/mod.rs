// The aggregate lives in its own module next to its value objects.
#[allow(clippy::module_inception)]
pub mod account;
pub mod account_code;
pub mod account_description;
pub mod account_id;
pub mod account_name;
pub mod account_type;
