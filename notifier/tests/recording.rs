use std::sync::{Arc, Mutex};

use cgp::prelude::*;
use cgp_example_notifier::components::{CanNotify, DynNotifier};
use cgp_example_notifier::contexts::App;

/// Records what it was asked to send.
///
/// A provider is only a name on the type level and has no state, so this type implements the trait
/// behind the trait object instead.
#[derive(Default)]
struct RecordingNotifier {
    sent: Mutex<Vec<(String, String)>>,
}

impl<Context: HasErrorType> DynNotifier<Context> for RecordingNotifier {
    fn notify(
        &self,
        _context: &Context,
        recipient: &str,
        message: &str,
    ) -> Result<String, Context::Error> {
        self.sent
            .lock()
            .unwrap()
            .push((recipient.to_owned(), message.to_owned()));

        Ok("recorded".to_owned())
    }
}

#[test]
fn a_test_reads_what_the_application_sent() {
    let recorder = Arc::new(RecordingNotifier::default());
    let app = App {
        smtp_relay: String::new(),
        slack_channel: String::new(),
        notifier: recorder.clone(),
    };

    assert_eq!(app.notify("ada", "deployed"), Ok("recorded".to_owned()));
    assert_eq!(
        *recorder.sent.lock().unwrap(),
        [("ada".to_owned(), "deployed".to_owned())],
    );
}
