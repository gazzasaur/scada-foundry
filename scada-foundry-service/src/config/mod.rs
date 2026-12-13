use std::collections::{HashMap, hash_map::Entry};

use serde::{Deserialize, Serialize};
use tokio::{
    fs::File,
    io::{AsyncReadExt, AsyncWriteExt},
};

use crate::{
    config::{acse::AcseConfiguration, iccp::IccpConfiguration},
    error::{ScadaFoundryError, to_app_error},
};

pub mod acse;
pub mod iccp;

#[derive(Serialize, Deserialize)]
pub struct ApplicationConfigurations {
    #[serde(default = "default_active_profile")]
    pub active_profile: String,

    #[serde(default = "default_profiles")]
    pub profiles: HashMap<String, ApplicationConfigurationVersion>,
}

pub fn default_active_profile() -> String {
    "default".into()
}

pub fn default_profiles() -> HashMap<String, ApplicationConfigurationVersion> {
    HashMap::from_iter(vec![("default".into(), ApplicationConfigurationVersion::Version0(ApplicationConfiguration::default()))])
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ApplicationConfigurationVersion {
    Version0(ApplicationConfiguration),
}

#[derive(Clone, Serialize, Deserialize)]
pub struct ApplicationConfiguration {
    #[serde(default)]
    pub acse: AcseConfiguration,

    #[serde(default)]
    pub iccp: IccpConfiguration,
}

impl Default for ApplicationConfiguration {
    fn default() -> Self {
        Self { acse: Default::default(), iccp: Default::default() }
    }
}

pub struct ApplicationConfigurationSubsystem {
    pub filename: String,
}

impl ApplicationConfigurationSubsystem {
    pub async fn new(filename: String) -> Self {
        Self { filename }
    }

    pub async fn load_active_configuration(&self) -> Result<ApplicationConfiguration, ScadaFoundryError> {
        let mut configuration = self.try_load_file().await.map_err(to_app_error(format!("Failed to load application configuration: {}", self.filename).as_str()))?;

        match configuration.profiles.entry(configuration.active_profile.clone()) {
            Entry::Occupied(occupied_entry) => match occupied_entry.remove() {
                ApplicationConfigurationVersion::Version0(application_configuration) => Ok(application_configuration),
            },
            Entry::Vacant(_) => return Err(ScadaFoundryError::ApplicationError(format!("Failed to load active profile {}", configuration.active_profile))),
        }
    }

    pub async fn save_active_profile(&self, configuration: ApplicationConfiguration) -> Result<(), ScadaFoundryError> {
        let mut current_configuration = self.try_load_file().await?;
        let active_profile = current_configuration.active_profile.clone();
        current_configuration.profiles.insert(active_profile, ApplicationConfigurationVersion::Version0(configuration));

        let json_data = serde_json::to_string_pretty(&current_configuration).map_err(|e| ScadaFoundryError::ApplicationError(format!("Failed to serialise configuration: {}", e)))?;
        let mut file = File::create(self.filename.clone()).await.map_err(|e| ScadaFoundryError::ApplicationError(format!("Failed to create or open configuration file {}: {}", self.filename, e)))?;
        file.write_all(&json_data.as_bytes()).await.map_err(|e| ScadaFoundryError::ApplicationError(format!("Failed to write configuration file {}: {}", self.filename, e)))?;
        Ok(())
    }

    async fn try_load_file(&self) -> Result<ApplicationConfigurations, ScadaFoundryError> {
        let mut file = File::open(&self.filename).await.map_err(|e| ScadaFoundryError::ApplicationError(format!("Failed to open file {}: {}", self.filename, e)))?;
        let mut config_string = String::new();
        file.read_to_string(&mut config_string).await.map_err(|e| ScadaFoundryError::ApplicationError(format!("Failed to read file {}: {}", self.filename, e)))?;
        Ok(self.try_parse(config_string).await?)
    }

    async fn try_parse(&self, config_string: String) -> Result<ApplicationConfigurations, ScadaFoundryError> {
        let task_result = match tokio::task::spawn_blocking(move || serde_json::from_str::<ApplicationConfigurations>(config_string.as_str())).await {
            Ok(x) => x,
            Err(e) => return Err(ScadaFoundryError::ApplicationError(format!("Failed to parse configuration {} due to an unknown processing error: {}", self.filename, e).into())),
        };
        task_result.map_err(|e| ScadaFoundryError::ApplicationError(format!("Failed to parse configuration {}: {}", self.filename, e).into()))
    }
}
