//! Grade-band assignment and run merging for grade-colored elevation profiles.
//!
//! ## Type
//! Unit test (module-local). No I/O — pure run computation.
//!
//! ## Regressions guarded
//! - Grades below the first band left without a band
//! - Missing grades painted as if they had one
//! - Threshold noise or brief grade dropouts breaking a climb into flecks of color
//! - Stops outweighing the stretch they interrupt
//! - Columns ignoring the distance-weighted mean grade

use super::super::{
    grade::{band_index, grade_runs, GradeBand, GradeRun},
    sampling::ProfileSample,
};

fn bands() -> Vec<GradeBand> {
    [-100.0, 0.0, 3.0, 6.0]
        .into_iter()
        .map(|from| GradeBand {
            from,
            color: "#ffffff".into(),
        })
        .collect()
}

/// Samples at progress `i / (len - 1)` with the given grades.
fn profile(grades: &[Option<f64>]) -> Vec<ProfileSample> {
    let last = (grades.len() - 1) as f32;
    grades
        .iter()
        .enumerate()
        .map(|(i, &grade)| ProfileSample {
            progress01: i as f32 / last,
            elevation: 0.0,
            elapsed_fraction: i as f32 / last,
            grade,
        })
        .collect()
}

fn run(start: f32, band: Option<usize>) -> GradeRun {
    GradeRun { start, band }
}

#[test]
fn band_index_picks_the_highest_band_reached() {
    let bands = bands();
    assert_eq!(band_index(&bands, -5.0), 0);
    assert_eq!(band_index(&bands, 0.0), 1);
    assert_eq!(band_index(&bands, 2.99), 1);
    assert_eq!(band_index(&bands, 3.0), 2);
    assert_eq!(band_index(&bands, 25.0), 3);
}

#[test]
fn band_index_clamps_grades_below_the_first_band_to_it() {
    assert_eq!(band_index(&bands(), -400.0), 0);
}

#[test]
fn runs_follow_band_changes_and_keep_missing_grade_apart() {
    let samples = profile(&[Some(1.0), Some(1.0), None, None, Some(4.0)]);

    assert_eq!(
        grade_runs(&samples, &bands(), 0.25, 0),
        vec![run(0.0, Some(1)), run(0.5, None)]
    );
}

#[test]
fn a_column_takes_its_distance_weighted_mean_grade() {
    // Half the column at 2%, half at 5%: 3.5% falls in the 3% band.
    let samples = profile(&[Some(2.0), Some(5.0), Some(5.0)]);

    assert_eq!(
        grade_runs(&samples, &bands(), 1.0, 0),
        vec![run(0.0, Some(2))]
    );
}

#[test]
fn smoothing_absorbs_a_short_spike_that_columns_alone_would_show() {
    // 0..=10: a one-stretch spike to 9% at 0.5..0.6 on a 1% road.
    let mut grades = vec![Some(1.0); 11];
    grades[5] = Some(9.0);
    let samples = profile(&grades);

    assert_eq!(
        grade_runs(&samples, &bands(), 0.1, 0),
        vec![run(0.0, Some(1)), run(0.5, Some(3)), run(0.6, Some(1))]
    );
    assert_eq!(
        grade_runs(&samples, &bands(), 0.1, 2),
        vec![run(0.0, Some(1))]
    );
}

#[test]
fn brief_grade_dropouts_do_not_break_up_a_climb() {
    // A steady 5% climb whose grade drops to 0 for every fourth stretch stays one band.
    let grades: Vec<_> = (0..=40)
        .map(|i| Some(if i % 4 == 3 { 0.0 } else { 5.0 }))
        .collect();

    assert_eq!(
        grade_runs(&profile(&grades), &bands(), 0.1, 2),
        vec![run(0.0, Some(2))]
    );
}

#[test]
fn stops_carry_no_weight() {
    // Many samples at one spot with grade 0 must not pull down the 4% stretch around them.
    let mut samples = profile(&[Some(4.0), Some(4.0), Some(4.0)]);
    let stop = ProfileSample {
        grade: Some(0.0),
        ..samples[1]
    };
    samples.splice(1..1, std::iter::repeat_n(stop, 50));

    assert_eq!(
        grade_runs(&samples, &bands(), 1.0, 0),
        vec![run(0.0, Some(2))]
    );
}

#[test]
fn a_profile_without_distance_takes_its_first_band() {
    let samples = [0.0, 0.5, 1.0].map(|elapsed_fraction| ProfileSample {
        progress01: 0.5,
        elevation: 0.0,
        elapsed_fraction,
        grade: Some(4.0),
    });

    assert_eq!(
        grade_runs(&samples, &bands(), 0.1, 2),
        vec![run(0.5, Some(2))]
    );
}

#[test]
fn no_samples_make_no_runs() {
    assert!(grade_runs(&[], &bands(), 0.1, 2).is_empty());
}
