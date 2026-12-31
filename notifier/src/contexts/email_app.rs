use cgp::core::error::{ErrorRaiserComponent, ErrorTypeProviderComponent};
use cgp::extra::error::RaiseFrom;
use cgp::prelude::*;

use crate::components::NotifierComponent;
use crate::providers::NotifyByEmail;

#[derive(HasField)]
pub struct EmailApp {
    pub smtp_relay: String,
}

delegate_components! {
    EmailApp {
        open ErrorRaiserComponent;

        ErrorTypeProviderComponent: UseType<String>,
        @ErrorRaiserComponent.String: RaiseFrom,

        NotifierComponent: NotifyByEmail,
    }
}

check_components! {
    EmailApp {
        NotifierComponent,
    }
}
