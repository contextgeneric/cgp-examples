use cgp::prelude::*;
use cgp_error_anyhow::UseAnyhowError;

use crate::components::NotifierComponent;
use crate::providers::NotifyBySlack;

#[derive(HasField)]
pub struct SlackApp {
    pub slack_channel: String,
}

delegate_components! {
    SlackApp {
        namespace DefaultNamespace;

        @cgp.core.error: UseAnyhowError,

        NotifierComponent: NotifyBySlack,
    }
}

check_components! {
    SlackApp {
        NotifierComponent,
    }
}
