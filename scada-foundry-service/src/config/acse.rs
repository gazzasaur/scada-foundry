use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AcseListener {
    pub id: String,
    pub name: String,
    pub host: String,
    pub port: u16,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AcseConfiguration {
    pub acse_listeners: Vec<AcseListener>,
}

impl Default for AcseConfiguration {
    fn default() -> Self {
        Self { acse_listeners: Default::default() }
    }
}
