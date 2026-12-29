use cgp_example_payment_import::contexts::NightlyImport;
use cgp_example_payment_import::import::Payments;
use cgp_example_payment_import::plain;

fn nightly_import() -> NightlyImport {
    NightlyImport {
        batch: "b7".to_owned(),
        max_quantity: 10,
    }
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
