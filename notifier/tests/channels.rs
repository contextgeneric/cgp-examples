use cgp_example_notifier::components::CanNotify;
use cgp_example_notifier::contexts::{App, EmailApp, SlackApp, notifier_from_config};

fn app_with(kind: &str) -> App {
    App {
        smtp_relay: "smtp.example.com".to_owned(),
        slack_channel: "#ops".to_owned(),
        notifier: notifier_from_config(kind).expect("the kind is known"),
    }
}

#[test]
fn an_application_of_one_channel_uses_it() {
    let email = EmailApp {
        smtp_relay: "smtp.example.com".to_owned(),
    };
    let slack = SlackApp {
        slack_channel: "#ops".to_owned(),
    };

    assert_eq!(
        email.notify("ada@example.com", "deployed").unwrap(),
        "email via smtp.example.com to ada@example.com: deployed",
    );
    assert_eq!(
        slack.notify("ada", "deployed").unwrap(),
        "slack in #ops to @ada: deployed",
    );
}

#[test]
fn the_configuration_chooses_the_channel() {
    assert_eq!(
        app_with("email")
            .notify("ada@example.com", "deployed")
            .unwrap(),
        "email via smtp.example.com to ada@example.com: deployed",
    );
    assert_eq!(
        app_with("slack").notify("ada", "deployed").unwrap(),
        "slack in #ops to @ada: deployed",
    );
    assert!(notifier_from_config("pager").is_none());
}

#[test]
fn an_error_passes_through_the_trait_object() {
    assert_eq!(
        app_with("email")
            .notify("ada", "deployed")
            .unwrap_err()
            .to_string(),
        "`ada` is not an email address",
    );
}

#[test]
fn a_new_value_in_the_field_changes_later_calls() {
    let mut app = app_with("email");
    app.notifier = notifier_from_config("slack").expect("the kind is known");

    assert_eq!(
        app.notify("ada", "deployed").unwrap(),
        "slack in #ops to @ada: deployed",
    );
}
