pub mod api;
pub mod config;
mod core;
pub mod error;
pub mod subsystems;
pub mod utils;
pub mod webservice;

use std::{net::SocketAddr, time::Duration};

use anyhow::Error;
use axum::{
    Json, Router,
    extract::{
        ConnectInfo, State,
        ws::{Message, WebSocket, WebSocketUpgrade},
    },
    http::StatusCode,
    response::IntoResponse,
    routing::{any, get, post},
};
use axum_extra::{TypedHeader, headers};
use clap::Parser;
use serde::{Deserialize, Serialize};
use tokio::{join, sync::mpsc::unbounded_channel};
use tower_http::{
    cors::CorsLayer,
    trace::{DefaultMakeSpan, TraceLayer},
};
use tracing::{error, warn};

use crate::{
    api::ScadaFoundryEvent::{self, AcseListenerReport},
    config::acse::AcseListener,
    core::ScadaFoundrySystem,
    error::ScadaFoundryError,
    subsystems::{acse::model::AcseListenerOperationalReport, iccp::model::IccpAssociationOperationalReport},
};

/// SCADA Foundry Server
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// The file containing the server configuration
    #[arg(short, long, default_value = "config.json")]
    config_file: String,
}

#[tokio::main]
async fn main() -> Result<(), Error> {
    tracing_subscriber::fmt::init();

    let args = Args::parse();
    let scada_foundry_system = ScadaFoundrySystem::new(args.config_file).await?;

    // // TODO This lazily removes queues when events occur.
    // // Can also call 'closed' on all the queues to remove them immediately after they are closed.
    // let queue_worker_iccp_manager = iccp_subsystem.clone();
    // tokio::task::spawn(async move {
    //     let mut queues = VecDeque::new();

    //     loop {
    //         tokio::select! {
    //             x = global_listener_receiver.recv() => match x {
    //                 Some(x) => {
    //                     queues = queues.drain(..).into_iter().filter_map(|q: UnboundedSender<ScadaFoundryEvent>| {
    //                         match q.send(x.clone()) {
    //                             Ok(()) => Some(q),
    //                             Err(_) => None,
    //                         }
    //                     }).collect();
    //                 },
    //                 None => (),
    //             },
    //             x = stream_queue_receiver.recv() => match x {
    //                 Some(x) => queues.push_back(x),
    //                 None => return,
    //             }
    //         }
    //     }
    // });

    let cors = CorsLayer::permissive();
    let app = Router::new()
        .route("/", get(root))
        .route("/app/api/fetchacselisteners", get(fetch_acse_listeners))
        .route("/app/api/createacselistener", post(create_acse_listener))
        .route("/app/api/updateacselistener", post(update_acse_listener))
        .route("/app/api/deleteacselistener", post(delete_acse_listener))
        // .route("/app/api/fetchiccpassociations", get(fetch_iccp_associations))
        // .route("/app/api/createiccpassociation", post(create_iccp_association))
        // .route("/app/api/fetchiccpdatapoints", get(fetch_iccp_data_points))
        // .route("/app/api/createiccpdatapoint", post(create_iccp_data_point))
        .route("/app/ws", any(ws_handler))
        .with_state(scada_foundry_system)
        .layer(TraceLayer::new_for_http().make_span_with(DefaultMakeSpan::default().include_headers(true)))
        .layer(cors);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();

    let web_server_task = axum::serve(listener, app.into_make_service_with_connect_info::<SocketAddr>());
    let _ = join!(web_server_task);

    Ok(())
}

async fn root() -> &'static str {
    "Hello, World!"
}

// enum WebServiceResult<T> {
//     Success(T),
//     BadRequest,
//     InternalError,
// }

// impl<T> WebServiceResult<T> {
//     pub fn success(value: T) -> Self {
//         WebServiceResult::Success(value)
//     }

//     pub fn bad_reqeust(message: String) -> Self {
//         error!(message);
//         WebServiceResult::BadRequest
//     }

//     pub fn internal_error(message: String) -> Self {
//         error!(message);
//         WebServiceResult::InternalError
//     }
// }

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EntityIdentifier {
    pub id: String,
}

// impl<T> From<WebServiceResult<T>> for Result<T, StatusCode> {
//     fn from(value: WebServiceResult<T>) -> Self {
//         match value {
//             WebServiceResult::Success(x) => Ok(x),
//             WebServiceResult::BadRequest => Err(StatusCode::BAD_REQUEST),
//             WebServiceResult::InternalError => Err(StatusCode::INTERNAL_SERVER_ERROR),
//         }
//     }
// }

