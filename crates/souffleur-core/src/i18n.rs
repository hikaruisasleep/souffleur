//! Localization (`i18n`) dictionary loader with default-locale fallback and RTL layout primitives.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Text and layout flow direction.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TextDirection {
    #[default]
    Ltr,
    Rtl,
}

/// Logical horizontal alignment independent of text direction.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LogicalAlignment {
    #[default]
    Start,
    Center,
    End,
}

/// Physical horizontal alignment resolved for a specific [`TextDirection`].
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PhysicalAlignment {
    Left,
    Center,
    Right,
}

impl LogicalAlignment {
    /// Resolves logical alignment into physical left/center/right alignment.
    pub const fn resolve(self, direction: TextDirection) -> PhysicalAlignment {
        match (self, direction) {
            (Self::Start, TextDirection::Ltr) | (Self::End, TextDirection::Rtl) => {
                PhysicalAlignment::Left
            }
            (Self::Center, _) => PhysicalAlignment::Center,
            (Self::End, TextDirection::Ltr) | (Self::Start, TextDirection::Rtl) => {
                PhysicalAlignment::Right
            }
        }
    }
}

/// Logical padding/margin insets independent of LTR/RTL flow.
#[derive(Copy, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct LogicalInsets {
    pub start: f32,
    pub end: f32,
    pub top: f32,
    pub bottom: f32,
}

impl LogicalInsets {
    /// Resolves `(start, end)` into `(left, right)` physical insets.
    pub const fn resolve_horizontal(self, direction: TextDirection) -> (f32, f32) {
        match direction {
            TextDirection::Ltr => (self.start, self.end),
            TextDirection::Rtl => (self.end, self.start),
        }
    }
}

/// Metadata describing a locale dictionary.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LocaleMetadata {
    pub code: String,
    pub name: String,
    #[serde(default)]
    pub direction: TextDirection,
}

/// Errors produced when validating or switching locale dictionaries.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum I18nError {
    #[error("invalid locale JSON: {0}")]
    InvalidJson(String),
    #[error("locale metadata code must not be empty")]
    EmptyLocaleCode,
    #[error("locale not registered: {0}")]
    UnknownLocale(String),
}

/// A parsed locale dictionary mapping translation keys to localized strings.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LocaleDictionary {
    pub metadata: LocaleMetadata,
    pub strings: BTreeMap<String, String>,
}

impl LocaleDictionary {
    /// Parses and validates an untrusted JSON locale dictionary without panicking.
    pub fn from_json(raw: &str) -> Result<Self, I18nError> {
        let dict: Self =
            serde_json::from_str(raw).map_err(|err| I18nError::InvalidJson(err.to_string()))?;
        if dict.metadata.code.trim().is_empty() {
            return Err(I18nError::EmptyLocaleCode);
        }
        Ok(dict)
    }
}

/// Localization registry with an embedded `en-US` default fallback.
#[derive(Clone, Debug)]
pub struct Localization {
    default_locale: LocaleDictionary,
    active_code: String,
    loaded: BTreeMap<String, LocaleDictionary>,
}

impl Localization {
    /// Creates a localization registry seeded with the built-in `en-US` dictionary.
    pub fn with_default_en_us() -> Self {
        let default_locale = default_en_us_dictionary();
        let mut loaded = BTreeMap::new();
        loaded.insert(default_locale.metadata.code.clone(), default_locale.clone());
        Self {
            active_code: default_locale.metadata.code.clone(),
            default_locale,
            loaded,
        }
    }

    /// Registers or replaces a locale dictionary by its `metadata.code`.
    pub fn register_locale(&mut self, dict: LocaleDictionary) {
        self.loaded.insert(dict.metadata.code.clone(), dict);
    }

    /// Switches the active locale to a registered `code`.
    pub fn set_active_locale(&mut self, code: &str) -> Result<(), I18nError> {
        if !self.loaded.contains_key(code) {
            return Err(I18nError::UnknownLocale(code.to_string()));
        }
        self.active_code = code.to_string();
        Ok(())
    }

    /// Returns the active locale code.
    pub fn active_code(&self) -> &str {
        &self.active_code
    }

    /// Returns the text direction of the active locale (falling back to `en-US`).
    pub fn active_direction(&self) -> TextDirection {
        self.loaded
            .get(&self.active_code)
            .map(|d| d.metadata.direction)
            .unwrap_or(self.default_locale.metadata.direction)
    }

    /// Returns metadata for all registered locales in sorted code order.
    pub fn available_locales(&self) -> Vec<LocaleMetadata> {
        self.loaded.values().map(|d| d.metadata.clone()).collect()
    }

    /// Looks up `key` in the active locale, falling back to `en-US`, then to `key` itself.
    pub fn t<'a>(&'a self, key: &'a str) -> &'a str {
        if let Some(active) = self.loaded.get(&self.active_code) {
            if let Some(value) = active.strings.get(key) {
                return value.as_str();
            }
        }
        self.default_locale
            .strings
            .get(key)
            .map(String::as_str)
            .unwrap_or(key)
    }

    /// Looks up `key` and substitutes `{name}` placeholders from `vars`.
    pub fn t_fmt(&self, key: &str, vars: &[(&str, &str)]) -> String {
        let mut out = self.t(key).to_string();
        for (name, value) in vars {
            let placeholder = format!("{{{name}}}");
            out = out.replace(&placeholder, value);
        }
        out
    }
}

impl Default for Localization {
    fn default() -> Self {
        Self::with_default_en_us()
    }
}

fn default_en_us_dictionary() -> LocaleDictionary {
    let mut strings = BTreeMap::new();
    for (k, v) in [
        ("app.title", "souffleur"),
        ("workspace.show", "Show"),
        ("workspace.edit", "Edit"),
        ("workspace.reflow", "Reflow"),
        ("workspace.stage", "Stage"),
        ("workspace.settings", "Settings"),
        ("layer.clear_all", "Clear All"),
        ("layer.clear_background", "Clear Background"),
        ("layer.clear_slide", "Clear Slide"),
        ("layer.clear_overlays", "Clear Overlays"),
        ("layer.clear_audio", "Clear Audio"),
        ("output.lock", "Output Lock"),
        ("output.unlock", "Unlock Outputs"),
        ("stage.message_sent", "Stage message sent: {text}"),
        ("error.not_found", "Requested item was not found."),
    ] {
        strings.insert(k.to_string(), v.to_string());
    }

    LocaleDictionary {
        metadata: LocaleMetadata {
            code: "en-US".to_string(),
            name: "English (US)".to_string(),
            direction: TextDirection::Ltr,
        },
        strings,
    }
}
