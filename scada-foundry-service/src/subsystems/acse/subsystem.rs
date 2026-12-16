use std::{
    collections::{HashMap, hash_map::Entry},
    sync::Arc,
};

use futures::future::join_all;
use tokio::sync::{RwLock, mpsc::UnboundedSender};

use crate::{
    api::ScadaFoundryEvent,
    subsystems::acse::{
        model::{AcseListenerOperationalReport, AcseListenerRegistration},
        worker::AcseListenerWorker,
    },
};

pub struct AcseSubsystem {
    event_listener: UnboundedSender<ScadaFoundryEvent>,
    listeners: Arc<RwLock<HashMap<String, AcseListenerWorker>>>,
}

impl AcseSubsystem {
    pub fn new(event_listener: UnboundedSender<ScadaFoundryEvent>) -> Self {
        return Self { listeners: Arc::new(RwLock::new(HashMap::new())), event_listener };
    }

    pub async fn list_listeners(&self) -> Vec<AcseListenerOperationalReport> {
        join_all(self.listeners.read().await.values().map(|l| l.fetch_registration_report())).await
    }

    pub async fn create_or_update_listener(&mut self, id: String, name: String, host: String, port: u16) -> AcseListenerOperationalReport {
        let mut listeners = self.listeners.write().await;

        return match listeners.entry(id.clone()) {
            Entry::Occupied(mut occupied_entry) => {
                let mut new_entry = AcseListenerWorker::new(id.clone(), name.clone(), host.clone(), port, self.event_listener.clone());
                for r in occupied_entry.get_mut().drain_registrations().await.into_iter() {
                    new_entry.register(r).await;
                }
                let listener_record = new_entry.fetch_registration_report().await;
                occupied_entry.insert(new_entry);
                listener_record
            }
            Entry::Vacant(vacant_entry) => {
                let new_entry = AcseListenerWorker::new(id, name, host, port, self.event_listener.clone());
                let listener_record = new_entry.fetch_registration_report().await;
                vacant_entry.insert_entry(new_entry);
                listener_record
            }
        };
    }

    pub async fn shutdown_listener(&mut self, id: String) {
        let mut listeners = self.listeners.write().await;

        return match listeners.entry(id.clone()) {
            Entry::Occupied(occupied_entry) => {
                let mut item = occupied_entry.remove();
                item.drain_registrations().await;
                let _ = self.event_listener.send(ScadaFoundryEvent::AcseListenerReport(item.fetch_registration_report().await));
            }
            Entry::Vacant(_) => (),
        };
    }

    pub async fn register_with_listener(&mut self, id: String, registration: AcseListenerRegistration) -> Option<String> {
        if let Entry::Occupied(mut x) = self.listeners.write().await.entry(id.clone()) {
            let listener = x.get_mut();
            listener.register(registration).await;
            return Some(listener.name.clone());
        }
        None
    }

    pub async fn deregister_with_listener(&mut self, id: String) {
        if let Entry::Occupied(mut x) = self.listeners.write().await.entry(id.clone()) {
            let listener = x.get_mut();
            listener.deregister(&id).await;
        }
    }
}
