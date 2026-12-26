//! Color, rectangle geometry, and crop primitives.

use serde::{Deserialize, Serialize};
use souffleur_core::invariant;

use crate::DomainError;

/// 8-bit RGBA color.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ColorRgba {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl ColorRgba {
    pub const WHITE: Self = Self {
        r: 255,
        g: 255,
        b: 255,
        a: 255,
    };
    pub const BLACK: Self = Self {
        r: 0,
        g: 0,
        b: 0,
        a: 255,
    };
    pub const TRANSPARENT: Self = Self {
        r: 0,
        g: 0,
        b: 0,
        a: 0,
    };

    /// Creates an RGBA color.
    pub const fn new(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    /// Parses `#RGB`, `#RGBA`, `#RRGGBB`, or `#RRGGBBAA` (leading `#` optional) without panicking.
    pub fn from_hex(raw: &str) -> Result<Self, DomainError> {
        let hex = raw.trim().strip_prefix('#').unwrap_or(raw.trim());
        let bytes = hex.as_bytes();
        let parse_byte = |hi: u8, lo: u8| -> Result<u8, DomainError> {
            let buf = [hi, lo];
            let s = std::str::from_utf8(&buf)
                .map_err(|_| DomainError::InvalidColorHex(raw.to_string()))?;
            u8::from_str_radix(s, 16).map_err(|_| DomainError::InvalidColorHex(raw.to_string()))
        };
        let expand_nibble = |n: u8| -> Result<u8, DomainError> { parse_byte(n, n) };

        match bytes.len() {
            3 => Ok(Self::new(
                expand_nibble(bytes[0])?,
                expand_nibble(bytes[1])?,
                expand_nibble(bytes[2])?,
                255,
            )),
            4 => Ok(Self::new(
                expand_nibble(bytes[0])?,
                expand_nibble(bytes[1])?,
                expand_nibble(bytes[2])?,
                expand_nibble(bytes[3])?,
            )),
            6 => Ok(Self::new(
                parse_byte(bytes[0], bytes[1])?,
                parse_byte(bytes[2], bytes[3])?,
                parse_byte(bytes[4], bytes[5])?,
                255,
            )),
            8 => Ok(Self::new(
                parse_byte(bytes[0], bytes[1])?,
                parse_byte(bytes[2], bytes[3])?,
                parse_byte(bytes[4], bytes[5])?,
                parse_byte(bytes[6], bytes[7])?,
            )),
            _ => Err(DomainError::InvalidColorHex(raw.to_string())),
        }
    }

    /// Formats the color as `#RRGGBBAA`.
    pub fn to_hex(self) -> String {
        format!("#{:02X}{:02X}{:02X}{:02X}", self.r, self.g, self.b, self.a)
    }
}

impl Default for ColorRgba {
    fn default() -> Self {
        Self::WHITE
    }
}

/// Axis-aligned rectangle in logical canvas coordinates.
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl Rect {
    /// Constructs a rectangle, enforcing non-negative width and height via [`invariant!`].
    pub fn new(x: f32, y: f32, mut width: f32, mut height: f32) -> Self {
        invariant!(
            width >= 0.0 && height >= 0.0,
            else {
                width = width.max(0.0);
                height = height.max(0.0);
            },
            "Rect dimensions must be non-negative: width={width}, height={height}"
        );
        Self {
            x,
            y,
            width,
            height,
        }
    }
}

impl Default for Rect {
    fn default() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            width: 1920.0,
            height: 1080.0,
        }
    }
}

/// Normalized `[0.0, 1.0]` crop insets for media items.
#[derive(Copy, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CropInsets {
    pub left: f32,
    pub right: f32,
    pub top: f32,
    pub bottom: f32,
}
