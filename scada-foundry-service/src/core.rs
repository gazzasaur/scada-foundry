use std::sync::Arc;

use tokio::sync::{
    RwLock,
    mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel},
};
use uuid::Uuid;

use crate::{
    api::ScadaFoundryEvent, config::{ApplicationConfiguration, ApplicationConfigurationSubsystem, acse::AcseListener}, error::ScadaFoundryError, subsystems::{
        acse::{
            model::{AcseListenerOperationalReport, AcseListenerRegistration},
            subsystem::AcseSubsystem,
        }, iccp::{
            model::{IccpAssociationConfigurationSource, IccpAssociationOperationalReport, IccpAssociationRequest, IccpDatasetOperationalReport, UpdateIccpAssociationRequest}, subsystem::IccpSubsystem,
        },
    },
};

#[derive(Clone)]
pub struct ScadaFoundrySystem {
    acse_subsystem: Arc<RwLock<AcseSubsystem>>,
    iccp_subsystem: Arc<RwLock<IccpSubsystem>>,
    config_subsystem: Arc<RwLock<ApplicationConfigurationSubsystem>>,

    event_sender: UnboundedSender<ScadaFoundryEvent>,
    configuration: Arc<RwLock<ApplicationConfiguration>>,
    event_receiver: Arc<RwLock<UnboundedReceiver<ScadaFoundryEvent>>>,
}

impl ScadaFoundrySystem {
    pub async fn new(filename: String) -> Result<Self, ScadaFoundryError> {
        let (event_sender, event_receiver) = unbounded_channel();
        let config_subsystem = ApplicationConfigurationSubsystem::new(filename).await;
        let configuration = config_subsystem.load_active_configuration().await?;
        let scada_foundry_system = Self {
            event_sender: event_sender.clone(),
            event_receiver: Arc::new(RwLock::new(event_receiver)),

            acse_subsystem: Arc::new(RwLock::new(AcseSubsystem::new(event_sender.clone()))),
            iccp_subsystem: Arc::new(RwLock::new(IccpSubsystem::new(event_sender.clone()))),
            config_subsystem: Arc::new(RwLock::new(config_subsystem)),
            configuration: Arc::new(RwLock::new(configuration)),
        };
        scada_foundry_system.apply().await?;
        return Ok(scada_foundry_system);
    }

    pub async fn save(&self) -> Result<(), ScadaFoundryError> {
        self.config_subsystem.read().await.save_active_profile(self.configuration.read().await.clone()).await
    }

    async fn apply(&self) -> Result<(), ScadaFoundryError> {
        self.apply_acse_configuration().await?;
        self.apply_iccp_configuration().await?;
        Ok(())
    }

    async fn apply_acse_configuration(&self) -> Result<(), ScadaFoundryError> {
        let configuration = self.configuration.read().await;
        let mut acse_subsystem = self.acse_subsystem.write().await;

        for acse_listener in configuration.acse.acse_listeners.iter() {
            acse_subsystem.create_or_update_listener(acse_listener.id.to_owned(), acse_listener.name.to_owned(), acse_listener.host.to_owned(), acse_listener.port).await;
        }
        Ok(())
    }

    async fn apply_iccp_configuration(&self) -> Result<(), ScadaFoundryError> {
        let configuration = self.configuration.read().await;
        let mut acse_subsystem = self.acse_subsystem.write().await;
        let mut iccp_subsystem = self.iccp_subsystem.write().await;

        for iccp_association in configuration.iccp.associations.iter() {
            match &iccp_association.source {
                IccpAssociationConfigurationSource::Calling { host: _, port: _ } => {
                    let (listener, connection_receiver) = unbounded_channel();
                    iccp_subsystem.create_or_update_association(iccp_association.generate_report(None), Some(connection_receiver)).await;
                }
                IccpAssociationConfigurationSource::Called { listener_id: Some(listener_id) } => {
                    let (listener, connection_receiver) = unbounded_channel();
                    let registration = AcseListenerRegistration::new(
                        listener_id.to_owned(),
                        iccp_association.name.to_owned(),
                        "iccp".into(),
                        listener,
                        iccp_association.local_data_center_parameters.clone(),
                        iccp_association.remote_data_center_parameters.clone(),
                    );
                    let listener_name = acse_subsystem.register_with_listener(listener_id.to_owned(), registration).await;
                    iccp_subsystem.create_or_update_association(iccp_association.generate_report(listener_name), Some(connection_receiver)).await;
                }
                IccpAssociationConfigurationSource::Called { listener_id: None } => {
                    iccp_subsystem.create_or_update_association(iccp_association.generate_report(None), None).await;
                }
            }
        }

        for acse_listener in configuration.acse.acse_listeners.iter() {
            acse_subsystem.create_or_update_listener(acse_listener.id.to_owned(), acse_listener.name.to_owned(), acse_listener.host.to_owned(), acse_listener.port).await;
        }
        Ok(())
    }

