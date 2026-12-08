use serde::{Deserialize, Serialize};

use crate::subsystems::iccp::model::{IccpAssociation, IccpAssociationSource};

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IccpConfiguration {
    pub associations: Vec<IccpAssociation<IccpAssociationSource>>,
}
