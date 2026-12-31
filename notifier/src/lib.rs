//! A service that sends notifications by email or by Slack, as its configuration file chooses. The
//! modules follow these steps:
//!
//! 1. [`components`] has the notifier, and [`providers`] has one implementation for each channel.
//! 2. [`contexts::EmailApp`] and [`contexts::SlackApp`] fix the channel when the program is built.
//! 3. [`contexts::App`] calls the notifier that its field holds, so one application serves both
//!    channels.
//!
//! The test in `tests/recording.rs` gives [`contexts::App`] a notifier of its own, which records
//! what it was asked to send.

pub mod components;
pub mod contexts;
pub mod providers;
