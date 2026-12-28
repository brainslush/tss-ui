//! The colour scheme the address asks for.

use std::str::FromStr;

/// A colour scheme.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Scheme {
    #[default]
    A,
    B,
    C,
}

/// The text names no scheme.
#[derive(Debug)]
pub struct UnknownScheme;

impl FromStr for Scheme {
    type Err = UnknownScheme;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        match text {
            "a" => Ok(Self::A),
            "b" => Ok(Self::B),
            "c" => Ok(Self::C),
            _ => Err(UnknownScheme),
        }
    }
}

impl Scheme {
    /// The scheme of `?scheme=` in `search`; the first one when it names none.
    pub fn of_search(search: &str) -> Self {
        search
            .trim_start_matches('?')
            .split('&')
            .find_map(|pair| pair.strip_prefix("scheme="))
            .and_then(|text| text.parse().ok())
            .unwrap_or_default()
    }

    /// The class of `<html>` that turns it on.
    pub fn class(self) -> &'static str {
        match self {
            Self::A => "scheme-a",
            Self::B => "scheme-b",
            Self::C => "scheme-c",
        }
    }
}
