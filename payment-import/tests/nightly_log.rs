use std::io::{self, Write};
use std::sync::{Arc, Mutex};

use cgp_example_payment_import::contexts::NightlyImport;
use cgp_example_payment_import::import::{Payments, Report};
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

/// The one test of this file, so that no other thread of the process logs beside it. When a process
/// has a single subscriber, `tracing` asks the thread that logs a call first whether the call is
/// wanted. A thread without a subscriber then turns the call off for every thread.
#[test]
fn the_nightly_import_logs_accepted_lines_alone() {
    let app = NightlyImport {
        batch: "b7".to_owned(),
        max_quantity: 10,
    };
    let output = Output::default();
    let writer = output.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_max_level(Level::TRACE)
        .with_ansi(false)
        .without_time()
        .with_writer(move || writer.clone())
        .finish();

    let report =
        tracing::subscriber::with_default(subscriber, || app.import("3 EUR\n10 USD").unwrap());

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
