use std::{sync::Arc, time::Duration};

use der_parser::{Oid, nom::Into};
use rand::random_range;
use rusty_acse::{AcseRequestInformation, AeQualifier, ApTitle, RustyOsiSingleValueAcseInitiatorIsoStack};
use rusty_copp::{CoppConnectionInformation, RustyCoppInitiatorIsoStack};
use rusty_cosp::{CospProtocolInformation, RustyCospInitiatorIsoStack};
use rusty_cotp::{CotpProtocolInformation, RustyCotpConnection};
use rusty_iccp::{IccpAssociation, IccpMessage, RustyIccpAssociation};
use rusty_mms::{MmsConnection, MmsInitiator, RustyMmsInitiatorIsoStack};
use rusty_mms_service::{MmsServiceAssociation, RustyMmsServiceAssociationIsoStack};
use rusty_tpkt::{TcpTpktConnection, TcpTpktReader, TcpTpktWriter};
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
    subsystems::iccp::model::{IccpAssociationOperationalSource, IccpOperationalAssociation, IccpServerAssociationOperationalReport},
};

pub struct IccpAssociationState {
    status: String,
    online_association: Option<Box<RustyIccpAssociation>>,
}

impl IccpAssociationState {
    fn new(status: String) -> Self {
        Self { status, online_association: None }
    }
}

pub struct IccpAssociationManager {
    notifier: UnboundedSender<()>,
    state: Arc<RwLock<IccpAssociationState>>,
    association: Arc<RwLock<IccpOperationalAssociation>>,
}

impl IccpAssociationManager {
    pub fn new(association: IccpOperationalAssociation, acse_receiver: Option<UnboundedReceiver<Box<dyn MmsServiceAssociation>>>, event_listener: UnboundedSender<ScadaFoundryEvent>) -> Self {
        let status = Arc::new(RwLock::new(match acse_receiver {
            Some(_) => "Initialising".into(),
            None if matches!(association.source, IccpAssociationOperationalSource::Called { listener_id: Some(_), listener_name: _ }) => "Invalid".into(),
            None => "Idle".into(),
        }));

        match &association.source {
            IccpAssociationOperationalSource::Calling { host, port } => {
                let (notifier_sender, notifier_receiver) = unbounded_channel();
                tokio::task::spawn(iccp_calling_worker(host.into(), *port, Arc::new(RwLock::new(association.clone())), status.clone(), event_listener, notifier_receiver));
                Self { state: Arc::new(RwLock::new(IccpAssociationState::new("Idle".into()))), association: Arc::new(RwLock::new(association.clone())), notifier: notifier_sender }
            }
            IccpAssociationOperationalSource::Called { listener_id, listener_name } => {
                let (notifier_sender, notifier_receiver) = unbounded_channel();
                if let Some(x) = acse_receiver {
                    tokio::task::spawn(iccp_called_worker(Arc::new(RwLock::new(association.clone())), status.clone(), x, event_listener, notifier_receiver));
                }
                Self { state: Arc::new(RwLock::new(IccpAssociationState::new("Idle".into()))), association: Arc::new(RwLock::new(association.clone())), notifier: notifier_sender }
            }
        }
    }

    pub async fn fetch_registration_report(&self) -> IccpServerAssociationOperationalReport {
        IccpServerAssociationOperationalReport { status: self.state.read().await.status.clone(), association: self.association.read().await.clone() }
    }

    pub async fn close(&self) {
        let _ = self.notifier.send(());
        self.notifier.closed().await;
    }
}

