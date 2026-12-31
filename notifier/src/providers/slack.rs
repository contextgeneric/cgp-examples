use cgp::prelude::*;

use crate::components::{Notifier, NotifierComponent};

/// Reads the channel from the application, and raises no error.
#[cgp_impl(new NotifyBySlack)]
#[use_type(HasErrorType.Error)]
impl Notifier {
    fn notify(
        &self,
        #[implicit] slack_channel: &str,
        recipient: &str,
        message: &str,
    ) -> Result<String, Error> {
        Ok(format!(
            "slack in {slack_channel} to @{recipient}: {message}"
        ))
    }
}
