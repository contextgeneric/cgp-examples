use cgp::prelude::*;

/// The import over the application's own currency and quantity.
///
/// The module becomes one trait, `Payments`. Its public functions are the methods, and every
/// application with the fields and the wiring that they need has them.
#[cgp_module]
#[use_type(HasCurrencyType.Currency, HasQuantityType.Quantity)]
#[handle_error]
#[handle_log]
pub mod payments {
    use cgp::core::field::impls::CloneField;

    use crate::components::{HasCurrencyType, HasQuantityType};

    /// Names the abstract types without parameters of its own. Outside the module, an
    /// application's amount is `Amount<App>`.
    #[derive(Debug, PartialEq)]
    pub struct Amount {
        pub currency: Currency,
        pub quantity: Quantity,
    }

    #[derive(Debug, PartialEq)]
    pub struct Report {
        pub batch: String,
        pub accepted: usize,
    }

    /// Reads an amount such as `5 EUR`.
    pub fn parse_amount(&self, line: &str) -> Result<Amount, Error> {
        let Some((quantity, currency)) = line.split_once(' ') else {
            return Err(raise_error!("`{line}` is not an amount"));
        };
        let Ok(quantity) = quantity.parse() else {
            return Err(raise_error!("`{quantity}` is not a quantity"));
        };
        let Ok(currency) = currency.parse() else {
            return Err(raise_error!("`{currency}` is not a currency"));
        };

        Ok(Amount { currency, quantity })
    }

    fn read_amount(
        &self,
        #[implicit] max_quantity: &Quantity,
        line: &str,
    ) -> Result<Amount, Error> {
        let amount = self.parse_amount(line)?;

        if amount.quantity > *max_quantity {
            return Err(raise_error!(
                "{} is above the limit of {max_quantity}",
                amount.quantity
            ));
        }

        Ok(amount)
    }

    /// Imports one amount from each line, and stops at the first line that it cannot accept.
    pub fn import(
        &self,
        #[implicit(CloneField)] batch: String,
        text: &str,
    ) -> Result<Report, Error> {
        let mut accepted = 0;

        for (index, line) in text.lines().enumerate() {
            let number = index + 1;
            log_debug!(line = number; "reading `{line}`");

            let amount = self.read_amount(line).wrap_error("line {number}")?;

            log_info!(
                line = number,
                quantity = %amount.quantity,
                currency = %amount.currency;
                "accepted"
            );
            accepted += 1;
        }

        Ok(Report { batch, accepted })
    }
}
