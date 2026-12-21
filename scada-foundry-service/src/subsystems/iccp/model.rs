use std::collections::HashMap;

use rusty_iccp::{IccpData, IccpScopedIdentifier};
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
    pub datasets: Vec<IccpDataSetConfiguration>,
}

impl IccpAssociationConfiguration {
    pub fn generate_report(&self, listener_name: Option<String>) -> IccpAssociationOperationalReport {
        IccpAssociationOperationalReport {
            id: self.id.clone(),
            name: self.name.clone(),
            enabled: self.enabled,
            version: self.version.clone(),
            local_domain: self.local_domain.clone(),
            remote_domain: self.remote_domain.clone(),
            local_bilateral_table_id: self.local_bilateral_table_id.clone(),
            remote_bilateral_table_id: self.remote_bilateral_table_id.clone(),
            source: match &self.source {
                IccpAssociationConfigurationSource::Calling { host, port } => IccpAssociationOperationalSource::Calling { host: host.clone(), port: *port },
                IccpAssociationConfigurationSource::Called { listener_id } => IccpAssociationOperationalSource::Called { listener_id: listener_id.clone(), listener_name: listener_name.clone() },
            },
            local_data_center_parameters: self.local_data_center_parameters.clone(),
            remote_data_center_parameters: self.remote_data_center_parameters.clone(),
            status: IccpAssociationOperationalStatus { name: "Idle".into(), reason: "".into() },
        }
    }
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

    pub source: IccpAssociationConfigurationSource,

    pub local_data_center_parameters: AcseIdentityParameters,
    pub remote_data_center_parameters: AcseIdentityParameters,
}

impl IccpAssociationRequest {
    pub fn generate_config(&self, id: String) -> IccpAssociationConfiguration {
        IccpAssociationConfiguration {
            id,
            name: self.name.to_owned(),
            enabled: self.enabled,
            version: self.version.to_owned(),
            local_domain: self.local_domain.to_owned(),
            remote_domain: self.remote_domain.to_owned(),
            local_bilateral_table_id: self.local_bilateral_table_id.to_owned(),
            remote_bilateral_table_id: self.remote_bilateral_table_id.to_owned(),
            source: self.source.clone(),
            local_data_center_parameters: self.local_data_center_parameters.to_owned(),
            remote_data_center_parameters: self.remote_data_center_parameters.to_owned(),

            local_points: HashMap::new(),
            local_devices: HashMap::new(),
            remote_points: HashMap::new(),
            remote_devices: HashMap::new(),
            datasets: Vec::new(),
        }
    }

    pub fn generate_report(&self, id: String, listener_name: Option<String>) -> IccpAssociationOperationalReport {
        IccpAssociationOperationalReport {
            id,
            status: IccpAssociationOperationalStatus { name: "Idle".into(), reason: "".into() },
            name: self.name.to_owned(),
            enabled: self.enabled,
            version: self.version.to_owned(),
            local_domain: self.local_domain.to_owned(),
            remote_domain: self.remote_domain.to_owned(),
            local_bilateral_table_id: self.local_bilateral_table_id.to_owned(),
            remote_bilateral_table_id: self.remote_bilateral_table_id.to_owned(),
            source: match &self.source {
                IccpAssociationConfigurationSource::Calling { host, port } => IccpAssociationOperationalSource::Calling { host: host.to_owned(), port: *port },
                IccpAssociationConfigurationSource::Called { listener_id } => IccpAssociationOperationalSource::Called { listener_id: listener_id.to_owned(), listener_name },
            },
            local_data_center_parameters: self.local_data_center_parameters.to_owned(),
            remote_data_center_parameters: self.remote_data_center_parameters.to_owned(),
        }
    }
}

#[derive(Clone, Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct UpdateIccpAssociationRequest {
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
}

impl UpdateIccpAssociationRequest {
    pub fn generate_config(&self) -> IccpAssociationConfiguration {
        IccpAssociationConfiguration {
            id: self.id.to_owned(),
            name: self.name.to_owned(),
            enabled: self.enabled,
            version: self.version.to_owned(),
            local_domain: self.local_domain.to_owned(),
            remote_domain: self.remote_domain.to_owned(),
            local_bilateral_table_id: self.local_bilateral_table_id.to_owned(),
            remote_bilateral_table_id: self.remote_bilateral_table_id.to_owned(),
            source: self.source.clone(),
            local_data_center_parameters: self.local_data_center_parameters.to_owned(),
            remote_data_center_parameters: self.remote_data_center_parameters.to_owned(),

            local_points: HashMap::new(),
            local_devices: HashMap::new(),
            remote_points: HashMap::new(),
            remote_devices: HashMap::new(),
            datasets: Vec::new(),
        }
    }

