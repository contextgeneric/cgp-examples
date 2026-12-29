use cgp::core::error::ErrorTypeProviderComponent;
use cgp::prelude::*;

use crate::components::NotifierComponent;
use crate::providers::NotifyBySlack;

/// Wires no raiser, since its notifier raises no error.
#[derive(HasField)]
pub struct SlackApp {
    pub slack_channel: String,
}

delegate_components! {
    SlackApp {
        ErrorTypeProviderComponent: UseType<String>,
        NotifierComponent: NotifyBySlack,
    }
}

check_components! {
    SlackApp {
        NotifierComponent,
    }
}
