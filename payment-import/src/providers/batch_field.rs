use cgp::core::log::{CommonLogFieldsGetter, CommonLogFieldsGetterComponent, LogValue};
use cgp::prelude::*;

/// Adds the application's batch to each of its log lines.
#[cgp_impl(new BatchField)]
impl CommonLogFieldsGetter {
    const COMMON_LOG_KEYS: &'static [&'static str] = &["batch"];

    fn with_common_log_values<R>(
        &self,
        #[implicit] batch: &str,
        cont: impl FnOnce(&[&dyn LogValue]) -> R,
    ) -> R {
        cont(&[&batch])
    }
}
