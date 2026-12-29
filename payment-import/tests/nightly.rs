use std::io::{self, Write};
use std::sync::{Arc, Mutex};

use cgp_example_payment_import::contexts::NightlyImport;
use cgp_example_payment_import::import::{Payments, Report};
use cgp_example_payment_import::plain;
use tracing::Level;

/// What `tracing` writes, for a test to read.
#[derive(Clone, Default)]
struct Output(Arc<Mutex<Vec<u8>>>);

impl Write for Output {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().write(bytes)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn nightly_import() -> NightlyImport {
    NightlyImport {
        batch: "b7".to_owned(),
        max_quantity: 10,
    }
}

#[test]
fn the_nightly_import_logs_accepted_lines_alone() {
    let output = Output::default();
    let writer = output.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_max_level(Level::TRACE)
        .with_ansi(false)
        .without_time()
        .with_writer(move || writer.clone())
        .finish();

    let report = tracing::subscriber::with_default(subscriber, || {
        nightly_import().import("3 EUR\n10 USD").unwrap()
    });

    assert_eq!(
        report,
        Report {
            batch: "b7".to_owned(),
            accepted: 2,
        },
    );
    assert_eq!(
        String::from_utf8(output.0.lock().unwrap().clone()).unwrap(),
        concat!(
            " INFO cgp_example_payment_import::import::payments: ",
            "accepted batch=\"b7\" line=1 quantity=3 currency=EUR\n",
            " INFO cgp_example_payment_import::import::payments: ",
            "accepted batch=\"b7\" line=2 quantity=10 currency=USD\n",
        ),
    );
}

#[test]
fn each_error_names_the_batch_and_the_line() {
    for (text, expected) in [
        ("3 EUR\n5EUR", "line 2: `5EUR` is not an amount (batch b7)"),
        ("five EUR", "line 1: `five` is not a quantity (batch b7)"),
        ("5 GBP", "line 1: `GBP` is not a currency (batch b7)"),
        ("11 EUR", "line 1: 11 is above the limit of 10 (batch b7)"),
    ] {
        let error = nightly_import().import(text).unwrap_err();
        assert_eq!(format!("{error:#}"), expected);
    }
}

#[test]
fn the_plain_import_gives_the_same_errors() {
    for text in ["3 EUR\n5EUR", "five EUR", "11 EUR"] {
        let error = plain::import("b7", 10, text).unwrap_err();
        let expected = nightly_import().import(text).unwrap_err();
        assert_eq!(format!("{error:#}"), format!("{expected:#}"));
    }
}
