use core::fmt::{self, Display};
use core::str::FromStr;

/// The currencies that the nightly import accepts.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Currency {
    Eur,
    Usd,
}

#[derive(Debug, Eq, PartialEq)]
pub struct UnknownCurrency;

impl FromStr for Currency {
    type Err = UnknownCurrency;

    fn from_str(text: &str) -> Result<Self, UnknownCurrency> {
        match text {
            "EUR" => Ok(Self::Eur),
            "USD" => Ok(Self::Usd),
            _ => Err(UnknownCurrency),
        }
    }
}

impl Display for Currency {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Eur => "EUR",
            Self::Usd => "USD",
        })
    }
}
