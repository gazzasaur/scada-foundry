use tokio::sync::mpsc::UnboundedSender;

use crate::api::ScadaFoundryEvent;

pub mod iccp;

pub type EventQueue = UnboundedSender<ScadaFoundryEvent>;
