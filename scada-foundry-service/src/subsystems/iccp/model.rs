use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::subsystems::acse::model::AcseIdentityParameters;

#[derive(Clone, Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct IccpAssociationConfiguration {
    pub id: String,
    pub name: String,
    pub enabled: bool,
    pub version: String,

    pub local_domain: String,
    pub remote_domain: String,
    pub local_bilateral_table_id: String,
    pub remote_bilateral_table_id: String,

    pub source: IccpAssociationConfigurationSource,

    pub local_data_center_parameters: AcseIdentityParameters,
    pub remote_data_center_parameters: AcseIdentityParameters,

    pub local_points: HashMap<String, IccpPointConfiguration>,
    pub local_devices: HashMap<String, IccpDeviceConfiguration>,

    pub remote_points: HashMap<String, IccpPointConfiguration>,
    pub remote_devices: HashMap<String, IccpDeviceConfiguration>,
    pub datasets: HashMap<String, IccpDataSetConfiguration>,
}

#[derive(Clone, Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub enum IccpAssociationConfigurationSource {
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
pub struct IccpAssociationRequest {
    pub name: String,
    pub enabled: bool,
    pub version: String,

    pub local_domain: String,
    pub remote_domain: String,
    pub local_bilateral_table_id: String,
    pub remote_bilateral_table_id: String,

    pub source: IccpAssociationOperationalSource,

    pub local_data_center_parameters: AcseIdentityParameters,
    pub remote_data_center_parameters: AcseIdentityParameters,

    pub a: IccpAssociationOperationalReport
}

#[derive(Clone, Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct IccpAssociationOperationalReport {
    pub id: String,
    pub name: String,
    pub enabled: bool,
    pub version: String,

    pub local_domain: String,
    pub remote_domain: String,
    pub local_bilateral_table_id: String,
    pub remote_bilateral_table_id: String,

    pub source: IccpAssociationOperationalSource,

    pub local_data_center_parameters: AcseIdentityParameters,
    pub remote_data_center_parameters: AcseIdentityParameters,

    pub status: IccpAssociationOperationalStatus,
}

impl IccpAssociationOperationalReport {
    pub fn new(config: &IccpAssociationConfiguration, listener_name: Option<String>) -> Self {
        Self {
            id: config.id.to_owned(),
            name: config.id.to_owned(),
            enabled: config.enabled,
            version: config.version.to_owned(),
            local_domain: config.version.to_owned(),
            remote_domain: config.version.to_owned(),
            local_bilateral_table_id: config.version.to_owned(),
            remote_bilateral_table_id: config.version.to_owned(),
            source: match &config.source {
                IccpAssociationConfigurationSource::Calling { host, port } => IccpAssociationOperationalSource::Calling { host: host.to_owned(), port: *port },
                IccpAssociationConfigurationSource::Called { listener_id } => IccpAssociationOperationalSource::Called { listener_id: listener_id.to_owned(), listener_name: listener_name.to_owned() },
            },
            local_data_center_parameters: config.local_data_center_parameters.clone(),
            remote_data_center_parameters: config.remote_data_center_parameters.clone(),
            status: IccpAssociationOperationalStatus { name: "Idle".into(), reason: "".into() },
        }
    }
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
pub struct IccpAssociationOperationalStatus {
    pub name: String,
    pub reason: String,
}

#[derive(Clone, Serialize, Deserialize, Debug)]
pub enum IccpPointConfiguration {
    StateQ,
}

#[derive(Clone, Serialize, Deserialize, Debug)]
pub enum IccpDeviceConfiguration {
    Binary,
}

#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct IccpDataSetConfiguration {
    pub remote_points: HashMap<String, IccpPointConfiguration>,
    pub transfer_sets: Vec<IccpTransferSetConfiguration>,
}

#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct IccpTransferSetConfiguration {}
