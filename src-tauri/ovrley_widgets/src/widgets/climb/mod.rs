//! Climbs of an activity: their detection, and the widget showing the climb being ridden.
pub mod detect;
pub mod format;
pub mod interaction;
pub mod layout;
pub mod preview;
pub mod track;
pub mod validation;

#[cfg(test)]
mod tests;

/// Resolution of the ridden share in the frame key.
const PROGRESS_TICKS: u32 = 1000;
/// Gap between header, profile and values relative to the value font size.
const GAP_RATIO: f32 = 0.3;
/// Position marker radius relative to the value font size; the profile line is half as thick.
const MARKER_RADIUS_RATIO: f32 = 0.2;
/// The area under the profile line is this share as opaque as the line.
const AREA_OPACITY: f32 = 0.6;
const VALUE_SEPARATOR: &str = "  ·  ";
