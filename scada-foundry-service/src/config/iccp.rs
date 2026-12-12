use serde::{Deserialize, Serialize};

use crate::subsystems::iccp::model::{IccpAssociation, IccpAssociationConfiguration, IccpAssociationSource};

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IccpConfiguration {
    pub associations: Vec<IccpAssociationConfiguration>,
}

impl Default for IccpConfiguration {
    fn default() -> Self {
        Self { associations: Default::default() }
    }
}