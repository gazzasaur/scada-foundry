use std::{collections::HashMap, sync::Arc};

use rusty_mms_service::MmsServiceAssociation;
use serde::{Deserialize, Serialize};
use tokio::sync::mpsc::UnboundedSender;

use crate::config::acse::AcseIdentityParameters;

pub type AssociationQueue = UnboundedSender<Box<dyn MmsServiceAssociation>>;

#[derive(Clone, Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct AcseListenerOperationalReport {
    pub id: String,
    pub name: String,

    pub host: String,
    pub port: u16,

    pub status: String,
    pub registrations: Vec<AcseListenerRegistrationOperationalReport>,
}

#[derive(Clone, Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct AcseListenerRegistrationOperationalReport {
    pub id: String,
    pub name: String,
    pub subsystem_name: String,
    pub called: AcseIdentityParameters,
    pub calling: AcseIdentityParameters,
}

impl AcseListenerRegistrationOperationalReport {
    pub fn new(id: &String, name: &String, subsystem_name: &String, called: &AcseIdentityParameters, calling: &AcseIdentityParameters) -> Self {
        Self { id: id.to_owned(), name: name.to_owned(), subsystem_name: subsystem_name.to_owned(), called: called.to_owned(), calling: calling.to_owned() }
    }
}

pub struct AcseListenerRegistration {
    pub id: String,
    pub name: String,
    pub subsystem_name: String,
    pub listener: AssociationQueue,

    pub called: AcseIdentityParameters,
    pub calling: AcseIdentityParameters,
}
