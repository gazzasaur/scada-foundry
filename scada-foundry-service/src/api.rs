use crate::{
    subsystems::{acse::model::AcseListenerOperationalReport, iccp::model::IccpServerAssociationOperationalReport},
};

#[derive(Clone)]
pub enum ScadaFoundryEvent {
    AcseListenerReport(AcseListenerOperationalReport),

    // IccpAssociationUpdate(IccpServerOperationalAssociation),
    // IccpDataPointUpdate(IccpDataPointValue),

    IccpServerAssociationReport(IccpServerAssociationOperationalReport),
}

pub struct AcseControlCentre {
    pub tsap: Vec<u8>,
    pub ssap: Vec<u8>,
    pub psap: Vec<u8>,
}

pub struct AcseProtocolInformation {
    pub called: AcseControlCentre,
    pub calling: AcseControlCentre,
}
