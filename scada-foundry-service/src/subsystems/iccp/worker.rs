use std::{sync::Arc, time::Duration};

use rand::random_range;
use rusty_mms_service::MmsServiceAssociation;
use tokio::{
    select,
    sync::{
        RwLock,
        mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel},
    },
};
use tracing::error;

use crate::{
    api::ScadaFoundryEvent,
    subsystems::iccp::model::{IccpAssociation, IccpAssociationOperationalSource, IccpOperationalAssociation, IccpServerAssociationOperationalReport},
};

pub struct IccpAssociationManager {
    notifier: UnboundedSender<()>,
    association: Arc<RwLock<IccpAssociation<IccpAssociationOperationalSource>>>,
    status: Arc<RwLock<String>>,
}

impl IccpAssociationManager {
    pub fn new(association: IccpOperationalAssociation, acse_receiver: Option<UnboundedReceiver<Box<dyn MmsServiceAssociation>>>, event_listener: UnboundedSender<ScadaFoundryEvent>) -> Self {
        let status = Arc::new(RwLock::new(match acse_receiver {
            Some(_) => "Initialising".into(),
            None if matches!(association.source, IccpAssociationOperationalSource::Called { listener_id: Some(_), listener_name: _ }) => "Invalid".into(),
            None => "Idle".into(),
        }));

        match &association.source {
            IccpAssociationOperationalSource::Calling { host: _, port: _ } => {
                let (notifier_sender, notifier_receiver) = unbounded_channel();
                tokio::task::spawn(iccp_calling_worker(Arc::new(RwLock::new(association.clone())), status.clone(), event_listener, notifier_receiver));
                Self { status: Arc::new(RwLock::new("Idle".into())), association: Arc::new(RwLock::new(association.clone())), notifier: notifier_sender }
            }
            IccpAssociationOperationalSource::Called { listener_id, listener_name } => {
                let (notifier_sender, notifier_receiver) = unbounded_channel();
                if let Some(x) = acse_receiver {
                    tokio::task::spawn(iccp_called_worker(Arc::new(RwLock::new(association.clone())), status.clone(), x, event_listener, notifier_receiver));
                }
                Self { status: Arc::new(RwLock::new("Idle".into())), association: Arc::new(RwLock::new(association.clone())), notifier: notifier_sender }
            }
        }
    }

    pub async fn fetch_registration_report(&self) -> IccpServerAssociationOperationalReport {
        IccpServerAssociationOperationalReport { status: self.status.read().await.clone(), association: self.association.read().await.clone() }
    }

    pub async fn close(&self) {
        let _ = self.notifier.send(());
        self.notifier.closed().await;
    }
}

async fn iccp_calling_worker(association: Arc<RwLock<IccpOperationalAssociation>>, state: Arc<RwLock<String>>, event_listener: UnboundedSender<ScadaFoundryEvent>, mut notifier: UnboundedReceiver<()>) {
    loop {
        *state.write().await = "Connecting".into();
        // TODO Registrations
        match event_listener.send(ScadaFoundryEvent::IccpServerAssociationReport(IccpServerAssociationOperationalReport { association: association.read().await.clone(), status: "Connecting".into() })) {
            Ok(()) => (),
            Err(_) => return,
        }

        // match try_iccp_worker(association.read().await.clone(), state.clone(), &mut event_listener, &mut notifier).await {
        //     Ok(()) => return,
        //     Err(e) => {
        //         error!("{e}");
        //         *state.write().await = "Error".into();
        //         // TODO Registrations
        //         match event_listener.send(ScadaFoundryEvent::IccpServerAssociationReport(IccpServerAssociationOperationalReport { association: association.read().await.clone(), status: "Error".into() })) {
        //             Ok(()) => (),
        //             Err(_) => return,
        //         }
        //     }
        // }
        select! {
            _ = tokio::time::sleep(Duration::from_secs(15 + random_range(0u64..15u64))) => (),
            _ = notifier.recv() => return,
        }
    }
}

async fn iccp_called_worker(association: Arc<RwLock<IccpOperationalAssociation>>, state: Arc<RwLock<String>>, acse_receiver: UnboundedReceiver<Box<dyn MmsServiceAssociation>>, mut event_listener: UnboundedSender<ScadaFoundryEvent>, mut notifier: UnboundedReceiver<()>) {
    loop {
        *state.write().await = "Idle".into();
        // TODO Registrations
        match event_listener.send(ScadaFoundryEvent::IccpServerAssociationReport(IccpServerAssociationOperationalReport { association: association.read().await.clone(), status: "Idle".into() })) {
            Ok(()) => (),
            Err(_) => return,
        }

        match try_iccp_worker(association.read().await.clone(), state.clone(), &mut event_listener, &mut notifier).await {
            Ok(()) => return,
            Err(e) => {
                error!("{e}");
                *state.write().await = "Error".into();
                // TODO Registrations
                match event_listener.send(ScadaFoundryEvent::IccpServerAssociationReport(IccpServerAssociationOperationalReport { association: association.read().await.clone(), status: "Error".into() })) {
                    Ok(()) => (),
                    Err(_) => return,
                }
            }
        }
        select! {
            _ = tokio::time::sleep(Duration::from_secs(15 + random_range(0u64..15u64))) => (),
            _ = notifier.recv() => return,
        }
    }
}

async fn try_iccp_worker(association: IccpAssociation<IccpAssociationOperationalSource>, state: Arc<RwLock<String>>, event_listener: &mut UnboundedSender<ScadaFoundryEvent>, notifier: &mut UnboundedReceiver<()>) -> Result<(), anyhow::Error> {
    *state.write().await = "Opening".into();
    // TODO registrations
    match event_listener.send(ScadaFoundryEvent::IccpServerAssociationReport(IccpServerAssociationOperationalReport { association: association.clone(), status: "Opening".into() })) {
        Ok(()) => (),
        Err(_) => return Ok(()),
    }

    *state.write().await = "Listening".into();
    // TODO Registrations
    match event_listener.send(ScadaFoundryEvent::IccpServerAssociationReport(IccpServerAssociationOperationalReport { association: association.clone(), status: "Listening".into() })) {
        Ok(()) => (),
        Err(_) => return Ok(()),
    }

    loop {
        tokio::select! {
            _ = notifier.recv() => return Ok(())
        };
    }
}
