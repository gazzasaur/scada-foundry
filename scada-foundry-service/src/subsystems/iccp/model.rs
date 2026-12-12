use serde::{Deserialize, Serialize};

use crate::subsystems::acse::model::AcseIdentityParameters;

#[derive(Clone, Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub enum IccpAssociationSource {
    Calling {
        host: String,
        port: u16,
    },
    Called {
        #[serde(skip_serializing_if = "Option::is_none")]
        listener_id: Option<String>,
    },
}

#[derive(Clone, Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub enum IccpAssociationOperationalSource {
    Calling {
        host: String,
        port: u16,
    },
    Called {
        #[serde(skip_serializing_if = "Option::is_none")]
        listener_id: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        listener_name: Option<String>,
    },
}

#[derive(Clone, Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct IccpAssociationConfiguration {
    pub id: String,
    pub name: String,
    pub enabled: bool,
    pub version: String,

    pub local_domain: String,
    pub remote_domain: String,
    pub local_bilateral_table: String,
    pub remote_bilateral_table: String,

    pub source: IccpAssociationSource,

    pub local_data_center_parameters: AcseIdentityParameters,
    pub remote_data_center_parameters: AcseIdentityParameters,
}

#[derive(Clone, Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct IccpAssociation<T> {
    pub id: String,
    pub name: String,
    pub enabled: bool,
    pub version: String,

    pub local_domain: String,
    pub remote_domain: String,
    pub local_bilateral_table: String,
    pub remote_bilateral_table: String,

    pub source: T,

    pub local_data_center_parameters: AcseIdentityParameters,
    pub remote_data_center_parameters: AcseIdentityParameters,
}

impl From<&IccpAssociation<IccpAssociationSource>> for IccpAssociation<IccpAssociationOperationalSource> {
    fn from(value: &IccpAssociation<IccpAssociationSource>) -> Self {
        Self {
            id: value.id.clone(),
            name: value.name.clone(),
            enabled: value.enabled,
            version: value.version.clone(),

            local_domain: value.local_domain.clone(),
            remote_domain: value.remote_domain.clone(),
            local_bilateral_table: value.local_bilateral_table.clone(),
            remote_bilateral_table: value.remote_bilateral_table.clone(),

            local_data_center_parameters: value.local_data_center_parameters.clone(),
            remote_data_center_parameters: value.remote_data_center_parameters.clone(),

            source: match &value.source {
                IccpAssociationSource::Calling { host, port } => IccpAssociationOperationalSource::Calling { host: host.clone(), port: *port },
                IccpAssociationSource::Called { listener_id } => IccpAssociationOperationalSource::Called { listener_id: listener_id.clone(), listener_name: None },
            },
        }
    }
}

#[derive(Clone, Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct IccpListenerRegistrationOperationalReport {
    pub id: String,
    pub name: String,
    pub subsystem_name: String,
    pub called: AcseIdentityParameters,
    pub calling: AcseIdentityParameters,
}

#[derive(Clone, Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct IccpServerAssociationOperationalReport {
    pub association: IccpAssociation<IccpAssociationOperationalSource>,
    pub status: String,
}
