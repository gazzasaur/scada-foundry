use std::{
    collections::{HashMap, hash_map::Entry},
    sync::Arc,
};

use rusty_mms_service::MmsServiceAssociation;
use tokio::sync::{
    RwLock,
    mpsc::{UnboundedReceiver, UnboundedSender},
};
use tracing::warn;

use crate::{api::ScadaFoundryEvent, subsystems::iccp::{model::{IccpAssociationOperationalReport, IccpDatasetOperationalReport}, worker::IccpAssociationWorker}};

pub struct IccpSubsystem {
    event_listener: UnboundedSender<ScadaFoundryEvent>,
    associations: Arc<RwLock<HashMap<String, IccpAssociationWorker>>>,
}

impl IccpSubsystem {
    pub fn new(event_listener: UnboundedSender<ScadaFoundryEvent>) -> Self {
        return Self { associations: Arc::new(RwLock::new(HashMap::new())), event_listener };
    }

    pub async fn list_associations(&self) -> Vec<IccpAssociationOperationalReport> {
        let mut reports = vec![];
        for worker in self.associations.read().await.values() {
            reports.push(worker.fetch_registration_report().await);
        }
        reports
    }

    pub async fn list_server_associations(&self) -> Vec<IccpAssociationOperationalReport> {
        let mut reports = vec![];
        for worker in self.associations.read().await.values() {
            reports.push(worker.fetch_registration_report().await);
        }
        reports
    }

    pub async fn create_or_update_association(&mut self, association: IccpAssociationOperationalReport, acse_receiver: Option<UnboundedReceiver<Box<dyn MmsServiceAssociation>>>) -> IccpAssociationOperationalReport {
        let mut associations = self.associations.write().await;
        
        let worker = IccpAssociationWorker::new(association.clone(), acse_receiver, self.event_listener.clone());
        let association_record = worker.fetch_registration_report().await;

        match associations.entry(association.id) {
            Entry::Occupied(mut occupied_entry) => {
                occupied_entry.get().close().await;
                occupied_entry.insert(worker);
            }
            Entry::Vacant(vacant_entry) => {
                vacant_entry.insert_entry(worker);
            }
        };
        association_record
    }

    // TODO Should separate close into stop and delete
    pub async fn close(&mut self, id: String) {
        let mut associations = self.associations.write().await;

        return match associations.entry(id.clone()) {
            Entry::Occupied(occupied_entry) => {
                let _ = occupied_entry.get().close().await;
                let item = occupied_entry.remove();
                let _ = self.event_listener.send(ScadaFoundryEvent::IccpServerAssociationReport(item.fetch_registration_report().await));
            }
            Entry::Vacant(_) => (),
        };
    }

    pub async fn list_datasets(&self) -> Vec<IccpDatasetOperationalReport> {
        let mut reports = vec![];
        for worker in self.associations.read().await.values() {
            reports.push(worker.fetch_dataset_reports().await);
        }
        reports
    }
}
