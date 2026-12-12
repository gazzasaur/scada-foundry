use std::{collections::HashMap, error::Error};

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
pub struct ApplicationConfiguration {
    #[serde(skip_serializing)]
    pub filename: String,

    #[serde(default = "default")]
    pub active_profile: String,
    pub profiles: HashMap<String, ApplicationConfigurationVersion>,
}

#[derive(Serialize, Deserialize)]
pub enum ApplicationConfigurationVersion {
    Version0(SystemApplicationConfiguration),
}

#[derive(Serialize, Deserialize)]
pub struct SystemApplicationConfiguration {
    #[serde(default)]
    pub acse: AcseConfiguration,

    #[serde(default)]
    pub iccp: IccpConfiguration,
}

pub struct ApplicationConfigurationSubsystem {
    pub filename: String,
    pub configuration: ApplicationConfiguration,
}

impl ApplicationConfigurationSubsystem {
    pub async fn new(filename: &str) -> Result<Self, ScadaFoundryError> {
        let config_string: String = ApplicationConfigurationSubsystem::try_load_file(filename).await.map_err(to_app_error(format!("Failed to load application configuration: {filename}").as_str()))?;
        let configuration = ApplicationConfigurationSubsystem::try_parse(config_string, filename.into()).await.map_err(to_app_error(format!("Failed to load application configuration: {filename}").as_str()))?;
        Ok(Self { filename: filename.into(), configuration })
    }

    pub async fn fetch_active_configuration() -> ApplicationConfiguration {

    }

    pub async fn save(&self) -> Result<(), ScadaFoundryError> {
        self.try_save(self.filename.as_str()).await.map_err(to_app_error(format!("Failed to save application configuration: {}", self.filename).as_str())).into()
    }

    async fn try_load_file(filename: &str) -> Result<String, std::io::Error> {
        let mut file = File::open(filename).await?;
        let mut buffer = String::new();
        file.read_to_string(&mut buffer).await?;
        Ok(buffer)
    }

    async fn try_parse(config_string: String, f: String) -> Result<ApplicationConfiguration, Box<dyn Error>> {
        let mut config = tokio::task::spawn_blocking(move || serde_json::from_str::<ApplicationConfiguration>(config_string.as_str())).await??;
        config.filename = f;
        Ok(config)
    }

    async fn try_save(&self, filename: &str) -> Result<(), std::io::Error> {
        let json_data = serde_json::to_string_pretty(&self.configuration)?;
        let mut file = File::create(filename).await?;
        file.write_all(&json_data.as_bytes()).await?;
        Ok(())
    }
}
