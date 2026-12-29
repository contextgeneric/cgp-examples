use cgp::core::error::{ErrorRaiserWithContextComponent, ErrorTypeProviderComponent};
use cgp::core::log::{IgnoreLog, LevelDebug, LevelInfo, LogFilterComponent};
use cgp::prelude::*;
use cgp_error_anyhow::{RaiseAnyhowError, UseAnyhowErrorType};
use cgp_log_tracing::LogToTracing;

use crate::components::{CurrencyTypeProviderComponent, QuantityTypeProviderComponent};
use crate::providers::{BatchField, WithBatch};
use crate::types::Currency;

/// The import that runs each night.
#[derive(HasField)]
pub struct NightlyImport {
    pub batch: String,
    pub max_quantity: u64,
}

delegate_components! {
    NightlyImport {
        namespace DefaultNamespace;

        CurrencyTypeProviderComponent: UseType<Currency>,
        QuantityTypeProviderComponent: UseType<u64>,

        @cgp.core.error.ErrorTypeProviderComponent: UseAnyhowErrorType,
        @cgp.core.error.raiser.ErrorRaiserWithContextComponent: WithBatch<RaiseAnyhowError>,
        @cgp.core.error.wrapper: RaiseAnyhowError,

        @cgp.core.log.logger: LogToTracing,
        @cgp.core.log.fields: BatchField,
        // No subscriber can turn these calls on, and an optimized build leaves their code out.
        @cgp.core.log.filter.LogFilterComponent.LevelDebug: IgnoreLog,
        @cgp.core.log.filter.LogFilterComponent.LevelInfo: LogToTracing,
    }
}