    pub async fn list_acse_listeners(&self) -> Vec<AcseListenerOperationalReport> {
        self.acse_subsystem.read().await.list_listeners().await
    }

    pub async fn create_acse_listener(&self, name: String, host: String, port: u16) -> Result<AcseListenerOperationalReport, ScadaFoundryError> {
        let mut configuration = self.configuration.write().await;
        let configuration_subsystem = self.config_subsystem.read().await;
        let mut acse_subsystem = self.acse_subsystem.write().await;
        let result = self.try_create_acse_listener(&mut configuration, &mut acse_subsystem, name, host, port).await?;
        self.try_save(&configuration, &configuration_subsystem).await?;
        Ok(result)
    }

    pub(crate) async fn update_acse_listener(&self, id: String, name: String, host: String, port: u16) -> Result<AcseListenerOperationalReport, ScadaFoundryError> {
        let mut configuration = self.configuration.write().await;
        let configuration_subsystem = self.config_subsystem.read().await;
        let mut acse_subsystem = self.acse_subsystem.write().await;
        let mut iccp_subsystem = self.iccp_subsystem.write().await;
        let result = self.try_update_acse_listener(&mut configuration, &mut acse_subsystem, &mut iccp_subsystem, id, name, host, port).await?;
        self.try_save(&configuration, &configuration_subsystem).await?;
        Ok(result)
    }

    pub(crate) async fn delete_acse_listener(&self, id: String) -> Result<(), ScadaFoundryError> {
        let mut configuration = self.configuration.write().await;
        let configuration_subsystem = self.config_subsystem.read().await;
        let mut acse_subsystem = self.acse_subsystem.write().await;
        let result = self.try_delete_acse_listener(&mut configuration, &mut acse_subsystem, id).await?;
        self.try_save(&configuration, &configuration_subsystem).await?;
        Ok(result)
    }

    pub(crate) async fn list_iccp_associations(&self) -> Vec<IccpAssociationOperationalReport> {
        self.iccp_subsystem.read().await.list_associations().await
    }

    pub(crate) async fn create_iccp_association(&self, association: IccpAssociationRequest) -> Result<IccpAssociationOperationalReport, ScadaFoundryError> {
        let mut configuration = self.configuration.write().await;
        let configuration_subsystem = self.config_subsystem.read().await;
        let mut acse_subsystem = self.acse_subsystem.write().await;
        let mut iccp_subsystem = self.iccp_subsystem.write().await;
        let result = self.try_create_iccp_association(&mut configuration, &mut acse_subsystem, &mut iccp_subsystem, &association).await?;
        self.try_save(&configuration, &configuration_subsystem).await?;
        Ok(result)
    }

    pub(crate) async fn update_iccp_association(&self, association: UpdateIccpAssociationRequest) -> Result<IccpAssociationOperationalReport, ScadaFoundryError> {
        let mut configuration = self.configuration.write().await;
        let configuration_subsystem = self.config_subsystem.read().await;
        let mut acse_subsystem = self.acse_subsystem.write().await;
        let mut iccp_subsystem = self.iccp_subsystem.write().await;
        let result = self.try_update_iccp_association(&mut configuration, &mut acse_subsystem, &mut iccp_subsystem, &association).await?;
        self.try_save(&configuration, &configuration_subsystem).await?;
        Ok(result)
    }