async fn iccp_calling_worker(host: String, port: u16, association: Arc<RwLock<IccpOperationalAssociation>>, state: Arc<RwLock<String>>, event_listener: UnboundedSender<ScadaFoundryEvent>, mut notifier: UnboundedReceiver<()>) {
    loop {
        *state.write().await = "Connecting".into();
        match event_listener.send(ScadaFoundryEvent::IccpServerAssociationReport(IccpServerAssociationOperationalReport { association: association.read().await.clone(), status: "Connecting".into() })) {
            Ok(()) => (),
            Err(_) => return,
        }

        match try_iccp_calling_worker(&host, port, association.clone(), state.clone(), event_listener.clone(), &mut notifier).await {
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

async fn try_iccp_calling_worker(
    host: &String,
    port: u16,
    association: Arc<RwLock<IccpOperationalAssociation>>,
    state: Arc<RwLock<String>>,
    event_listener: UnboundedSender<ScadaFoundryEvent>,
    notifier: &mut UnboundedReceiver<()>,
) -> Result<(), anyhow::Error> {
    let tpkt_connection = TcpTpktConnection::connect(format!("{host}:{port}").parse()?).await?;
    let cotp_connection = RustyCotpConnection::<TcpTpktReader, TcpTpktWriter>::initiate(
        tpkt_connection,
        CotpProtocolInformation::initiator(association.read().await.local_data_center_parameters.tsap_id.clone(), association.read().await.remote_data_center_parameters.tsap_id.clone()),
        Default::default(),
    )
    .await?;
    let cosp_initiator = RustyCospInitiatorIsoStack::<TcpTpktReader, TcpTpktWriter>::new(
        cotp_connection,
        CospProtocolInformation::new(association.read().await.local_data_center_parameters.session_selector.clone(), association.read().await.remote_data_center_parameters.session_selector.clone()),
        Default::default(),
    )
    .await?;
    let copp_initiator = RustyCoppInitiatorIsoStack::<TcpTpktReader, TcpTpktWriter>::new(
        cosp_initiator,
        CoppConnectionInformation {
            calling_presentation_selector: association.read().await.local_data_center_parameters.presentation_selector.clone(),
            called_presentation_selector: association.read().await.remote_data_center_parameters.presentation_selector.clone(),
        },
    );
    let acse_initiator = RustyOsiSingleValueAcseInitiatorIsoStack::<TcpTpktReader, TcpTpktWriter>::new(
        copp_initiator,
        AcseRequestInformation {
            application_context_name: Oid::from(&[1, 0, 9506, 2, 1])?,
            called_ap_title: Some(ApTitle::Form2(association.read().await.remote_data_center_parameters.ae_title.ap_title.clone())),
            called_ae_qualifier: Some(AeQualifier::Form2(association.read().await.remote_data_center_parameters.ae_title.ae_qualifier.to_signed_bytes_be())),
            called_ap_invocation_identifier: association.read().await.remote_data_center_parameters.ap_invocation_identifier.clone(),
            called_ae_invocation_identifier: association.read().await.remote_data_center_parameters.ae_invocation_identifier.clone(),
            calling_ap_title: Some(ApTitle::Form2(association.read().await.local_data_center_parameters.ae_title.ap_title.clone())),
            calling_ae_qualifier: Some(AeQualifier::Form2(association.read().await.local_data_center_parameters.ae_title.ae_qualifier.to_signed_bytes_be())),
            calling_ap_invocation_identifier: association.read().await.local_data_center_parameters.ap_invocation_identifier.clone(),
            calling_ae_invocation_identifier: association.read().await.local_data_center_parameters.ae_invocation_identifier.clone(),
            implementation_information: None,
        },
    );
    let (mms_reader, mms_writer) = RustyMmsInitiatorIsoStack::<TcpTpktReader, TcpTpktWriter>::new(acse_initiator, Default::default()).initiate().await?.split().await?;

    let mms_association = RustyMmsServiceAssociationIsoStack::<TcpTpktReader, TcpTpktWriter>::new(mms_reader, mms_writer);
    let mut iccp_association = RustyIccpAssociation::new(mms_association.clone());

    event_listener.send(ScadaFoundryEvent::IccpServerAssociationReport(IccpServerAssociationOperationalReport { association: association.read().await.clone(), status: "Connected".into() }))?;

    loop {
        for message in iccp_association.receive_message().await? {
            match message {
                IccpMessage::Read(read_operation) => {}
                IccpMessage::StartTransferSet(start_transfer_set_operation) => todo!(),
                IccpMessage::CreateDataSet(create_data_set_operation) => todo!(),
                IccpMessage::GetDataSetNames(get_data_set_names_operation) => todo!(),
                IccpMessage::GetNextDsTransferSet(get_next_ds_transfer_set_operation) => todo!(),
                IccpMessage::IccpTransferSetReport(iccp_transfer_set_report) => todo!(),
                IccpMessage::MmsMessage(mms_service_message) => todo!(),
            }
        }
    }
}

async fn iccp_called_worker(
    association: Arc<RwLock<IccpOperationalAssociation>>,
    state: Arc<RwLock<String>>,
    acse_receiver: UnboundedReceiver<Box<dyn MmsServiceAssociation>>,
    mut event_listener: UnboundedSender<ScadaFoundryEvent>,
    mut notifier: UnboundedReceiver<()>,
) {
    loop {
        *state.write().await = "Idle".into();
        // TODO Registrations
        match event_listener.send(ScadaFoundryEvent::IccpServerAssociationReport(IccpServerAssociationOperationalReport { association: association.read().await.clone(), status: "Idle".into() })) {
            Ok(()) => (),
            Err(_) => return,
        }

        match try_iccp_worker(association.clone(), state.clone(), &mut event_listener, &mut notifier).await {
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

async fn try_iccp_worker(association: Arc<RwLock<IccpOperationalAssociation>>, state: Arc<RwLock<String>>, event_listener: &mut UnboundedSender<ScadaFoundryEvent>, notifier: &mut UnboundedReceiver<()>) -> Result<(), anyhow::Error> {
    *state.write().await = "Opening".into();
    // TODO registrations
    match event_listener.send(ScadaFoundryEvent::IccpServerAssociationReport(IccpServerAssociationOperationalReport { association: association.read().await.clone(), status: "Opening".into() })) {
        Ok(()) => (),
        Err(_) => return Ok(()),
    }

    *state.write().await = "Listening".into();
    // TODO Registrations
    match event_listener.send(ScadaFoundryEvent::IccpServerAssociationReport(IccpServerAssociationOperationalReport { association: association.read().await.clone(), status: "Listening".into() })) {
        Ok(()) => (),
        Err(_) => return Ok(()),
    }

    loop {
        tokio::select! {
            _ = notifier.recv() => return Ok(())
        };
    }
}
