//! Core trait implemented by the application runtime and consumed by both `egui` and MCP transports.

use crate::protocol::{Command, ControlError, EventEnvelope, Query, QueryResponse};

/// Unified command, query, and event interface for souffleur.
pub trait ControlSurface: Send + Sync {
    /// Executes a mutating command and returns the resulting sequenced events.
    fn execute(&self, command: Command) -> Result<Vec<EventEnvelope>, ControlError>;

    /// Executes a read-only state query.
    fn query(&self, query: Query) -> Result<QueryResponse, ControlError>;

    /// Returns all retained events with `seq > after_seq` in ascending sequence order.
    fn poll_events(&self, after_seq: u64) -> Vec<EventEnvelope>;
}
