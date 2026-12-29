use core::fmt::Display;
use core::str::FromStr;

use cgp::prelude::*;

/// The currency of an amount. The import reads it from text, and writes it to the log.
#[cgp_type]
pub trait HasCurrencyType {
    type Currency: Display + FromStr;
}
