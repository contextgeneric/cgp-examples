use core::fmt::Debug;
use std::sync::Mutex;

use cgp::core::error::{ErrorRaiserWithContextComponent, ErrorTypeProviderComponent};
use cgp::core::log::{EnableLog, LoggerWithContext, LoggerWithContextComponent};
use cgp::prelude::*;
use cgp_error_anyhow::{RaiseAnyhowError, UseAnyhowErrorType};
use cgp_example_payment_import::components::{
    CurrencyTypeProviderComponent, QuantityTypeProviderComponent,
};
use cgp_example_payment_import::functions::WriteAmount;
use cgp_example_payment_import::import::{Amount, Payments, Report};
use cgp_example_payment_import::providers::{BatchField, WithBatch};

/// Writes each call of the log as one line into a field of the application.
#[cgp_impl(new RecordLog)]
#[uses(HasCommonLogFields)]
impl<'a, Level: Debug> LoggerWithContext<Level, LogEvent<'a>> {
    fn log_with_context(
        &self,
        #[implicit] lines: &Mutex<Vec<String>>,
        level: Level,
        event: LogEvent<'a>,
    ) {
        let mut line = format!("{level:?} {}", event.message);

        self.with_common_log_values(|values| {
            for (key, value) in Self::COMMON_LOG_KEYS.iter().zip(values) {
                line += &format!(" {key}={value}");
            }
        });
        for (key, value) in event.fields.keys().iter().zip(event.fields.values()) {
            line += &format!(" {key}={value}");
        }

        lines.lock().unwrap().push(line);
    }
}

/// Has the import of the library, with a log that a test can read and any word as a currency.
#[derive(HasField)]
struct TestImport {
    batch: String,
    max_quantity: u64,
    lines: Mutex<Vec<String>>,
}

delegate_components! {
    TestImport {
        namespace DefaultNamespace;

        CurrencyTypeProviderComponent: UseType<String>,
        QuantityTypeProviderComponent: UseType<u64>,

        @cgp.core.error.ErrorTypeProviderComponent: UseAnyhowErrorType,
        @cgp.core.error.raiser.ErrorRaiserWithContextComponent: WithBatch<RaiseAnyhowError>,
        @cgp.core.error.wrapper: RaiseAnyhowError,

        @cgp.core.log.logger: RecordLog,
        @cgp.core.log.fields: BatchField,
        @cgp.core.log.filter: EnableLog,
    }
}

fn test_import() -> TestImport {
    TestImport {
        batch: "b7".to_owned(),
        max_quantity: 10,
        lines: Mutex::default(),
    }
}

#[test]
fn an_import_reports_and_logs_each_accepted_line() {
    let app = test_import();

    assert_eq!(
        app.import("3 EUR\n10 USD").unwrap(),
        Report {
            batch: "b7".to_owned(),
            accepted: 2,
        },
    );
    assert_eq!(
        *app.lines.lock().unwrap(),
        [
            "LevelDebug reading `3 EUR` batch=b7 line=1",
            "LevelInfo accepted batch=b7 line=1 quantity=3 currency=EUR",
            "LevelDebug reading `10 USD` batch=b7 line=2",
            "LevelInfo accepted batch=b7 line=2 quantity=10 currency=USD",
        ],
    );
}

#[test]
fn an_import_stops_at_the_first_bad_line() {
    let app = test_import();
    let error = app.import("3 EUR\n11 EUR\n4 EUR").unwrap_err();

    assert_eq!(
        format!("{error:#}"),
        "line 2: 11 is above the limit of 10 (batch b7)",
    );
    assert_eq!(
        app.lines.lock().unwrap().last().unwrap(),
        "LevelDebug reading `11 EUR` batch=b7 line=2",
    );
}

#[test]
fn an_amount_survives_its_text_form() {
    let amount = Amount::<TestImport> {
        currency: "EUR".to_owned(),
        quantity: 5,
    };
    let text = TestImport::write_amount(&amount);

    assert_eq!(text, "5 EUR");
    assert_eq!(test_import().parse_amount(&text).unwrap(), amount);
}
