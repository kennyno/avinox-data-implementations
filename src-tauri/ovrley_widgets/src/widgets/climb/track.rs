//! The activity's climbs with the profile samples needed to place and draw them.
use super::detect::Climb;

/// One activity sample with both distance and altitude.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TrackPoint {
    pub second: f64,
    pub distance: f64,
    pub altitude: f64,
    /// Finalized grade in percent, where the activity has one.
    pub grade: Option<f64>,
}

#[derive(Clone, Debug, Default)]
pub struct ClimbTrack {
    pub climbs: Vec<Climb>,
    /// Ordered by time.
    pub points: Vec<TrackPoint>,
}

impl ClimbTrack {
    /// Aligned activity columns; samples missing distance or altitude are left out.
    /// `grades` may be empty when the activity has no grade.
    pub fn new(
        climbs: Vec<Climb>,
        seconds: &[f64],
        distance: &[Option<f64>],
        altitude: &[Option<f64>],
        grades: &[Option<f64>],
    ) -> Self {
        let points = seconds
            .iter()
            .enumerate()
            .filter_map(|(index, &second)| {
                Some(TrackPoint {
                    second,
                    distance: (*distance.get(index)?)?,
                    altitude: (*altitude.get(index)?)?,
                    grade: grades.get(index).copied().flatten(),
                })
            })
            .collect();
        Self { climbs, points }
    }

    /// Distance and altitude at `second`, interpolated between the samples around it.
    /// Absent before the first sample and after the last.
    pub fn position_at(&self, second: f64) -> Option<(f64, f64)> {
        let after = self.points.partition_point(|point| point.second < second);
        let next = self.points.get(after)?;
        if next.second == second || after == 0 {
            return (next.second == second).then_some((next.distance, next.altitude));
        }
        let previous = self.points[after - 1];
        let share = (second - previous.second) / (next.second - previous.second);
        Some((
            previous.distance + (next.distance - previous.distance) * share,
            previous.altitude + (next.altitude - previous.altitude) * share,
        ))
    }

    /// Samples from a climb's foot to its summit.
    pub fn climb_points(&self, climb: &Climb) -> &[TrackPoint] {
        let start = self
            .points
            .partition_point(|point| point.distance < climb.start_distance);
        let end = self
            .points
            .partition_point(|point| point.distance <= climb.end_distance);
        &self.points[start..end.max(start)]
    }
}
