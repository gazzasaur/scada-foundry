use std::{collections::HashMap, sync::Arc, time::Duration};

use num_bigint::BigInt;
use rand::random_range;
use rusty_acse::{AeQualifier, ApTitle, RustyOsiSingleValueAcseAcceptorIsoStack};
use rusty_copp::RustyCoppAcceptorIsoStack;
use rusty_cosp::{CospConnectionParameters, RustyCospAcceptorIsoStack};
use rusty_cotp::{CotpConnectionParameters, CotpResponder, RustyCotpResponder};
use rusty_mms::{MmsListener, RustyMmsAcceptorIsoStack};
use rusty_mms_service::RustyMmsServiceAssociationIsoStack;
use rusty_tpkt::{TcpTpktConnection, TcpTpktReader, TcpTpktServer, TcpTpktWriter};
use thiserror::Error;
use tokio::{
    select,
    sync::{
        RwLock,
        mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel},
    },
};
use tracing::{error, warn};

use crate::{
    api::ScadaFoundryEvent,
    subsystems::acse::model::{AcseListenerOperationalReport, AcseListenerRegistration, AcseListenerRegistrationOperationalReport},
};

type RegistrationsMap = Arc<RwLock<HashMap<String, AcseListenerRegistration>>>;

struct AcseListenerSubWorker {
    notifier: UnboundedReceiver<()>,

    pub id: String,
    pub name: String,

    pub host: String,
    pub port: u16,

    status: Arc<RwLock<String>>,
    registrations: RegistrationsMap,
}

impl AcseListenerSubWorker {
    fn new(id: &String, name: &String, host: &String, port: u16, status: &Arc<RwLock<String>>, registrations: &RegistrationsMap, notifier: UnboundedReceiver<()>) -> Self {
        Self { notifier, id: id.to_owned(), name: name.to_owned(), host: host.to_owned(), port, status: status.clone(), registrations: registrations.clone() }
    }

    async fn fetch_registration_report(&self) -> AcseListenerOperationalReport {
        let registrations = self.registrations.read().await;
        let reports = registrations.values().map(|registration| AcseListenerRegistrationOperationalReport::new(&registration.id, &registration.name, &registration.subsystem_name, &registration.called, &registration.calling)).collect();
        AcseListenerOperationalReport { id: self.id.to_owned(), name: self.name.to_owned(), host: self.host.to_owned(), port: self.port, status: self.status.read().await.to_owned(), registrations: reports }
    }
}

#[derive(Error, Debug)]
enum AcseListenerWorkerError {
    #[error("Retry")]
    Retry,

    #[error("Closed")]
    Closed,
}

pub struct AcseListenerWorker {
    // This will terminate the worked if the parent goes out of scope.
    notifier: UnboundedSender<()>,

    pub id: String,
    pub name: String,

    host: String,
    port: u16,

    status: Arc<RwLock<String>>,
    registrations: RegistrationsMap,
}

impl AcseListenerWorker {
    pub fn new(id: String, name: String, host: String, port: u16, event_listener: UnboundedSender<ScadaFoundryEvent>) -> Self {
        let status = Arc::new(RwLock::new("Idle".into()));
        let registrations = Arc::new(RwLock::new(HashMap::new()));
        let (notifier_sender, notifier_receiver) = unbounded_channel();
        tokio::task::spawn(AcseListenerWorker::acse_worker_loop(AcseListenerSubWorker::new(&id, &name, &host, port, &status, &registrations, notifier_receiver), event_listener));
        Self { id, name, host, port, status, notifier: notifier_sender, registrations }
    }

    pub async fn fetch_registration_report(&self) -> AcseListenerOperationalReport {
        let registrations = self.registrations.read().await;
        let reports = registrations.values().map(|registration| AcseListenerRegistrationOperationalReport::new(&registration.id, &registration.name, &registration.subsystem_name, &registration.called, &registration.calling)).collect();
        AcseListenerOperationalReport { id: self.id.to_owned(), name: self.name.to_owned(), host: self.host.to_owned(), port: self.port, status: self.status.read().await.to_owned(), registrations: reports }
    }

    pub async fn register(&mut self, registration: AcseListenerRegistration) {
        self.registrations.write().await.insert(registration.id.clone(), registration);
    }

    pub async fn deregister(&mut self, id: &String) {
        self.registrations.write().await.remove(id);
    }

    pub async fn drain_registrations(&mut self) -> Vec<AcseListenerRegistration> {
        let _ = self.notifier.send(());
        self.notifier.closed().await;
        *self.status.write().await = "Closed".into();
        self.registrations.write().await.drain().into_iter().map(|(_, x)| x).collect()
    }

    async fn acse_worker_loop(mut sub_worker: AcseListenerSubWorker, mut event_listener: UnboundedSender<ScadaFoundryEvent>) {
        loop {
            match Self::acse_worker_loop_process(&mut sub_worker, &mut event_listener).await {
                Ok(()) => return,
                Err(AcseListenerWorkerError::Closed) => return,
                Err(AcseListenerWorkerError::Retry) => {}
            }
            select! {
                _ = tokio::time::sleep(Duration::from_secs(15 + random_range(0u64..15u64))) => (),
                _ = sub_worker.notifier.recv() => return,
            }
        }
    }