    pub(crate) async fn delete_iccp_association(&self, id: String) -> Result<(), ScadaFoundryError> {
        let mut configuration = self.configuration.write().await;
        let configuration_subsystem = self.config_subsystem.read().await;
        let mut acse_subsystem = self.acse_subsystem.write().await;
        let mut iccp_subsystem = self.iccp_subsystem.write().await;
        let result = self.try_delete_iccp_association(&mut configuration, &mut acse_subsystem, &mut iccp_subsystem, id).await?;
        self.try_save(&configuration, &configuration_subsystem).await?;
        Ok(result)
    }

    pub async fn try_save(&self, configuration: &ApplicationConfiguration, config_subsystem: &ApplicationConfigurationSubsystem) -> Result<(), ScadaFoundryError> {
        config_subsystem.save_active_profile(configuration.clone()).await
    }

    async fn try_create_acse_listener(&self, configuration: &mut ApplicationConfiguration, acse_subsystem: &mut AcseSubsystem, name: String, host: String, port: u16) -> Result<AcseListenerOperationalReport, ScadaFoundryError> {
        if let Some(_) = configuration.acse.acse_listeners.iter().find(|x| x.name == name) {
            return Err(ScadaFoundryError::ApplicationError(format!("An ACSE listener already exists with the name {}.", name)));
        }
        let id = Uuid::new_v4().to_string();
        if matches!(configuration.acse.acse_listeners.iter().find(|x| x.id == id), Some(_)) {
            return Err(ScadaFoundryError::ApplicationError(format!("Failed to create ACSE Listener {}. Try again later.", name)));
        }
        configuration.acse.acse_listeners.push(AcseListener { id: id.to_owned(), name: name.to_owned(), host: host.to_owned(), port });
        Ok(acse_subsystem.create_or_update_listener(id, name, host, port).await)
    }

    async fn try_update_acse_listener(
        &self,
        configuration: &mut ApplicationConfiguration,
        acse_subsystem: &mut AcseSubsystem,
        iccp_subsystem: &mut IccpSubsystem,
        id: String,
        name: String,
        host: String,
        port: u16,
    ) -> Result<AcseListenerOperationalReport, ScadaFoundryError> {
        if let Some(_) = configuration.acse.acse_listeners.iter().find(|x| x.name == name && x.id != id) {
            return Err(ScadaFoundryError::ApplicationError(format!("An ACSE listener already exists with the name {}.", name)));
        }
        configuration.acse.acse_listeners.retain_mut(|x| x.id != id);
        configuration.acse.acse_listeners.push(AcseListener { id: id.to_owned(), name: name.to_owned(), host: host.to_owned(), port });
        let acse_listener = acse_subsystem.create_or_update_listener(id.to_owned(), name.to_owned(), host, port).await;
        for iccp_association in configuration.iccp.associations.iter() {
            if let IccpAssociationConfigurationSource::Called { listener_id: Some(listener_id) } = &iccp_association.source
                && listener_id == &(id.to_owned())
            {
                let (s, r) = unbounded_channel();
                let acse_registration =
                    AcseListenerRegistration::new(id.to_owned(), iccp_association.name.to_owned(), "iccp".into(), s, iccp_association.local_data_center_parameters.to_owned(), iccp_association.remote_data_center_parameters.to_owned());
                acse_subsystem.register_with_listener(id.to_owned(), acse_registration).await;
                iccp_subsystem.create_or_update_association(iccp_association.generate_report(Some(name.to_owned())), Some(r)).await;
            }
        }
        Ok(acse_listener)
    }

    async fn try_delete_acse_listener(&self, configuration: &mut ApplicationConfiguration, acse_subsystem: &mut AcseSubsystem, id: String) -> Result<(), ScadaFoundryError> {
        if configuration
            .iccp
            .associations
            .iter()
            .filter(|x| match &x.source {
                IccpAssociationConfigurationSource::Calling { host, port } => false,
                IccpAssociationConfigurationSource::Called { listener_id } => listener_id == &Some(id.to_owned()),
            })
            .last()
            .is_some()
        {
            return Err(ScadaFoundryError::ApplicationError("Cannot delete an ACSE listener while ICCP associations are attached".into()));
        }
        acse_subsystem.shutdown_listener(id.to_owned()).await;
        configuration.acse.acse_listeners.retain_mut(|x| x.id != id);
        Ok(())
    }