    pub fn generate_report(&self, listener_name: Option<String>) -> IccpAssociationOperationalReport {
        IccpAssociationOperationalReport {
            id: self.id.to_owned(),
            status: IccpAssociationOperationalStatus { name: "Idle".into(), reason: "".into() },
            name: self.name.to_owned(),
            enabled: self.enabled,
            version: self.version.to_owned(),
            local_domain: self.local_domain.to_owned(),
            remote_domain: self.remote_domain.to_owned(),
            local_bilateral_table_id: self.local_bilateral_table_id.to_owned(),
            remote_bilateral_table_id: self.remote_bilateral_table_id.to_owned(),
            source: match &self.source {
                IccpAssociationConfigurationSource::Calling { host, port } => IccpAssociationOperationalSource::Calling { host: host.to_owned(), port: *port },
                IccpAssociationConfigurationSource::Called { listener_id } => IccpAssociationOperationalSource::Called { listener_id: listener_id.to_owned(), listener_name },
            },
            local_data_center_parameters: self.local_data_center_parameters.to_owned(),
            remote_data_center_parameters: self.remote_data_center_parameters.to_owned(),
        }
    }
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

#[derive(Clone, Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub enum IccpDataType {
    StateQ
}

#[derive(Clone, Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct IccpDataPointConfiguration {
    pub id: String,
    pub name: String,
    pub dataset: String,

    pub iccp_data_type: IccpDataType,
}

#[derive(Clone, Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct IccpDatasetConfiguration {
    pub id: String,
    pub name: String,
    pub association: String,

    pub enabled: bool,

    pub interval: Option<u64>,
    pub integrity: Option<u64>,
    pub report_by_exception: bool,
    pub report_on_object_change: bool,
}

#[derive(Clone, Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct NamedEntity {
    pub id: String,
    pub name: String,
}

#[derive(Clone, Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct IccpDatapointOperationalReport {
    pub id: String,
    pub name: IccpIdentifier,
    pub dataset: NamedEntity,

    pub data: IccpData,
    pub status: IccpAssociationOperationalStatus,
}

#[derive(Clone, Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub enum IccpDatasetSourceOperationalReport {
    Client,
    Server,
}

#[derive(Clone, Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct IccpDatasetOperationalReport {
    pub id: String,
    pub name: String,
    pub association: String,
    pub source: IccpDatasetSourceOperationalReport,

    pub enabled: bool,

    pub interval: Option<u64>,
    pub integrity: Option<u64>,
    pub report_by_exception: bool,
    pub report_on_object_change: bool,

    pub status: IccpAssociationOperationalStatus,
}

#[derive(Clone, Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub enum IccpAssociationConfigurationSource {
    #[serde(rename_all = "camelCase")]
    Calling {
        host: String,
        port: u16,
    },
    #[serde(rename_all = "camelCase")]
    Called {
        #[serde(skip_serializing_if = "Option::is_none")]
        listener_id: Option<String>,
    },
}

#[derive(Clone, Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub enum IccpAssociationOperationalSource {
    #[serde(rename_all = "camelCase")]
    Calling {
        host: String,
        port: u16,
    },
    #[serde(rename_all = "camelCase")]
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
#[serde(rename_all = "camelCase")]
pub enum DataPointValidity {
    Valid,
    Held,
    Suspect,
    Invalid,
}

// TODO Verify the order against the standard
#[derive(Clone, Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub enum DataPointSource {
    Telemetered,
    Entered,
    Calculated,
    Estimated,
}

#[derive(Clone, Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub enum DataPointNormal {
    Normal,
    Abnormal,
}

#[derive(Clone, Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub enum DataPointTimestampQuality {
    Valid,
    Invalid,
}

#[derive(Clone, Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub enum IccpPointConfiguration {
    State {
        state: u8,
        validity: DataPointValidity,
        current_source: DataPointSource,
        normal_source: DataPointSource,
        normal: DataPointNormal,
        timestamp_quality: DataPointTimestampQuality,
    },
}

#[derive(Clone, Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub enum IccpDeviceConfiguration {
    Binary,
}

#[derive(Clone, Serialize, Deserialize, Debug, Hash, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "camelCase")]
pub enum IccpIdentifier {
    Vcc { name: String },
    Icc { domain: String, name: String },
}

#[derive(Clone, Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct IccpDataSetConfiguration {
    pub name: String,
    pub points: Vec<IccpPointConfiguration>,
    pub transfer_sets: Vec<IccpTransferSetConfiguration>,
}

#[derive(Clone, Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct IccpTransferSetConfiguration {}
