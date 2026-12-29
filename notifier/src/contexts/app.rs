use std::sync::Arc;

use cgp::core::component::{AsDyn, UseDyn};
use cgp::core::error::{ErrorRaiserComponent, ErrorTypeProviderComponent};
use cgp::extra::error::RaiseFrom;
use cgp::prelude::*;

use crate::components::{DynNotifier, NotifierComponent};
use crate::providers::{NotifyByEmail, NotifyBySlack};

/// Has the settings of both channels, and the notifier that is in use.
#[derive(HasField)]
pub struct App {
    pub smtp_relay: String,
    pub slack_channel: String,
    pub notifier: Arc<dyn DynNotifier<App> + Send + Sync>,
}

delegate_components! {
    App {
        open ErrorRaiserComponent;

        ErrorTypeProviderComponent: UseType<String>,
        @ErrorRaiserComponent.String: RaiseFrom,

        NotifierComponent: UseDyn<Symbol!("notifier")>,
    }
}

/// Returns the notifier that a configuration file names, or `None` for an unknown name.
pub fn notifier_from_config(kind: &str) -> Option<Arc<dyn DynNotifier<App> + Send + Sync>> {
    match kind {
        "email" => Some(Arc::new(AsDyn::<NotifyByEmail>::new())),
        "slack" => Some(Arc::new(AsDyn::<NotifyBySlack>::new())),
        _ => None,
    }
}

// Checks the field and its type, and not the providers that the field may hold.
check_components! {
    App {
        NotifierComponent,
    }
}

// Checks each provider that the configuration may name. One whose setting `App` lacks fails here,
// with the name of the missing field.
check_components! {
    #[check_trait(CheckSelectableNotifiers)]
    #[check_providers(NotifyByEmail, NotifyBySlack)]
    App {
        NotifierComponent,
    }
}
