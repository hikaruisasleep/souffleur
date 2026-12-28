//! Typed, serializable Control-Surface API (`Command` / `Query` / `Event`) and
//! headless/local NDJSON transport seam shared by `egui` and MCP coworking workflows.

pub mod protocol;
pub mod schema;
pub mod surface;
pub mod transport;

pub use protocol::{
    Command, ControlError, Event, EventEnvelope, HistorySnapshot, LayerKind, LayerLiveState,
    LiveStateSnapshot, LocaleInfoSnapshot, PlaybackSnapshot, Query, QueryResponse,
    StageLiveSnapshot, StageMessageState, StatusSnapshot, StorageInfoSnapshot, PROTOCOL_VERSION,
};
pub use schema::{build_schema_catalog, OperationKind, OperationSchema, SchemaCatalog};
pub use surface::ControlSurface;
pub use transport::{
    LocalTransportDispatcher, TransportRequest, TransportRequestKind, TransportResponse,
    MAX_TRANSPORT_LINE_BYTES,
};
