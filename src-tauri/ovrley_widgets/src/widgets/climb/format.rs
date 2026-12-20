//! What the climb widget shows at one moment; equal content draws identical pixels.
use super::{
    detect::{climb_position, next_climb},
    track::ClimbTrack,
    validation::{BetweenClimbs, UnitSystem, ValidatedClimb},
    PROGRESS_TICKS,
};

#[derive(Clone, Debug, PartialEq)]
pub enum ClimbContent {
    Hidden,
    Shown(ClimbView),
}

#[derive(Clone, Debug, PartialEq)]
pub struct ClimbView {
    /// Index of the climb in the activity.
    pub index: usize,
    /// Whether the climb is being ridden, rather than lying ahead.
    pub riding: bool,
    /// Share of the climb ridden, in [`PROGRESS_TICKS`]; zero ahead of it.
    pub ticks: u32,
    /// Text after the label: "2/5" on a climb, the distance to it ahead of one.
    pub header: String,
    /// Distance, height gain and grade: what is left on a climb, the whole climb ahead of one.
    pub values: [String; 3],
}

pub fn climb_content(
    config: &ValidatedClimb,
    track: Option<&ClimbTrack>,
    second: f64,
) -> ClimbContent {
    let Some(track) = track else {
        return ClimbContent::Hidden;
    };
    let Some((distance, altitude)) = track.position_at(second) else {
        return ClimbContent::Hidden;
    };
    let units = config.unit_system;
    let count = track.climbs.len();
    if let Some(position) = climb_position(&track.climbs, distance, altitude) {
        return ClimbContent::Shown(ClimbView {
            index: position.index,
            riding: true,
            ticks: (position.progress / 100.0 * f64::from(PROGRESS_TICKS)).round() as u32,
            header: format!("{}/{count}", position.index + 1),
            values: [
                format_distance(position.distance_remaining, units),
                format_gain(position.ascent_remaining, units),
                format_grade(position.grade_remaining),
            ],
        });
    }
    match (config.between_climbs, next_climb(&track.climbs, distance)) {
        (BetweenClimbs::Next, Some(index)) => {
            let climb = &track.climbs[index];
            ClimbContent::Shown(ClimbView {
                index,
                riding: false,
                ticks: 0,
                header: format_distance(climb.start_distance - distance, units),
                values: [
                    format_distance(climb.length(), units),
                    format_gain(climb.gain(), units),
                    format_grade(climb.grade()),
                ],
            })
        }
        _ => ClimbContent::Hidden,
    }
}

const METRES_PER_MILE: f64 = 1609.344;
const FEET_PER_METRE: f64 = 3.280_84;

/// Metres to the nearest 10 below a kilometre, otherwise kilometres to one decimal; in
/// imperial units feet below a tenth of a mile, otherwise miles to one decimal.
pub fn format_distance(metres: f64, units: UnitSystem) -> String {
    match units {
        UnitSystem::Metric if metres < 1000.0 => format!("{} m", (metres / 10.0).round() * 10.0),
        UnitSystem::Metric => format!("{:.1} km", metres / 1000.0),
        UnitSystem::Imperial if metres < METRES_PER_MILE / 10.0 => {
            format!("{} ft", (metres * FEET_PER_METRE / 10.0).round() * 10.0)
        }
        UnitSystem::Imperial => format!("{:.1} mi", metres / METRES_PER_MILE),
    }
}

pub fn format_gain(metres: f64, units: UnitSystem) -> String {
    match units {
        UnitSystem::Metric => format!("+{} m", metres.round()),
        UnitSystem::Imperial => format!("+{} ft", (metres * FEET_PER_METRE).round()),
    }
}

pub fn format_grade(percent: f64) -> String {
    format!("{percent:.1}%")
}
