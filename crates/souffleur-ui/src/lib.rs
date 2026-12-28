//! `egui` operator workspaces and live output windows bound exclusively to
//! [`souffleur_control::ControlSurface`].

pub mod app;
pub mod canvas;
pub mod drawer;
pub mod shortcuts;
pub mod workspaces;
pub mod ws_edit;
pub mod ws_reflow;
pub mod ws_settings;
pub mod ws_show;
pub mod ws_stage;

pub use app::OperatorApp;
