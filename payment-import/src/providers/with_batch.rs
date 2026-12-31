use cgp::core::error::{ErrorRaiser, ErrorRaiserWithContext, ErrorRaiserWithContextComponent};
use cgp::prelude::*;

/// Adds the application's batch to a message, and gives the message to another raiser.
///
/// The message is a [`FormattedArguments`], which has no `Display` of its own, so this provider
/// formats `message.arguments`. The new message lives only for the call, and the bound on `Inner`
/// is therefore one for every lifetime.
#[cgp_impl(new WithBatch<Inner>)]
#[use_type(HasErrorType.Error)]
impl<'a, Inner> ErrorRaiserWithContext<FormattedArguments<'a>>
where
    Inner: for<'b> ErrorRaiser<Self, FormattedArguments<'b>>,
{
    fn raise_error_with_context(
        &self,
        #[implicit] batch: &str,
        message: FormattedArguments<'a>,
    ) -> Error {
        Inner::raise_error(FormattedArguments::new(format_args!(
            "{} (batch {batch})",
            message.arguments
        )))
    }
}
