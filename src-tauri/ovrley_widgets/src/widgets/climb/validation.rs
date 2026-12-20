//! Climb widget validation.
use crate::error::{WidgetError, WidgetResult};
use crate::model::types::{DisplayType, MetricKind};
use crate::model::validation::{
    require_positive_f32, require_string, require_unit_opacity, rgba_from_hex,
};
use crate::widgets::elevation::{grade::GradeBand, validation::validate_grade_bands};
use crate::widgets::value::config::ValueConfig;

/// What the widget shows while no climb is being ridden.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BetweenClimbs {
    /// Nothing.
    Hide,
    /// The next climb: how far away it starts, its length, gain and grade.
    Next,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnitSystem {
    /// Kilometres or metres, and metres of height.
    Metric,
    /// Miles or feet, and feet of height.
    Imperial,
}

#[derive(Clone, Debug)]
pub struct ValidatedClimb {
    pub x: f32,
    pub y: f32,
    pub font_name: String,
    pub font_size: f32,
    pub color: [u8; 4],
    pub opacity: f32,
    pub label: String,
    pub next_label: String,
    pub label_font_name: String,
    pub label_font_size: f32,
    pub label_color: [u8; 4],
    pub between_climbs: BetweenClimbs,
    pub unit_system: UnitSystem,
    pub profile_width: f32,
    pub profile_height: f32,
    /// Opacity of the stretch still to ride, relative to the widget's.
    pub remaining_opacity: f32,
    pub grade_bands: Vec<GradeBand>,
}

pub fn validate_climb(value: ValueConfig, index: usize) -> WidgetResult<ValidatedClimb> {
    let p = |name: &str| format!("values[{index}].{name}");
    let invalid =
        |name: &str, message: &str| Err(WidgetError::Config(format!("{}: {message}", p(name))));
    if value.value != MetricKind::Climb {
        return invalid("value", "expected climb metric");
    }
    if value.display_type != DisplayType::Climb {
        return invalid("display_type", "climb widgets require display_type 'climb'");
    }
    let opacity = require_unit_opacity(value.opacity, &p("opacity"))?;
    let color = |field: Option<String>, name: &str| {
        rgba_from_hex(require_string(field, &p(name))?.as_str(), &p(name), opacity)
    };
    let between_climbs = match require_string(value.between_climbs, &p("between_climbs"))?.as_str()
    {
        "hide" => BetweenClimbs::Hide,
        "next" => BetweenClimbs::Next,
        _ => return invalid("between_climbs", "expected hide or next"),
    };
    let unit_system = match require_string(value.unit_system, &p("unit_system"))?.as_str() {
        "metric" => UnitSystem::Metric,
        "imperial" => UnitSystem::Imperial,
        _ => return invalid("unit_system", "expected metric or imperial"),
    };
    let grade_bands = value
        .grade_bands
        .ok_or_else(|| WidgetError::Config(format!("{}: required", p("grade_bands"))))?;
    Ok(ValidatedClimb {
        x: value.x,
        y: value.y,
        font_name: require_string(value.font, &p("font"))?,
        font_size: require_positive_f32(value.font_size, &p("font_size"))?,
        color: color(value.color, "color")?,
        opacity,
        label: require_string(value.label, &p("label"))?,
        next_label: require_string(value.next_label, &p("next_label"))?,
        label_font_name: require_string(value.label_font, &p("label_font"))?,
        label_font_size: require_positive_f32(value.label_font_size, &p("label_font_size"))?,
        label_color: color(value.label_color, "label_color")?,
        between_climbs,
        unit_system,
        profile_width: require_positive_f32(value.profile_width, &p("profile_width"))?,
        profile_height: require_positive_f32(value.profile_height, &p("profile_height"))?,
        remaining_opacity: require_unit_opacity(value.remaining_opacity, &p("remaining_opacity"))?,
        grade_bands: validate_grade_bands(&grade_bands, &p("grade_bands"))?,
    })
}