    async fn acse_worker_loop_process(sub_worker: &mut AcseListenerSubWorker, event_listener: &mut UnboundedSender<ScadaFoundryEvent>) -> Result<(), AcseListenerWorkerError> {
        Self::update_status_and_send_event("Opening", sub_worker, event_listener).await?;

        let host = &sub_worker.host;
        let port = &sub_worker.port;
        let address = format!("{host}:{port}").parse().map_err(|e| {
            error!("Failed to parse host and point {host}:{port}: {e:?}");
            AcseListenerWorkerError::Retry
        })?;

        let listener = TcpTpktServer::listen(address).await.map_err(|e| {
            error!("Failed to start TPKT listener {:?}", e);
            AcseListenerWorkerError::Retry
        })?;
        Self::update_status_and_send_event("Listening", sub_worker, event_listener).await?;

        loop {
            tokio::select! {
                connection = listener.accept() => tokio::task::spawn(Self::acse_connection_worker(connection.map_err(|e| {
                    error!("Failed to accept TPKT socket {:?}", e);
                    AcseListenerWorkerError::Retry
                })?, sub_worker.registrations.clone())),
                _ = sub_worker.notifier.recv() => return Ok(())
            };
            tokio::time::sleep(Duration::from_micros(50 + random_range(0u64..50u64))).await;
        }
    }

    async fn acse_connection_worker(connection: TcpTpktConnection, registrations: RegistrationsMap) {
        match tokio::time::timeout(Duration::from_secs(30), Self::acse_connection_worker_process(connection, &registrations)).await {
            Ok(Ok(())) => (),
            Ok(Err(e)) => {
                error!("Failed to establish mms server connection: {e}")
            }
            Err(e) => {
                error!("Timeout waiting to establish mms server connection: {e}")
            }
        };
    }

    // TODO Host Check
    async fn acse_connection_worker_process(connection: TcpTpktConnection, registrations: &RegistrationsMap) -> Result<(), anyhow::Error> {
        let (responder, cotp_info) = RustyCotpResponder::<TcpTpktReader, TcpTpktWriter>::new(connection, CotpConnectionParameters::default()).await?;
        let cotp_connection = responder.accept(cotp_info.clone().responder()).await?;
        let (cosp_acceptor, cosp_info) = RustyCospAcceptorIsoStack::<TcpTpktReader, TcpTpktWriter>::new(cotp_connection, CospConnectionParameters::default()).await?;
        let (copp_listener, copp_info) = RustyCoppAcceptorIsoStack::<TcpTpktReader, TcpTpktWriter>::new(cosp_acceptor).await?;
        let (acse_listener, acse_info) = RustyOsiSingleValueAcseAcceptorIsoStack::<TcpTpktReader, TcpTpktWriter>::new(copp_listener).await?;

        for registration in registrations.read().await.values() {
            if let Some(ApTitle::Form2(calling_ap_title)) = &acse_info.calling_ap_title
                && let Some(ApTitle::Form2(called_ap_title)) = &acse_info.called_ap_title
                && let Some(AeQualifier::Form2(calling_ae_qualifier)) = &acse_info.calling_ae_qualifier
                && let Some(AeQualifier::Form2(called_ae_qualifier)) = &acse_info.called_ae_qualifier
                && registration.calling.tsap_id.as_ref() == cotp_info.calling_tsap_id()
                && registration.calling.session_selector.as_ref() == cosp_info.calling_session_selector()
                && registration.calling.presentation_selector.as_ref() == copp_info.calling_presentation_selector.as_ref()
                && &registration.calling.ae_title.ap_title == calling_ap_title
                && registration.calling.ae_title.ae_qualifier == BigInt::from_signed_bytes_be(&calling_ae_qualifier)
                && registration.called.tsap_id.as_ref() == cotp_info.called_tsap_id()
                && registration.called.session_selector.as_ref() == cosp_info.called_session_selector()
                && registration.called.presentation_selector.as_ref() == copp_info.called_presentation_selector.as_ref()
                && &registration.called.ae_title.ap_title == called_ap_title
                && registration.called.ae_title.ae_qualifier == BigInt::from_signed_bytes_be(&called_ae_qualifier)
            {
                let mms_acceptor = RustyMmsAcceptorIsoStack::<TcpTpktReader, TcpTpktWriter>::new(acse_listener).await?;
                let mms_responder = mms_acceptor.responder().await?;
                let association = Box::new(RustyMmsServiceAssociationIsoStack::<TcpTpktReader, TcpTpktWriter>::accept(mms_responder).await?);

                if let Err(_) = registration.listener.send(association) {
                    warn!("A dead registration is still active. This can be normal if a connection is being processed at the same time it is removed, but this should be very rare.");
                }
                return Ok(());
            }
        }
        Ok(())
    }

    async fn update_status_and_send_event(status: &str, sub_worker: &mut AcseListenerSubWorker, event_listener: &mut UnboundedSender<ScadaFoundryEvent>) -> Result<(), AcseListenerWorkerError> {
        *sub_worker.status.write().await = status.into();
        event_listener.send(ScadaFoundryEvent::AcseListenerReport(sub_worker.fetch_registration_report().await)).map_err(|_| AcseListenerWorkerError::Closed)?;
        Ok(())
    }
}