    async fn try_create_iccp_association(
        &self,
        mut configuration: &mut ApplicationConfiguration,
        mut acse_subsystem: &mut AcseSubsystem,
        mut iccp_subsystem: &mut IccpSubsystem,
        iccp_request: &IccpAssociationRequest,
    ) -> Result<IccpAssociationOperationalReport, ScadaFoundryError> {
        match &iccp_request.source {
            IccpAssociationConfigurationSource::Calling { host: _, port: _ } => self.try_create_iccp_client_association(&mut configuration, &mut iccp_subsystem, &iccp_request).await,
            IccpAssociationConfigurationSource::Called { listener_id } => self.try_create_iccp_server_association(&mut configuration, &mut acse_subsystem, &mut iccp_subsystem, listener_id.to_owned(), &iccp_request).await,
        }
    }

    async fn try_create_iccp_client_association(&self, configuration: &mut ApplicationConfiguration, iccp_subsystem: &mut IccpSubsystem, iccp_request: &IccpAssociationRequest) -> Result<IccpAssociationOperationalReport, ScadaFoundryError> {
        if let Some(_) = configuration.iccp.associations.iter().find(|x| x.name == iccp_request.name) {
            return Err(ScadaFoundryError::ApplicationError(format!("An ICCP association already exists with the name {}.", iccp_request.name)));
        }
        let id = Uuid::new_v4().to_string();
        if matches!(configuration.iccp.associations.iter().find(|x| x.id == id), Some(_)) {
            return Err(ScadaFoundryError::ApplicationError(format!("Failed to create ICCP Association {}. Try again later.", iccp_request.name)));
        }
        configuration.iccp.associations.push(iccp_request.generate_config(id.clone()));
        Ok(iccp_subsystem.create_or_update_association(iccp_request.generate_report(id, None), None).await)
    }

    async fn try_create_iccp_server_association(
        &self,
        configuration: &mut ApplicationConfiguration,
        acse_subsystem: &mut AcseSubsystem,
        iccp_subsystem: &mut IccpSubsystem,
        acse_id: Option<String>,
        iccp_request: &IccpAssociationRequest,
    ) -> Result<IccpAssociationOperationalReport, ScadaFoundryError> {
        if let Some(_) = configuration.iccp.associations.iter().find(|x| x.name == iccp_request.name) {
            return Err(ScadaFoundryError::ApplicationError(format!("An ICCP association already exists with the name {}.", iccp_request.name)));
        }
        let id = Uuid::new_v4().to_string();
        if matches!(configuration.iccp.associations.iter().find(|x| x.id == id), Some(_)) {
            return Err(ScadaFoundryError::ApplicationError(format!("Failed to create ICCP Association {}. Try again later.", iccp_request.name)));
        }
        let acse_name = match &acse_id {
            Some(id) => match configuration.acse.acse_listeners.iter().find(|x| &x.id == id) {
                Some(x) => Some(x.name.to_owned()),
                None => return Err(ScadaFoundryError::ApplicationError(format!("Failed to find ACSE listener attached to ICCP association {}.", iccp_request.name))),
            },
            None => None,
        };
        configuration.iccp.associations.push(iccp_request.generate_config(id.clone()));

        let acse_receiver = match &acse_id {
            Some(acse_id) => {
                let (s, r) = unbounded_channel();
                let acse_registration =
                    AcseListenerRegistration::new(id.to_owned(), iccp_request.name.to_owned(), "iccp".into(), s, iccp_request.local_data_center_parameters.to_owned(), iccp_request.remote_data_center_parameters.to_owned());
                acse_subsystem.register_with_listener(acse_id.to_owned(), acse_registration).await;
                Some(r)
            }
            None => None,
        };
        Ok(iccp_subsystem.create_or_update_association(iccp_request.generate_report(id, acse_name), acse_receiver).await)
    }

