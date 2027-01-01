use cgp::prelude::*;
use cgp_error_anyhow::UseAnyhowError;

use crate::components::NotifierComponent;
use crate::providers::NotifyByEmail;

#[derive(HasField)]
pub struct EmailApp {
    pub smtp_relay: String,
}

delegate_components! {
    EmailApp {
        namespace DefaultNamespace;

        @cgp.core.error: UseAnyhowError,

        NotifierComponent: NotifyByEmail,
    }
}

check_components! {
    EmailApp {
        NotifierComponent,
    }
}