struct ScadaFoundryResult<T> {
    pub result: Result<T, ScadaFoundryError>,
}

impl<T> ScadaFoundryResult<T> {
    fn new(result: Result<T, ScadaFoundryError>) -> Self {
        Self { result }
    }
}

impl<T> From<ScadaFoundryResult<T>> for Result<T, StatusCode> {
    fn from(value: ScadaFoundryResult<T>) -> Self {
        match value.result {
            Ok(x) => Ok(x),
            Err(ScadaFoundryError::ApplicationError(e)) => {
                warn!("Failed to process request: {}", e);
                Err(StatusCode::BAD_REQUEST)
            }
        }
    }
}

impl<T> From<ScadaFoundryResult<T>> for Result<Json<T>, StatusCode> {
    fn from(value: ScadaFoundryResult<T>) -> Self {
        match value.result {
            Ok(x) => Ok(Json(x)),
            Err(ScadaFoundryError::ApplicationError(e)) => {
                warn!("Failed to process request: {}", e);
                Err(StatusCode::BAD_REQUEST)
            }
        }
    }
}

async fn fetch_acse_listeners(State(context): State<ScadaFoundrySystem>) -> Result<Json<Vec<AcseListenerOperationalReport>>, StatusCode> {
    Ok(Json(context.list_acse_listeners().await))
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AcseListenerRequest {
    pub name: String,
    pub host: String,
    pub port: u16,
}

async fn create_acse_listener(State(context): State<ScadaFoundrySystem>, Json(payload): Json<AcseListenerRequest>) -> Result<Json<AcseListenerOperationalReport>, StatusCode> {
    let listener: AcseListenerRequest = match payload.try_into() {
        Ok(x) => x,
        Err(_) => return Err(StatusCode::BAD_REQUEST),
    };
    ScadaFoundryResult::new(context.create_acse_listener(listener.name, listener.host, listener.port).await).into()
}

async fn update_acse_listener(State(context): State<ScadaFoundrySystem>, Json(payload): Json<AcseListener>) -> Result<Json<AcseListenerOperationalReport>, StatusCode> {
    let listener: AcseListener = match payload.try_into() {
        Ok(x) => x,
        Err(_) => return Err(StatusCode::BAD_REQUEST),
    };
    ScadaFoundryResult::new(context.update_acse_listener(listener.id, listener.name, listener.host, listener.port).await).into()
}

async fn delete_acse_listener(State(context): State<ScadaFoundrySystem>, Json(payload): Json<EntityIdentifier>) -> Result<(), StatusCode> {
    let listener: EntityIdentifier = match payload.try_into() {
        Ok(x) => x,
        Err(_) => return Err(StatusCode::BAD_REQUEST),
    };
    ScadaFoundryResult::new(context.delete_acse_listener(listener.id).await).into()
}

// async fn fetch_iccp_associations(State(context): State<WebAppContext>) -> (StatusCode, Json<Vec<IccpServerAssociationOperationalReport>>) {
//     let a = context.iccp_subsystem.read().await.list_server_associations().await;
//     error!("GAZ {:?}", a);

//     (StatusCode::OK, Json(context.iccp_subsystem.read().await.list_server_associations().await))
// }

// async fn create_iccp_association(State(state): State<WebAppContext>, Json(payload): Json<IccpAssociation<IccpAssociationConfigurationSource>>) -> Result<Json<String>, StatusCode> {
//     let association: IccpAssociation<_> = match payload.try_into() {
//         Ok(association) => association,
//         Err(_) => return WebServiceResult::internal_error("An error occurred that should not be possible.".into()).into(),
//     };
//     return try_create_iccp_association(state, association).await.into();
// }

// async fn try_create_iccp_association(state: WebAppContext, mut association: IccpAssociation<IccpAssociationConfigurationSource>) -> WebServiceResult<Json<String>> {
//     let mut config = state.config.write().await;
//     if let Some(_) = config.iccp.associations.iter().find(|x| x.name == association.name) {
//         return WebServiceResult::bad_reqeust("An association with the given name already exists".into());
//     }

//     let id = loop {
//         let id = Uuid::new_v4().to_string();
//         if let None = config.iccp.associations.iter().find(|x| x.id == id) {
//             break id;
//         }
//     };
//     association.id = id.clone();
//     config.iccp.associations.push(association.clone());

//     if let Err(e) = config.save().await {
//         error!("{e}");
//         return WebServiceResult::internal_error("Failed to store association".into());
//     };
//     drop(config);

//     match &association.source {
//         Calling { host, port } => todo!(),
//         Called { listener_id: Some(x) } => {
//             let acse_id = x.to_owned();
//             let subsystem_name = "iccp".to_owned();
//             let association_id = association.id.to_owned();
//             let association_name = association.name.to_owned();
//             let called = association.local_data_center_parameters.clone();
//             let calling = association.remote_data_center_parameters.clone();

//             let (association_sender, association_receiver) = unbounded_channel();
//             match state.acse_subsystem.write().await.register(acse_id.clone(), AcseListenerRegistration { id: association_id, name: association_name, subsystem_name, listener: association_sender, called, calling }).await {
//                 Some(acse_name) => {
//                     let mut operational_association: IccpOperationalAssociation = (&association).into();
//                     operational_association.source = IccpAssociationOperationalSource::Called { listener_id: Some(acse_id.clone()), listener_name: Some(acse_name.clone()) };
//                     state.iccp_subsystem.write().await.create_association(operational_association, Some(association_receiver)).await
//                 }
//                 None => {
//                     let mut operational_association: IccpOperationalAssociation = (&association).into();
//                     operational_association.source = IccpAssociationOperationalSource::Called { listener_id: Some(acse_id.clone()), listener_name: None };
//                     state.iccp_subsystem.write().await.create_association(operational_association, None).await
//                 }
//             };
//         }
//         Called { listener_id: None } => {
//             // TODO Add to config
//         }
//     };
//     WebServiceResult::success(Json(id))
// }

// // async fn fetch_iccp_data_points(State(context): State<WebAppContext>) -> (StatusCode, Json<Vec<IccpDataPointValue>>) {
// //     (StatusCode::OK, Json(context.iccp_subsystem.read().await.list_data_points().await))
// // }

// #[derive(Clone, Serialize, Deserialize)]
// #[serde(rename_all = "camelCase")]
// pub struct WebServiceIccpDataPointSpecification {
//     pub association_id: String,
//     pub data_point_name: String,
//     pub data_point_type: String,
//     pub data_point_domain: Option<String>,
// }

async fn ws_handler(ws: WebSocketUpgrade, user_agent: Option<TypedHeader<headers::UserAgent>>, ConnectInfo(addr): ConnectInfo<SocketAddr>, State(context): State<ScadaFoundrySystem>) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_socket(socket, context))
}

