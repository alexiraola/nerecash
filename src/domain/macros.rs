macro_rules! uuid_id {
    (
        $(#[$type_meta:meta])*
        $vis:vis struct $name:ident;
        $(#[$err_meta:meta])*
        $err_vis:vis enum $err:ident;
        label = $label:literal;
    ) => {
        $(#[$err_meta])*
        #[derive(Debug, Clone, PartialEq, Eq)]
        $err_vis enum $err {
            /// The id is not a valid UUID.
            InvalidFormat,
        }

        impl std::fmt::Display for $err {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                match self {
                    Self::InvalidFormat => {
                        write!(f, "invalid {} format, expected a UUID", $label)
                    }
                }
            }
        }

        impl std::error::Error for $err {}

        $(#[$type_meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
        $vis struct $name(uuid::Uuid);

        impl $name {
            /// Generates a new random identifier.
            pub fn new() -> Self {
                Self(uuid::Uuid::new_v4())
            }

            /// Creates this identifier from an existing UUID.
            pub const fn from_uuid(uuid: uuid::Uuid) -> Self {
                Self(uuid)
            }

            /// Returns the underlying UUID.
            pub const fn as_uuid(self) -> uuid::Uuid {
                self.0
            }
        }

        impl Default for $name {
            fn default() -> Self {
                Self::new()
            }
        }

        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(f, "{}", self.0)
            }
        }

        impl std::str::FromStr for $name {
            type Err = $err;

            fn from_str(value: &str) -> Result<Self, Self::Err> {
                let uuid =
                    uuid::Uuid::parse_str(value.trim()).map_err(|_| $err::InvalidFormat)?;
                Ok(Self(uuid))
            }
        }

        impl TryFrom<&str> for $name {
            type Error = $err;

            fn try_from(value: &str) -> Result<Self, Self::Error> {
                value.parse()
            }
        }

        impl TryFrom<String> for $name {
            type Error = $err;

            fn try_from(value: String) -> Result<Self, Self::Error> {
                value.parse()
            }
        }

        impl From<uuid::Uuid> for $name {
            fn from(value: uuid::Uuid) -> Self {
                Self::from_uuid(value)
            }
        }

        impl From<$name> for uuid::Uuid {
            fn from(value: $name) -> Self {
                value.as_uuid()
            }
        }
    };
}

pub(crate) use uuid_id;

macro_rules! bounded_string {
    (
        $(#[$type_meta:meta])*
        $vis:vis struct $name:ident;
        $(#[$err_meta:meta])*
        $err_vis:vis enum $err:ident;
        label = $label:literal;
        max = $max:expr;
    ) => {
        $(#[$err_meta])*
        #[derive(Debug, Clone, PartialEq, Eq)]
        $err_vis enum $err {
            /// The value is empty or contains only whitespace.
            Empty,
            /// The value exceeds the maximum allowed length.
            TooLong { max: usize, actual: usize },
        }

        impl std::fmt::Display for $err {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                match self {
                    Self::Empty => write!(f, "{} cannot be empty", $label),
                    Self::TooLong { max, actual } => {
                        write!(
                            f,
                            "{} is too long: {actual} characters (max {max})",
                            $label
                        )
                    }
                }
            }
        }

        impl std::error::Error for $err {}

        $(#[$type_meta])*
        #[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
        $vis struct $name(String);

        impl $name {
            /// Maximum number of characters allowed.
            pub const MAX_LEN: usize = $max;

            /// Creates a new value after validating its contents.
            ///
            /// The input is trimmed of leading and trailing whitespace.
            pub fn new(value: impl Into<String>) -> Result<Self, $err> {
                let value = value.into().trim().to_string();
                let actual = value.chars().count();

                if actual == 0 {
                    return Err($err::Empty);
                }

                if actual > Self::MAX_LEN {
                    return Err($err::TooLong {
                        max: Self::MAX_LEN,
                        actual,
                    });
                }

                Ok(Self(value))
            }

            /// Returns the value as a string slice.
            pub fn value(&self) -> &str {
                &self.0
            }
        }

        impl AsRef<str> for $name {
            fn as_ref(&self) -> &str {
                self.value()
            }
        }

        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str(self.value())
            }
        }

        impl std::str::FromStr for $name {
            type Err = $err;

            fn from_str(value: &str) -> Result<Self, Self::Err> {
                Self::new(value)
            }
        }

        impl TryFrom<&str> for $name {
            type Error = $err;

            fn try_from(value: &str) -> Result<Self, Self::Error> {
                Self::new(value)
            }
        }

        impl TryFrom<String> for $name {
            type Error = $err;

            fn try_from(value: String) -> Result<Self, Self::Error> {
                Self::new(value)
            }
        }
    };
}

pub(crate) use bounded_string;
