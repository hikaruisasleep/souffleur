//! Keyboard navigation, customizable keybindings, and IME-safe shortcut routing.

use souffleur_control::{Command, LayerKind};
use souffleur_core::ids::GroupId;
use souffleur_storage::layout::KeyBindingsConfig;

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

/// Converts an [`egui::Key`] into a portable config key name.
pub fn format_egui_key(key: egui::Key) -> Option<&'static str> {
    Some(match key {
        egui::Key::ArrowRight => "ArrowRight",
        egui::Key::ArrowLeft => "ArrowLeft",
        egui::Key::ArrowUp => "ArrowUp",
        egui::Key::ArrowDown => "ArrowDown",
        egui::Key::Space => "Space",
        egui::Key::Escape => "Escape",
        egui::Key::Enter => "Enter",
        egui::Key::Backspace => "Backspace",
        egui::Key::Delete => "Delete",
        egui::Key::PageUp => "PageUp",
        egui::Key::PageDown => "PageDown",
        egui::Key::Home => "Home",
        egui::Key::End => "End",
        egui::Key::Tab => "Tab",
        egui::Key::F1 => "F1",
        egui::Key::F2 => "F2",
        egui::Key::F3 => "F3",
        egui::Key::F4 => "F4",
        egui::Key::F5 => "F5",
        egui::Key::F6 => "F6",
        egui::Key::F7 => "F7",
        egui::Key::F8 => "F8",
        egui::Key::F9 => "F9",
        egui::Key::F10 => "F10",
        egui::Key::F11 => "F11",
        egui::Key::F12 => "F12",
        egui::Key::A => "A",
        egui::Key::B => "B",
        egui::Key::C => "C",
        egui::Key::D => "D",
        egui::Key::E => "E",
        egui::Key::F => "F",
        egui::Key::G => "G",
        egui::Key::H => "H",
        egui::Key::I => "I",
        egui::Key::J => "J",
        egui::Key::K => "K",
        egui::Key::L => "L",
        egui::Key::M => "M",
        egui::Key::N => "N",
        egui::Key::O => "O",
        egui::Key::P => "P",
        egui::Key::Q => "Q",
        egui::Key::R => "R",
        egui::Key::S => "S",
        egui::Key::T => "T",
        egui::Key::U => "U",
        egui::Key::V => "V",
        egui::Key::W => "W",
        egui::Key::X => "X",
        egui::Key::Y => "Y",
        egui::Key::Z => "Z",
        egui::Key::Num0 => "0",
        egui::Key::Num1 => "1",
        egui::Key::Num2 => "2",
        egui::Key::Num3 => "3",
        egui::Key::Num4 => "4",
        egui::Key::Num5 => "5",
        egui::Key::Num6 => "6",
        egui::Key::Num7 => "7",
        egui::Key::Num8 => "8",
        egui::Key::Num9 => "9",
        _ => return None,
    })
}

/// Resolves the effective jump key label for a group from global section bindings and per-group override.
pub fn resolve_group_jump_key(
    group_name: &str,
    group_shortcut: Option<char>,
    bindings: &KeyBindingsConfig,
) -> Option<String> {
    if let Some(ch) = group_shortcut {
        return Some(ch.to_ascii_uppercase().to_string());
    }
    let lower = group_name.trim().to_lowercase();
    for (prefix, key) in &bindings.section_jump_keys {
        if lower.starts_with(&prefix.to_lowercase()) && !key.trim().is_empty() {
            return Some(key.clone());
        }
    }
    None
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

    /// Resolves a key name using customizable [`KeyBindingsConfig`] and group jump bindings.
    pub fn route_with_bindings(
        key_name: &str,
        ctrl: bool,
        guard: InputGuardState,
        bindings: &KeyBindingsConfig,
        group_bindings: &[(String, GroupId)],
    ) -> Option<ShortcutAction> {
        Self::route_with_slide_hotkeys(key_name, ctrl, guard, bindings, &[], group_bindings)
    }

    /// Resolves a key name using customizable [`KeyBindingsConfig`], per-slide hotkeys,
    /// and group jump bindings.
    pub fn route_with_slide_hotkeys(
        key_name: &str,
        ctrl: bool,
        guard: InputGuardState,
        bindings: &KeyBindingsConfig,
        slide_hotkeys: &[(String, usize)],
        group_bindings: &[(String, GroupId)],
    ) -> Option<ShortcutAction> {
        if ctrl {
            if key_name.eq_ignore_ascii_case("K") {
                return Some(ShortcutAction::ToggleQuickSearch);
            }
            if guard.blocks_live_shortcuts() {
                return None;
            }
            if key_name.eq_ignore_ascii_case("Z") {
                return Some(ShortcutAction::Execute(Box::new(Command::Undo)));
            }
            if key_name.eq_ignore_ascii_case("Y") {
                return Some(ShortcutAction::Execute(Box::new(Command::Redo)));
            }
            return None;
        }

        if guard.blocks_live_shortcuts() {
            return None;
        }

        if key_name.eq_ignore_ascii_case(&bindings.next_slide)
            || key_name.eq_ignore_ascii_case(&bindings.next_slide_alt)
        {
            return Some(ShortcutAction::Execute(Box::new(Command::NextSlide)));
        }
        if key_name.eq_ignore_ascii_case(&bindings.previous_slide) {
            return Some(ShortcutAction::Execute(Box::new(Command::PreviousSlide)));
        }
        if key_name.eq_ignore_ascii_case(&bindings.clear_all) {
            return Some(ShortcutAction::Execute(Box::new(Command::ClearAll)));
        }
        if key_name.eq_ignore_ascii_case(&bindings.clear_background) {
            return Some(ShortcutAction::Execute(Box::new(Command::ClearLayer {
                layer: LayerKind::Background,
            })));
        }
        if key_name.eq_ignore_ascii_case(&bindings.clear_slide) {
            return Some(ShortcutAction::Execute(Box::new(Command::ClearLayer {
                layer: LayerKind::Slide,
            })));
        }
        if key_name.eq_ignore_ascii_case(&bindings.clear_overlays) {
            return Some(ShortcutAction::Execute(Box::new(Command::ClearLayer {
                layer: LayerKind::Overlays,
            })));
        }
        if key_name.eq_ignore_ascii_case(&bindings.clear_audio) {
            return Some(ShortcutAction::Execute(Box::new(Command::ClearLayer {
                layer: LayerKind::Audio,
            })));
        }

        if let Some((_, slide_index)) = slide_hotkeys
            .iter()
            .find(|(k, _)| !k.is_empty() && key_name.eq_ignore_ascii_case(k))
        {
            return Some(ShortcutAction::Execute(Box::new(Command::JumpToSlide {
                slide_index: *slide_index,
            })));
        }

        group_bindings
            .iter()
            .find(|(k, _)| !k.is_empty() && key_name.eq_ignore_ascii_case(k))
            .map(|(_, gid)| {
                ShortcutAction::Execute(Box::new(Command::JumpToGroup { group_id: *gid }))
            })
    }
}