#[derive(Clone, Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct AcseListenerReportMessage {
    pub kind: String,
    pub data: AcseListenerOperationalReport,
}

#[derive(Clone, Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct IccpAssociationStateMessage {
    pub kind: String,
    pub data: IccpAssociationOperationalReport,
}

async fn handle_socket(mut socket: WebSocket, context: ScadaFoundrySystem) {
    let (listener_sender, mut listener_receiver) = unbounded_channel();
    // if let Err(_) = context.stream_queue_sender.send(listener_sender) {
    //     warn!("Cannot subscribe to websocket listener as it has already been closed.");
    //     return;
    // }

    loop {
        tokio::select! {
            _ = socket.recv() => match socket.recv().await {
                Some(Ok(message)) => {
                    warn!("{message:?}");
                },
                Some(Err(e)) => {
                    error!("Failed to read from websocket: {e}");
                    return;
                },
                None => return,
            },
            message = listener_receiver.recv() => match message {
                Some(event) => {
                    match event {
                        AcseListenerReport(acse_connector_status) => {
                            let data = AcseListenerReportMessage {
                                kind: "AcseListenerReportMessage".into(),
                                data: acse_connector_status,
                            };
                            socket.send(Message::Text(serde_json::to_string_pretty(&data).unwrap().into())).await.unwrap()
                        },

                        // IccpDataPointUpdate(_iccp_data_point_value) => (),
                        ScadaFoundryEvent::IccpServerAssociationReport(iccp_assocaition_operational_report) => {
                            let data = IccpAssociationStateMessage {
                                kind: "IccpAssociationStateMessage".into(),
                                data: iccp_assocaition_operational_report,
                            };
                            socket.send(Message::Text(serde_json::to_string_pretty(&data).unwrap().into())).await.unwrap()
                        },
                    }
                },
                None => return,
            }
        }
    }
}