    async fn try_update_iccp_association(
        &self,
        mut configuration: &mut ApplicationConfiguration,
        mut acse_subsystem: &mut AcseSubsystem,
        mut iccp_subsystem: &mut IccpSubsystem,
        iccp_request: &UpdateIccpAssociationRequest,
    ) -> Result<IccpAssociationOperationalReport, ScadaFoundryError> {
        let a = match &iccp_request.source {
            IccpAssociationConfigurationSource::Calling { host: _, port: _ } => self.try_update_iccp_client_association(&mut configuration, &mut iccp_subsystem, &iccp_request).await,
            IccpAssociationConfigurationSource::Called { listener_id } => self.try_update_iccp_server_association(&mut configuration, &mut acse_subsystem, &mut iccp_subsystem, listener_id.to_owned(), &iccp_request).await,
        };
        return a;
    }

    async fn try_update_iccp_client_association(
        &self,
        configuration: &mut ApplicationConfiguration,
        iccp_subsystem: &mut IccpSubsystem,
        iccp_request: &UpdateIccpAssociationRequest,
    ) -> Result<IccpAssociationOperationalReport, ScadaFoundryError> {
        if let Some(_) = configuration.iccp.associations.iter().find(|x| x.name == iccp_request.name && x.id != iccp_request.id) {
            return Err(ScadaFoundryError::ApplicationError(format!("An ICCP association already exists with the name {}.", iccp_request.name)));
        }
        let Some(existing_association) = configuration.iccp.associations.extract_if(.., |x| x.id == iccp_request.id).last() else {
            return Err(ScadaFoundryError::ApplicationError("Failed to update non-existing association".into()))
        };
        configuration.iccp.associations.push(iccp_request.generate_config(existing_association));
        Ok(iccp_subsystem.create_or_update_association(iccp_request.generate_report(None), None).await)
    }

    async fn try_update_iccp_server_association(
        &self,
        configuration: &mut ApplicationConfiguration,
        acse_subsystem: &mut AcseSubsystem,
        iccp_subsystem: &mut IccpSubsystem,
        acse_id: Option<String>,
        iccp_request: &UpdateIccpAssociationRequest,
    ) -> Result<IccpAssociationOperationalReport, ScadaFoundryError> {
        if let Some(_) = configuration.iccp.associations.iter().find(|x| x.name == iccp_request.name && x.id != iccp_request.id) {
            return Err(ScadaFoundryError::ApplicationError(format!("An ICCP association already exists with the name {}.", iccp_request.name)));
        }
        let acse_name = match &acse_id {
            Some(id) => match configuration.acse.acse_listeners.iter().find(|x| &x.id == id) {
                Some(x) => Some(x.name.to_owned()),
                None => return Err(ScadaFoundryError::ApplicationError(format!("Failed to find ACSE listener attached to ICCP association {}.", iccp_request.name))),
            },
            None => None,
        };
        let Some(existing_association) = configuration.iccp.associations.extract_if(.., |x| x.id != iccp_request.id).last() else {
            return Err(ScadaFoundryError::ApplicationError("Failed to update non-existing association".into()))
        };
        configuration.iccp.associations.push(iccp_request.generate_config(existing_association));

        let acse_receiver = match &acse_id {
            Some(acse_id) => {
                let (s, r) = unbounded_channel();
                let acse_registration =
                    AcseListenerRegistration::new(iccp_request.id.to_owned(), iccp_request.name.to_owned(), "iccp".into(), s, iccp_request.local_data_center_parameters.to_owned(), iccp_request.remote_data_center_parameters.to_owned());
                acse_subsystem.register_with_listener(acse_id.to_owned(), acse_registration).await;
                Some(r)
            }
            None => None,
        };
        Ok(iccp_subsystem.create_or_update_association(iccp_request.generate_report(acse_name), acse_receiver).await)
    }

    async fn try_delete_iccp_association(&self, configuration: &mut ApplicationConfiguration, acse_subsystem: &mut AcseSubsystem, iccp_subsystem: &mut IccpSubsystem, id: String) -> Result<(), ScadaFoundryError> {
        configuration.iccp.associations.retain_mut(|x| x.id != id);
        acse_subsystem.deregister_with_listener(id.to_owned()).await;
        iccp_subsystem.close(id).await;
        Ok(())
    }
    
    pub async fn list_iccp_datasets(&self) -> Vec<IccpDatasetOperationalReport> {
        self.iccp_subsystem.read().await.list_datasets().await
    }
}
