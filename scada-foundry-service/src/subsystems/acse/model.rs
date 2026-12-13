use crate::utils::deserialise_bigint;
use crate::utils::deserialise_oid;
use crate::utils::serialise_bigint;
use crate::utils::serialise_oid;
use der_parser::Oid;
use num_bigint::BigInt;
use rusty_mms_service::MmsServiceAssociation;
use serde::{Deserialize, Serialize};
use serde_with::serde_as;
use tokio::sync::mpsc::UnboundedSender;

pub type AssociationQueue = UnboundedSender<Box<dyn MmsServiceAssociation>>;

#[derive(Clone, Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct AcseAeTitle {
    #[serde(serialize_with = "serialise_oid", deserialize_with = "deserialise_oid")]
    pub ap_title: Oid<'static>,

    #[serde(serialize_with = "serialise_bigint", deserialize_with = "deserialise_bigint")]
    pub ae_qualifier: BigInt,
}

#[serde_as]
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AcseIdentityParameters {
    #[serde_as(as = "Option<serde_with::hex::Hex>")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tsap_id: Option<Vec<u8>>,

    #[serde_as(as = "Option<serde_with::hex::Hex>")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_selector: Option<Vec<u8>>,

    #[serde_as(as = "Option<serde_with::hex::Hex>")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub presentation_selector: Option<Vec<u8>>,

    pub ae_title: AcseAeTitle,

    #[serde_as(as = "Option<serde_with::hex::Hex>")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ap_invocation_identifier: Option<Vec<u8>>,

    #[serde_as(as = "Option<serde_with::hex::Hex>")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ae_invocation_identifier: Option<Vec<u8>>,
}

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

impl AcseListenerRegistration {
    pub fn new(id: String, name: String, subsystem_name: String, listener: AssociationQueue, called: AcseIdentityParameters, calling: AcseIdentityParameters) -> Self {
        Self { id, name, subsystem_name, listener, called, calling }
    }
}
