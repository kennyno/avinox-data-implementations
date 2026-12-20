//! Grade-band coloring: which band each stretch of the profile falls in.
//!
//! Runs are measured along the plot's x axis (`progress01`), so the renderer can paint
//! them with one hard-stop horizontal shader per paint instead of splitting the path.
use super::sampling::ProfileSample;
use crate::{
    error::{WidgetError, WidgetResult},
    render::text::parse_color,
};
use skia_safe::{gradient, Color4f, Shader, TileMode};

/// Width, in unscaled widget pixels, of the columns that each take one band.
pub const GRADE_COLUMN_PX: f32 = 4.0;

/// Columns on each side whose distance joins a column's average grade, so noise around a band
/// threshold and brief grade dropouts do not scatter flecks of color along the profile.
pub const GRADE_SMOOTHING_COLUMNS: usize = 2;

/// Grades from `from` percent up to the next band's `from` take `color`.
#[derive(Clone, Debug, PartialEq)]
pub struct GradeBand {
    pub from: f32,
    pub color: String,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ElevationColoring {
    Solid,
    Grade {
        /// At least two bands, strictly ascending by `from`.
        bands: Vec<GradeBand>,
        color_area: bool,
    },
}

/// A stretch of the profile from `start` to the next run's start (or the plot end).
/// `band` is absent where the activity has no grade; those stretches keep the solid colors.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GradeRun {
    pub start: f32,
    pub band: Option<usize>,
}

/// Grades below the first band belong to it, mirroring how heart zones clamp.
pub fn band_index(bands: &[GradeBand], grade: f64) -> usize {
    bands
        .iter()
        .rposition(|band| grade >= f64::from(band.from))
        .unwrap_or(0)
}

/// Distance a column covers with and without grade, and its grade summed over that distance.
#[derive(Clone, Copy, Default)]
struct ColumnDistance {
    graded: f64,
    grade_sum: f64,
    missing: f64,
}

/// Splits the profile into columns `column` wide (in `progress01` units, above zero) and gives
/// each column the band of the distance-weighted mean grade over itself and `smoothing` columns
/// on each side; neighbouring columns of the same band join into one run.
///
/// A stretch between two samples takes the grade at its start. Stretches without distance,
/// such as stops, carry no weight. Where more of the window lacks grade than has it, the column
/// has no band. A window no stretch reaches keeps the band before it.
pub fn grade_runs(
    samples: &[ProfileSample],
    bands: &[GradeBand],
    column: f32,
    smoothing: usize,
) -> Vec<GradeRun> {
    let (Some(first), Some(last)) = (samples.first(), samples.last()) else {
        return Vec::new();
    };
    let (start, span) = (first.progress01, last.progress01 - first.progress01);
    let count = ((span / column).ceil() as usize).max(1);
    let mut columns = vec![ColumnDistance::default(); count];
    for pair in samples.windows(2) {
        let (mut from, to) = (pair[0].progress01 - start, pair[1].progress01 - start);
        // Walks the columns the stretch crosses; the last column extends to the profile end.
        let mut index = ((from / column) as usize).min(count - 1);
        while to > from {
            let column_end = if index + 1 == count {
                to
            } else {
                (index + 1) as f32 * column
            };
            let end = to.min(column_end);
            if end > from {
                let length = f64::from(end - from);
                let distance = &mut columns[index];
                match pair[0].grade {
                    Some(grade) => {
                        distance.graded += length;
                        distance.grade_sum += grade * length;
                    }
                    None => distance.missing += length,
                }
                from = end;
            }
            index = (index + 1).min(count - 1);
        }
    }
    let mut runs: Vec<GradeRun> = Vec::new();
    let mut previous = first.grade.map(|grade| band_index(bands, grade));
    for index in 0..count {
        let window = &columns[index.saturating_sub(smoothing)..(index + smoothing + 1).min(count)];
        let total = window
            .iter()
            .fold(ColumnDistance::default(), |sum, distance| ColumnDistance {
                graded: sum.graded + distance.graded,
                grade_sum: sum.grade_sum + distance.grade_sum,
                missing: sum.missing + distance.missing,
            });
        let band = if total.missing > total.graded {
            None
        } else if total.graded > 0.0 {
            Some(band_index(bands, total.grade_sum / total.graded))
        } else {
            previous
        };
        previous = band;
        if runs.last().is_none_or(|run| run.band != band) {
            runs.push(GradeRun {
                start: start + index as f32 * column,
                band,
            });
        }
    }
    runs
}

/// Horizontal hard-stop shader across `width` pixels painting each run in its band color;
/// runs without grade take `fallback`.
pub fn band_shader(
    runs: &[GradeRun],
    bands: &[GradeBand],
    fallback: &str,
    width: f32,
) -> WidgetResult<Shader> {
    let mut colors = Vec::with_capacity(runs.len() * 2);
    let mut positions = Vec::with_capacity(runs.len() * 2);
    for (index, run) in runs.iter().enumerate() {
        let end = runs.get(index + 1).map_or(1.0, |next| next.start);
        let color = Color4f::from(parse_color(
            run.band.map_or(fallback, |band| &bands[band].color),
            1.0,
        ));
        colors.extend([color, color]);
        positions.extend([run.start.clamp(0.0, 1.0), end.clamp(0.0, 1.0)]);
    }
    let gradient = gradient::Gradient::new(
        gradient::Colors::new(&colors, Some(&positions), TileMode::Clamp, None),
        gradient::Interpolation::default(),
    );
    gradient::shaders::linear_gradient(((0.0, 0.0), (width, 0.0)), &gradient, None)
        .ok_or_else(|| WidgetError::Render("unable to prepare grade colors".into()))
}
