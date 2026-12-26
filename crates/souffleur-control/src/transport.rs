//! Headless/local NDJSON transport seam over [`crate::ControlSurface`].
//!
//! Designed for MCP server integration and real-runtime userspace harnesses.
//! All incoming lines are treated as untrusted input and validated without panicking.

use std::io::{self, BufRead, Write};

use serde::{Deserialize, Serialize};

use crate::protocol::{Command, ControlError, Query};
use crate::surface::ControlSurface;

/// Maximum accepted NDJSON request line size (1 MiB) to bound untrusted input memory.
pub const MAX_TRANSPORT_LINE_BYTES: usize = 1024 * 1024;

/// Envelope for a single local transport request.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TransportRequest {
    pub id: String,
    #[serde(flatten)]
    pub kind: TransportRequestKind,
}

/// Request payload variants supported by [`LocalTransportDispatcher`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "op", content = "body", rename_all = "snake_case")]
pub enum TransportRequestKind {
    Command(Command),
    Query(Query),
    PollEvents { after_seq: u64 },
}

/// Envelope for a single local transport response.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TransportResponse {
    pub id: String,
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<ControlError>,
}

impl TransportResponse {
    fn success(id: String, value: serde_json::Value) -> Self {
        Self {
            id,
            ok: true,
            result: Some(value),
            error: None,
        }
    }

    fn failure(id: String, error: ControlError) -> Self {
        Self {
            id,
            ok: false,
            result: None,
            error: Some(error),
        }
    }
}

/// Stateless NDJSON dispatcher that routes untrusted transport lines into a [`ControlSurface`].
pub struct LocalTransportDispatcher;

impl LocalTransportDispatcher {
    /// Parses one untrusted JSON line, dispatches it to `surface`, and returns a JSON response line.
    pub fn handle_line(surface: &dyn ControlSurface, line: &str) -> String {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            return serialize_response(TransportResponse::failure(
                String::new(),
                ControlError::InvalidRequest("empty transport request".to_string()),
            ));
        }
        if trimmed.len() > MAX_TRANSPORT_LINE_BYTES {
            return serialize_response(TransportResponse::failure(
                String::new(),
                ControlError::InvalidRequest(format!(
                    "request exceeds maximum size of {MAX_TRANSPORT_LINE_BYTES} bytes"
                )),
            ));
        }

        let req: TransportRequest = match serde_json::from_str(trimmed) {
            Ok(req) => req,
            Err(err) => {
                return serialize_response(TransportResponse::failure(
                    String::new(),
                    ControlError::InvalidRequest(format!("malformed transport JSON: {err}")),
                ));
            }
        };

        let id = req.id;
        let response = match req.kind {
            TransportRequestKind::Command(cmd) => match surface.execute(cmd) {
                Ok(events) => match serde_json::to_value(events) {
                    Ok(v) => TransportResponse::success(id, v),
                    Err(err) => TransportResponse::failure(
                        id,
                        ControlError::InternalFallback(format!(
                            "event serialization failed: {err}"
                        )),
                    ),
                },
                Err(err) => TransportResponse::failure(id, err),
            },
            TransportRequestKind::Query(q) => match surface.query(q) {
                Ok(res) => match serde_json::to_value(res) {
                    Ok(v) => TransportResponse::success(id, v),
                    Err(err) => TransportResponse::failure(
                        id,
                        ControlError::InternalFallback(format!(
                            "response serialization failed: {err}"
                        )),
                    ),
                },
                Err(err) => TransportResponse::failure(id, err),
            },
            TransportRequestKind::PollEvents { after_seq } => {
                let events = surface.poll_events(after_seq);
                match serde_json::to_value(events) {
                    Ok(v) => TransportResponse::success(id, v),
                    Err(err) => TransportResponse::failure(
                        id,
                        ControlError::InternalFallback(format!(
                            "event serialization failed: {err}"
                        )),
                    ),
                }
            }
        };

        serialize_response(response)
    }

    /// Processes an NDJSON input stream line by line and writes one JSON response per non-empty line.
    pub fn serve_ndjson<R: BufRead, W: Write>(
        surface: &dyn ControlSurface,
        mut reader: R,
        mut writer: W,
    ) -> io::Result<usize> {
        let mut line = String::new();
        let mut handled = 0usize;
        loop {
            line.clear();
            let bytes = reader.read_line(&mut line)?;
            if bytes == 0 {
                break;
            }
            if line.trim().is_empty() {
                continue;
            }
            let response = Self::handle_line(surface, &line);
            writer.write_all(response.as_bytes())?;
            writer.write_all(b"\n")?;
            handled += 1;
        }
        writer.flush()?;
        Ok(handled)
    }
}

fn serialize_response(resp: TransportResponse) -> String {
    serde_json::to_string(&resp).unwrap_or_else(|err| {
        format!(
            "{{\"id\":\"\",\"ok\":false,\"error\":{{\"kind\":\"internal_fallback\",\"message\":\"{}\"}}}}",
            err.to_string().replace('"', "'")
        )
    })
}
