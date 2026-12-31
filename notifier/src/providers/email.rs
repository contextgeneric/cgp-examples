use cgp::prelude::*;

use crate::components::{Notifier, NotifierComponent};

/// Reads the relay from the application, and refuses a recipient that is no email address.
#[cgp_impl(new NotifyByEmail)]
#[uses(CanRaiseError<String>)]
#[use_type(HasErrorType.Error)]
impl Notifier {
    fn notify(
        &self,
        #[implicit] smtp_relay: &str,
        recipient: &str,
        message: &str,
    ) -> Result<String, Error> {
        if !recipient.contains('@') {
            return Err(Self::raise_error(format!(
                "`{recipient}` is not an email address"
            )));
        }

        Ok(format!("email via {smtp_relay} to {recipient}: {message}"))
    }
}
