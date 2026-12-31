use cgp::prelude::*;

/// Sends a notification, and returns a line that describes what was sent.
///
/// `#[derive_dyn]` also generates `DynNotifier<Context>`, a trait that can be used as a trait
/// object. An application that fixes its provider when it is built does not need it.
#[cgp_component(Notifier)]
#[derive_dyn]
#[use_type(HasErrorType.Error)]
pub trait CanNotify {
    fn notify(&self, recipient: &str, message: &str) -> Result<String, Error>;
}
