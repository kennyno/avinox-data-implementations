//! Climbs found once in a finished activity's altitude profile, and where a distance falls in them.
//!
//! The profile is resampled every [`RESAMPLE_M`] metres and smoothed, then each climb runs from a
//! low point to the highest point reached before the road drops back by more than
//! [`DROP_TOLERANCE_M`] or [`DROP_TOLERANCE_SHARE`] of the height gained. Short dips and false
//! flats therefore stay inside one climb. Only climbs at least [`MIN_LENGTH_M`] long, gaining
//! [`MIN_GAIN_M`] at an average of [`MIN_GRADE_PERCENT`] count.
use serde::{Deserialize, Serialize};

/// Spacing of the resampled profile, in metres.
pub const RESAMPLE_M: f64 = 10.0;
/// Resampled points averaged around each point, about 90 m of road.
pub const SMOOTHING_POINTS: usize = 9;
/// Smallest drop below the high point, in metres, that ends a climb.
pub const DROP_TOLERANCE_M: f64 = 10.0;
/// Share of the height gained that the road may drop back before the climb ends.
pub const DROP_TOLERANCE_SHARE: f64 = 0.2;
/// Altitude, in metres, within which flat road at the foot or summit is left out of a climb.
pub const FLAT_TOLERANCE_M: f64 = 1.0;
/// Shortest climb, in metres.
pub const MIN_LENGTH_M: f64 = 500.0;
/// Smallest height gain of a climb, in metres.
pub const MIN_GAIN_M: f64 = 25.0;
/// Lowest average grade of a climb, in percent.
pub const MIN_GRADE_PERCENT: f64 = 3.0;

/// One climb, from its foot to its summit, in activity distance and smoothed altitude.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Climb {
    pub start_distance: f64,
    pub end_distance: f64,
    pub start_altitude: f64,
    pub end_altitude: f64,
}

impl Climb {
    pub fn length(&self) -> f64 {
        self.end_distance - self.start_distance
    }

    pub fn gain(&self) -> f64 {
        self.end_altitude - self.start_altitude
    }

    /// Average grade from foot to summit, in percent.
    pub fn grade(&self) -> f64 {
        self.gain() / self.length() * 100.0
    }
}

/// Where a point of the activity falls in the climb it is on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ClimbPosition {
    /// Index of the climb in the activity's climbs.
    pub index: usize,
    pub distance_remaining: f64,
    /// Height still to gain; never below zero.
    pub ascent_remaining: f64,
    /// Average grade from here to the summit, in percent.
    pub grade_remaining: f64,
    /// Share of the climb's length already ridden, in percent.
    pub progress: f64,
}

/// Finds the climbs of an activity. `distance` and `altitude` are aligned samples; samples
/// missing either value are skipped. Distance must not decrease.
pub fn detect_climbs(distance: &[Option<f64>], altitude: &[Option<f64>]) -> Vec<Climb> {
    let points: Vec<(f64, f64)> = distance
        .iter()
        .zip(altitude)
        .filter_map(|(d, a)| Some(((*d)?, (*a)?)))
        .collect();
    let Some(&(first, _)) = points.first() else {
        return Vec::new();
    };
    let profile = smooth(&resample(&points));
    let mut climbs = Vec::new();
    let mut from = 0;
    while from + 1 < profile.len() {
        let (low, high) = trim_flat_ends(&profile, climb_from(&profile, from));
        let climb = Climb {
            start_distance: first + low as f64 * RESAMPLE_M,
            end_distance: first + high as f64 * RESAMPLE_M,
            start_altitude: profile[low],
            end_altitude: profile[high],
        };
        if climb.length() >= MIN_LENGTH_M
            && climb.gain() >= MIN_GAIN_M
            && climb.grade() >= MIN_GRADE_PERCENT
        {
            climbs.push(climb);
        }
        from = high.max(from + 1);
    }
    climbs
}

/// The climb containing `distance`, with the foot included and the summit excluded.
pub fn climb_at(climbs: &[Climb], distance: f64) -> Option<usize> {
    climbs
        .iter()
        .position(|climb| climb.start_distance <= distance && distance < climb.end_distance)
}

/// The first climb whose foot lies ahead of `distance`.
pub fn next_climb(climbs: &[Climb], distance: f64) -> Option<usize> {
    climbs
        .iter()
        .position(|climb| climb.start_distance > distance)
}

/// Where a point at `distance` and `altitude` stands in its climb, if it is on one.
pub fn climb_position(climbs: &[Climb], distance: f64, altitude: f64) -> Option<ClimbPosition> {
    let index = climb_at(climbs, distance)?;
    let climb = &climbs[index];
    let distance_remaining = climb.end_distance - distance;
    let ascent_remaining = (climb.end_altitude - altitude).max(0.0);
    Some(ClimbPosition {
        index,
        distance_remaining,
        ascent_remaining,
        grade_remaining: ascent_remaining / distance_remaining * 100.0,
        progress: (distance - climb.start_distance) / climb.length() * 100.0,
    })
}

/// Lowest and highest index of the climb that starts looking at `from`.
fn climb_from(profile: &[f64], from: usize) -> (usize, usize) {
    let (mut low, mut high) = (from, from);
    for index in from + 1..profile.len() {
        let value = profile[index];
        if high == low && value < profile[low] {
            (low, high) = (index, index);
            continue;
        }
        if value > profile[high] {
            high = index;
        }
        let gain = profile[high] - profile[low];
        if profile[high] - value > DROP_TOLERANCE_M.max(DROP_TOLERANCE_SHARE * gain) {
            break;
        }
    }
    (low, high)
}

/// Moves the foot up to where the road starts rising and the summit back to where it stops,
/// so flat road before and after a climb does not dilute its grade.
fn trim_flat_ends(profile: &[f64], (low, high): (usize, usize)) -> (usize, usize) {
    let foot = (low..=high)
        .rev()
        .find(|&index| profile[index] <= profile[low] + FLAT_TOLERANCE_M)
        .unwrap_or(low);
    let summit = (foot..=high)
        .find(|&index| profile[index] >= profile[high] - FLAT_TOLERANCE_M)
        .unwrap_or(high);
    (foot, summit)
}

/// Altitude every [`RESAMPLE_M`] metres from the first point, linearly interpolated.
fn resample(points: &[(f64, f64)]) -> Vec<f64> {
    let (start, end) = (points[0].0, points[points.len() - 1].0);
    let count = ((end - start) / RESAMPLE_M).floor() as usize + 1;
    let mut next = 0;
    (0..count)
        .map(|step| {
            let at = start + step as f64 * RESAMPLE_M;
            while next + 1 < points.len() && points[next + 1].0 < at {
                next += 1;
            }
            let (d0, a0) = points[next];
            match points.get(next + 1) {
                Some(&(d1, a1)) if d1 > d0 && at > d0 => {
                    a0 + (a1 - a0) * ((at - d0) / (d1 - d0)).min(1.0)
                }
                _ => a0,
            }
        })
        .collect()
}

/// Centred moving average over [`SMOOTHING_POINTS`], narrower at the ends.
fn smooth(values: &[f64]) -> Vec<f64> {
    let half = SMOOTHING_POINTS / 2;
    (0..values.len())
        .map(|index| {
            let window = &values[index.saturating_sub(half)..(index + half + 1).min(values.len())];
            window.iter().sum::<f64>() / window.len() as f64
        })
        .collect()
}
