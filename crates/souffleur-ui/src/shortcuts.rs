//! Keyboard navigation and IME-safe shortcut routing.

use souffleur_control::{Command, LayerKind};
use souffleur_core::ids::GroupId;

/// Guards preventing live presentation shortcuts from firing while typing or composing IME text.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct InputGuardState {
    pub text_input_focused: bool,
    pub ime_composing: bool,
    pub modal_open: bool,
}

impl InputGuardState {
    pub const fn blocks_live_shortcuts(self) -> bool {
        self.text_input_focused || self.ime_composing || self.modal_open
    }
}

/// Normalized keyboard shortcut keys handled by [`KeyboardRouter`].
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum ShortcutKey {
    ArrowRight,
    ArrowLeft,
    Space,
    Escape,
    F1,
    F2,
    F3,
    F4,
    GroupChar(char),
    CtrlK,
    CtrlZ,
    CtrlY,
}

/// Action produced by routing a keyboard shortcut.
#[derive(Clone, Debug, PartialEq)]
pub enum ShortcutAction {
    Execute(Box<Command>),
    ToggleQuickSearch,
}

/// Routes keyboard shortcuts to [`Command`]s while respecting text-input and IME guards.
pub struct KeyboardRouter;

impl KeyboardRouter {
    /// Resolves `key` into a [`ShortcutAction`], returning `None` when suppressed by `guard`.
    pub fn route(
        key: ShortcutKey,
        guard: InputGuardState,
        group_shortcuts: &[(char, GroupId)],
    ) -> Option<ShortcutAction> {
        if matches!(key, ShortcutKey::CtrlK) {
            return Some(ShortcutAction::ToggleQuickSearch);
        }

        if guard.blocks_live_shortcuts() {
            return None;
        }

        match key {
            ShortcutKey::ArrowRight | ShortcutKey::Space => {
                Some(ShortcutAction::Execute(Box::new(Command::NextSlide)))
            }
            ShortcutKey::ArrowLeft => {
                Some(ShortcutAction::Execute(Box::new(Command::PreviousSlide)))
            }
            ShortcutKey::Escape => Some(ShortcutAction::Execute(Box::new(Command::ClearAll))),
            ShortcutKey::F1 => Some(ShortcutAction::Execute(Box::new(Command::ClearLayer {
                layer: LayerKind::Background,
            }))),
            ShortcutKey::F2 => Some(ShortcutAction::Execute(Box::new(Command::ClearLayer {
                layer: LayerKind::Slide,
            }))),
            ShortcutKey::F3 => Some(ShortcutAction::Execute(Box::new(Command::ClearLayer {
                layer: LayerKind::Overlays,
            }))),
            ShortcutKey::F4 => Some(ShortcutAction::Execute(Box::new(Command::ClearLayer {
                layer: LayerKind::Audio,
            }))),
            ShortcutKey::GroupChar(ch) => {
                let target = ch.to_ascii_uppercase();
                group_shortcuts
                    .iter()
                    .find(|(sc, _)| sc.to_ascii_uppercase() == target)
                    .map(|(_, gid)| {
                        ShortcutAction::Execute(Box::new(Command::JumpToGroup { group_id: *gid }))
                    })
            }
            ShortcutKey::CtrlZ => Some(ShortcutAction::Execute(Box::new(Command::Undo))),
            ShortcutKey::CtrlY => Some(ShortcutAction::Execute(Box::new(Command::Redo))),
            ShortcutKey::CtrlK => Some(ShortcutAction::ToggleQuickSearch),
        }
    }
}
