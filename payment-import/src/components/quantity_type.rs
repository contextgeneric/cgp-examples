use core::fmt::Display;
use core::str::FromStr;

use cgp::prelude::*;

/// The quantity of an amount, which the import also compares with a limit.
#[cgp_type]
pub trait HasQuantityType {
    type Quantity: Display + FromStr + PartialOrd;
}
