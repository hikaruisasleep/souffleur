//! Discoverable schema metadata for the Control-Surface API (used by MCP adapters and tools).

use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::protocol::PROTOCOL_VERSION;

/// Classification of a control-surface operation.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OperationKind {
    Command,
    Query,
    Event,
}

/// Schema entry describing one command, query, or event.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OperationSchema {
    pub name: String,
    pub kind: OperationKind,
    pub description: String,
    pub payload_schema: serde_json::Value,
}

/// Complete catalog of Control-Surface operations and their JSON payload schemas.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SchemaCatalog {
    pub protocol_version: u32,
    pub operations: Vec<OperationSchema>,
}

/// Builds the discoverable [`SchemaCatalog`] for the current protocol version.
pub fn build_schema_catalog() -> SchemaCatalog {
    let operations = vec![
        op(
            "ping",
            OperationKind::Command,
            "Verify control-surface responsiveness and emit a pong event.",
            json!({"type": "null"}),
        ),
        op(
            "next_slide",
            OperationKind::Command,
            "Advance to the next slide index.",
            json!({"type": "null"}),
        ),
        op(
            "previous_slide",
            OperationKind::Command,
            "Step back to the previous slide index.",
            json!({"type": "null"}),
        ),
        op(
            "jump_to_slide",
            OperationKind::Command,
            "Jump directly to a zero-based slide index.",
            json!({
                "type": "object",
                "required": ["slide_index"],
                "properties": { "slide_index": { "type": "integer", "minimum": 0 } }
            }),
        ),
        op(
            "jump_to_group",
            OperationKind::Command,
            "Jump to a named slide group by UUID.",
            json!({
                "type": "object",
                "required": ["group_id"],
                "properties": { "group_id": { "type": "string", "format": "uuid" } }
            }),
        ),
        op(
            "clear_layer",
            OperationKind::Command,
            "Clear an independent compositor or audio layer.",
            json!({
                "type": "object",
                "required": ["layer"],
                "properties": { "layer": { "type": "string", "enum": ["background", "slide", "overlays", "audio"] } }
            }),
        ),
        op(
            "clear_all",
            OperationKind::Command,
            "Clear all active presentation layers and audio.",
            json!({"type": "null"}),
        ),
        op(
            "set_output_lock",
            OperationKind::Command,
            "Enable or disable Output Lock (Live Prepare).",
            json!({
                "type": "object",
                "required": ["locked"],
                "properties": { "locked": { "type": "boolean" } }
            }),
        ),
        op(
            "send_stage_message",
            OperationKind::Command,
            "Display an operator alert message on stage confidence displays.",
            json!({
                "type": "object",
                "required": ["text", "flash"],
                "properties": {
                    "text": { "type": "string" },
                    "flash": { "type": "boolean" }
                }
            }),
        ),
        op(
            "clear_stage_message",
            OperationKind::Command,
            "Clear the active stage confidence message.",
            json!({"type": "null"}),
        ),
        op(
            "set_locale",
            OperationKind::Command,
            "Switch active UI/output locale by registered locale code.",
            json!({
                "type": "object",
                "required": ["locale_code"],
                "properties": { "locale_code": { "type": "string" } }
            }),
        ),
        op(
            "undo",
            OperationKind::Command,
            "Undo the most recent domain edit.",
            json!({"type": "null"}),
        ),
        op(
            "redo",
            OperationKind::Command,
            "Redo the most recently undone domain edit.",
            json!({"type": "null"}),
        ),
        op(
            "create_folder",
            OperationKind::Command,
            "Create a hierarchical folder for organizing projects.",
            json!({"type": "object", "required": ["name"], "properties": {"name": {"type": "string"}, "parent_id": {"type": ["string", "null"]}}}),
        ),
        op(
            "create_project",
            OperationKind::Command,
            "Create an ordered service playlist project.",
            json!({"type": "object", "required": ["name"], "properties": {"name": {"type": "string"}, "folder_id": {"type": ["string", "null"]}}}),
        ),
        op(
            "add_project_item",
            OperationKind::Command,
            "Append a Show, Media, Audio, Overlay, PDF, or Section item to a project.",
            json!({"type": "object", "required": ["project_id", "item"]}),
        ),
        op(
            "create_show",
            OperationKind::Command,
            "Create a new presentation show.",
            json!({"type": "object", "required": ["title", "category"]}),
        ),
        op(
            "activate_show",
            OperationKind::Command,
            "Select a show (and optional layout override) for live presentation.",
            json!({"type": "object", "required": ["show_id"]}),
        ),
        op(
            "import_plain_text_lyrics",
            OperationKind::Command,
            "Import plain-text lyrics into a Show with automatic section/group detection.",
            json!({"type": "object", "required": ["title", "category", "text"]}),
        ),
        op(
            "add_slide",
            OperationKind::Command,
            "Append a new slide with text to a slide group in a Show.",
            json!({"type": "object", "required": ["show_id", "group_id", "text"]}),
        ),
        op(
            "insert_slide",
            OperationKind::Command,
            "Insert a full slide after an optional slide ID within a Show group.",
            json!({"type": "object", "required": ["show_id", "group_id", "slide"]}),
        ),
        op(
            "insert_slides",
            OperationKind::Command,
            "Insert multiple full slides in order after an optional slide ID within a Show group.",
            json!({"type": "object", "required": ["show_id", "group_id", "slides"]}),
        ),
        op(
            "remove_slide",
            OperationKind::Command,
            "Remove a slide from a Show group (removing the group if it was the only slide and other groups remain).",
            json!({"type": "object", "required": ["show_id", "group_id", "slide_id"]}),
        ),
        op(
            "remove_slides",
            OperationKind::Command,
            "Atomically remove multiple slides from a Show while keeping at least one slide remaining.",
            json!({"type": "object", "required": ["show_id", "targets"]}),
        ),
        op(
            "add_slide_group",
            OperationKind::Command,
            "Add a new slide group to a Show and append it to the active layout.",
            json!({"type": "object", "required": ["show_id", "name", "color", "initial_text"]}),
        ),
        op(
            "set_group_shortcut",
            OperationKind::Command,
            "Assign or clear a keyboard jump shortcut on a Show slide group.",
            json!({"type": "object", "required": ["show_id", "group_id"]}),
        ),
        op(
            "set_slide_hotkey",
            OperationKind::Command,
            "Assign or clear a per-slide keyboard jump hotkey in a Show.",
            json!({"type": "object", "required": ["show_id", "group_id", "slide_id"]}),
        ),
        op(
            "set_slide_group",
            OperationKind::Command,
            "Set a slide as a group leader so it and all following ungrouped slides share the group.",
            json!({"type": "object", "required": ["show_id", "group_id", "slide_id", "name", "color"]}),
        ),
        op(
            "clear_slide_group",
            OperationKind::Command,
            "Clear a group leader so it and its following ungrouped slides inherit the prior group or become ungrouped.",
            json!({"type": "object", "required": ["show_id", "group_id", "slide_id"]}),
        ),
        op(
            "unlink_group_occurrence",
            OperationKind::Command,
            "Unlink a repeated group occurrence into an independent SlideGroup named Group n+1.",
            json!({"type": "object", "required": ["show_id", "occurrence_index"]}),
        ),
        op(
            "import_text_file",
            OperationKind::Command,
            "Import a UTF-8 plain-text lyrics file into a new Show.",
            json!({"type": "object", "required": ["path", "title", "category"]}),
        ),
        op(
            "import_pdf_show",
            OperationKind::Command,
            "Import a PDF file into a new Show with one slide per page.",
            json!({"type": "object", "required": ["path", "title"]}),
        ),
        op(
            "load_media",
            OperationKind::Command,
            "Load video or image media onto Background or Slide layer and start playback.",
            json!({"type": "object", "required": ["layer", "path", "is_video", "duration_ms", "loop_playback"]}),
        ),
        op(
            "set_media_playback",
            OperationKind::Command,
            "Play or pause live media on Background or Slide layer.",
            json!({"type": "object", "required": ["layer", "playing"]}),
        ),
        op(
            "scrub_media",
            OperationKind::Command,
            "Scrub live media position in milliseconds.",
            json!({"type": "object", "required": ["layer", "position_ms"]}),
        ),
        op(
            "play_audio_playlist",
            OperationKind::Command,
            "Start a sequential or looping AudioPlaylist.",
            json!({"type": "object", "required": ["playlist", "start_index"]}),
        ),
        op(
            "stop_audio",
            OperationKind::Command,
            "Stop audio playback with a smooth fade-out duration in milliseconds.",
            json!({"type": "object", "required": ["fade_ms"]}),
        ),
        op(
            "get_playback_state",
            OperationKind::Query,
            "Retrieve live Background/Slide media transport and audio playlist playback state.",
            json!({"type": "null"}),
        ),
        op(
            "compose_output_frame",
            OperationKind::Query,
            "Compose a live 3-layer frame for an OutputConfig at the current monotonic instant.",
            json!({"type": "object", "required": ["output"]}),
        ),
        op(
            "get_stage_snapshot",
            OperationKind::Query,
            "Retrieve live stage confidence state (current/next slide, notes, countdown timer, message).",
            json!({"type": "null"}),
        ),
        op(
            "create_backup",
            OperationKind::Command,
            "Create a manual atomic local backup of the current portable document.",
            json!({"type": "object", "required": ["label"]}),
        ),
        op(
            "restore_backup",
            OperationKind::Command,
            "Restore a local backup by filename and persist atomically.",
            json!({"type": "object", "required": ["filename"]}),
        ),
        op(
            "trigger_overlay",
            OperationKind::Command,
            "Activate an overlay on the Overlays layer.",
            json!({"type": "object", "required": ["overlay_id"]}),
        ),
        op(
            "set_overlay_locked",
            OperationKind::Command,
            "Lock or unlock an overlay so it survives Clear Overlays.",
            json!({"type": "object", "required": ["overlay_id", "locked"]}),
        ),
        op(
            "list_projects",
            OperationKind::Query,
            "List all projects in the portable domain document.",
            json!({"type": "null"}),
        ),
        op(
            "list_shows",
            OperationKind::Query,
            "List show summaries, optionally filtered by a search string.",
            json!({"type": "object", "properties": {"search": {"type": ["string", "null"]}}}),
        ),
        op(
            "get_show",
            OperationKind::Query,
            "Retrieve a full Show by UUID.",
            json!({"type": "object", "required": ["show_id"]}),
        ),
        op(
            "get_history_state",
            OperationKind::Query,
            "Retrieve current undo/redo stack availability.",
            json!({"type": "null"}),
        ),
        op(
            "get_played_items",
            OperationKind::Query,
            "Retrieve project item IDs presented in the current session.",
            json!({"type": "null"}),
        ),
        op(
            "get_status",
            OperationKind::Query,
            "Return runtime protocol version, uptime, locale, lock state, and event count.",
            json!({"type": "null"}),
        ),
        op(
            "get_live_state",
            OperationKind::Query,
            "Return current live slide index, layer states, output lock, and stage message.",
            json!({"type": "null"}),
        ),
        op(
            "get_schema_catalog",
            OperationKind::Query,
            "Return the discoverable schema catalog for all Control-Surface operations.",
            json!({"type": "null"}),
        ),
        op(
            "get_locale_info",
            OperationKind::Query,
            "Return active locale, text direction, and available locale metadata.",
            json!({"type": "null"}),
        ),
        op(
            "pong",
            OperationKind::Event,
            "Emitted in response to a ping command.",
            json!({"type": "null"}),
        ),
        op(
            "slide_changed",
            OperationKind::Event,
            "Emitted when the active slide index changes.",
            json!({
                "type": "object",
                "required": ["slide_index"],
                "properties": { "slide_index": { "type": "integer", "minimum": 0 } }
            }),
        ),
        op(
            "layer_cleared",
            OperationKind::Event,
            "Emitted when an independent layer is cleared.",
            json!({
                "type": "object",
                "required": ["layer"],
                "properties": { "layer": { "type": "string", "enum": ["background", "slide", "overlays", "audio"] } }
            }),
        ),
        op(
            "all_layers_cleared",
            OperationKind::Event,
            "Emitted when Clear All completes.",
            json!({"type": "null"}),
        ),
        op(
            "output_lock_changed",
            OperationKind::Event,
            "Emitted when Output Lock toggles.",
            json!({
                "type": "object",
                "required": ["locked"],
                "properties": { "locked": { "type": "boolean" } }
            }),
        ),
        op(
            "stage_message_changed",
            OperationKind::Event,
            "Emitted when a stage message is sent or cleared.",
            json!({
                "type": "object",
                "required": ["message"],
                "properties": { "message": { "type": ["object", "null"] } }
            }),
        ),
        op(
            "locale_changed",
            OperationKind::Event,
            "Emitted when the active locale changes.",
            json!({
                "type": "object",
                "required": ["locale_code", "direction"],
                "properties": {
                    "locale_code": { "type": "string" },
                    "direction": { "type": "string", "enum": ["ltr", "rtl"] }
                }
            }),
        ),
    ];

    SchemaCatalog {
        protocol_version: PROTOCOL_VERSION,
        operations,
    }
}

fn op(
    name: &str,
    kind: OperationKind,
    description: &str,
    payload_schema: serde_json::Value,
) -> OperationSchema {
    OperationSchema {
        name: name.to_string(),
        kind,
        description: description.to_string(),
        payload_schema,
    }
}
