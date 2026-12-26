//! Native Windows desktop entry point for the souffleur operator UI.

use std::sync::Arc;

use souffleur_app::AppRuntime;
use souffleur_control::{Command, ControlSurface};
use souffleur_core::clock::SystemMonotonicClock;
use souffleur_ui::OperatorApp;

fn main() -> eframe::Result<()> {
    let clock = Arc::new(SystemMonotonicClock::new());
    let runtime = Arc::new(AppRuntime::new(clock));

    let _ = runtime.execute(Command::ImportPlainTextLyrics {
        title: "Welcome Show".to_string(),
        category: "Starter".to_string(),
        text: "[Verse 1]\nWelcome to souffleur\n\n[Chorus]\nOffline-first live presentation"
            .to_string(),
    });

    let options = eframe::NativeOptions::default();
    eframe::run_native(
        "souffleur",
        options,
        Box::new(move |_cc| Ok(Box::new(OperatorApp::new(runtime)))),
    )
}
