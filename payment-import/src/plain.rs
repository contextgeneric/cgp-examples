use anyhow::{Context, Error, anyhow, bail};

#[derive(Debug, PartialEq)]
pub struct Amount {
    pub currency: String,
    pub quantity: u64,
}

#[derive(Debug, PartialEq)]
pub struct Report {
    pub batch: String,
    pub accepted: usize,
}

/// Takes the batch only for its messages, as `read_amount` does.
pub fn parse_amount(batch: &str, line: &str) -> Result<Amount, Error> {
    let (quantity, currency) = line
        .split_once(' ')
        .ok_or_else(|| anyhow!("`{line}` is not an amount (batch {batch})"))?;

    let quantity = quantity
        .parse()
        .map_err(|_| anyhow!("`{quantity}` is not a quantity (batch {batch})"))?;

    Ok(Amount {
        currency: currency.to_owned(),
        quantity,
    })
}

fn read_amount(batch: &str, max_quantity: u64, line: &str) -> Result<Amount, Error> {
    let amount = parse_amount(batch, line)?;

    if amount.quantity > max_quantity {
        bail!(
            "{} is above the limit of {max_quantity} (batch {batch})",
            amount.quantity
        );
    }

    Ok(amount)
}

/// Prints its log, so a test cannot read it.
pub fn import(batch: &str, max_quantity: u64, text: &str) -> Result<Report, Error> {
    let mut accepted = 0;

    for (index, line) in text.lines().enumerate() {
        let number = index + 1;
        let amount =
            read_amount(batch, max_quantity, line).with_context(|| format!("line {number}"))?;

        println!(
            "accepted batch={batch} line={number} quantity={} currency={}",
            amount.quantity, amount.currency
        );
        accepted += 1;
    }

    Ok(Report {
        batch: batch.to_owned(),
        accepted,
    })
}
