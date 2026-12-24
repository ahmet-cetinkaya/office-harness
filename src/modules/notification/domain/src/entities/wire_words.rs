// SPDX-License-Identifier: AGPL-3.0-or-later

/// Defines a stored and wire word for each variant, with `as_str`, `Display`,
/// and `FromStr`.
macro_rules! wire_words {
    ($name:ident, $what:literal, { $($variant:ident => $word:literal),+ $(,)? }) => {
        impl $name {
            pub(crate) const ALL: &'static [Self] = &[$(Self::$variant),+];

            /// The stored and wire word.
            #[must_use]
            pub const fn as_str(self) -> &'static str {
                match self {
                    $(Self::$variant => $word),+
                }
            }
        }

        impl ::std::fmt::Display for $name {
            fn fmt(&self, formatter: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                formatter.write_str(self.as_str())
            }
        }

        impl ::std::str::FromStr for $name {
            type Err = $crate::errors::NotificationError;

            fn from_str(text: &str) -> Result<Self, Self::Err> {
                Self::ALL
                    .iter()
                    .copied()
                    .find(|value| value.as_str() == text)
                    .ok_or_else(|| {
                        $crate::errors::NotificationError(format!(
                            concat!($what, " is not one of {}: {}"),
                            Self::ALL.iter().map(|value| value.as_str()).collect::<Vec<_>>().join(", "),
                            text
                        ))
                    })
            }
        }
    };
}

pub(super) use wire_words;
