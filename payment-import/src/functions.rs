use cgp::prelude::*;

use crate::components::{HasCurrencyType, HasQuantityType};
use crate::import::{Amount, Payments};

/// Writes an amount as [`Payments::parse_amount`] reads it.
///
/// The import of `Amount` is an open one, so this function may read its fields. After a plain
/// import, it could only pass the amount on.
///
/// Property: for every amount whose quantity and currency survive their own text form, and whose
/// quantity has no space in it, parsing the result gives the amount.
#[cgp_fn]
#[use_type(
    HasCurrencyType.Currency,
    HasQuantityType.Quantity,
    Payments.{open Amount}
)]
pub fn write_amount(amount: &Amount) -> String {
    format!("{} {}", amount.quantity, amount.currency)
}
