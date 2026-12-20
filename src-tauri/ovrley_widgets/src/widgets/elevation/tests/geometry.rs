//! Elevation geometry elapsed-fraction and data-range tests.
//!
//! Verifies that `build_elevation_geometry` carries elapsed-time information
//! through the pipeline and stores the correct elevation data range.
//!
//! ## Type
//! Unit test (module-local). No I/O — pure geometry pipeline.
//!
//! ## Regressions guarded
//! - Elapsed fractions not carried through smoothing/downsampling/simplification
//! - Elevation data range not stored or mismatched with source data
//! - Elapsed fractions not parallel to progress values in output

use super::super::{
    geometry::ElevationGeometry,
    grade::{ElevationColoring, GradeBand},
    sampling::ProfileSample,
    validation::ValidatedElevationPlot,
};

fn sample(progress01: f32, elevation: f64, elapsed_fraction: f32) -> ProfileSample {
    ProfileSample {
        progress01,
        elevation,
        elapsed_fraction,
        grade: None,
    }
}

/// Builds a minimal `NormalizedElevationPlot` for testing.
///
/// All dimensions and style values are arbitrary — the test exercises
/// elapsed-fraction propagation, not rendering.
fn minimal_plot() -> ValidatedElevationPlot {
    ValidatedElevationPlot {
        x: 0.0,
        y: 0.0,
        width: 400.0,
        height: 200.0,
        rotation: 0.0,
        y_scale: 1.0,
        simplify_tolerance_px: 0.0,
        target_density: 2.0,
        remaining_line_width: 1.0,
        remaining_line_color: "#ffffff".into(),
        remaining_line_opacity: 1.0,
        show_full_activity: true,
        starting_altitude_m: None,
        completed_line_width: 2.0,
        completed_line_color: "#00ff00".into(),
        completed_line_opacity: 1.0,
        area_remaining_color: "#000000".into(),
        area_remaining_opacity: 0.3,
        area_completed_color: "#00ff00".into(),
        area_completed_opacity: 0.5,
        area_gradient: false,
        coloring: ElevationColoring::Solid,
        marker_variant: crate::widgets::plot_marker::MarkerVariant::Single,
        marker_variant_diameter: 0.0,
        marker_size: 8.0,
        marker_color: "#ff0000".into(),
        marker_opacity: 1.0,
        show_elevation_metric: false,
        show_elevation_imperial: false,
        metric_label_offset_x: 0.0,
        metric_label_offset_y: 0.0,
        imperial_label_offset_x: 0.0,
        imperial_label_offset_y: 0.0,
        label_font: None,
        label_font_size: 14.0,
        label_color: "#ffffff".into(),
    }
}

#[test]
fn geometry_has_elapsed_fractions_parallel_to_progress() {
    let plot = minimal_plot();
    // 10 points: linear progress 0..1, linear elevation 100..200,
    // elapsed fractions 0.0, 0.1, ..., 0.9
    let raw_points: Vec<ProfileSample> = (0..10)
        .map(|i| {
            let progress = i as f32 / 9.0;
            let elevation = 100.0 + i as f64 * 10.0;
            let elapsed = i as f32 / 9.0;
            sample(progress, elevation, elapsed)
        })
        .collect();

    let geometry = ElevationGeometry::new(&plot, 1.0, &raw_points).unwrap();

    assert_eq!(
        geometry.elapsed_fractions.len(),
        geometry.points.len(),
        "elapsed_fractions must be parallel to points"
    );
    assert_eq!(
        geometry.elapsed_fractions.len(),
        geometry.progress_values.len(),
        "elapsed_fractions must be parallel to progress_values"
    );
    // Elapsed fractions should be monotonically non-decreasing
    for window in geometry.elapsed_fractions.windows(2) {
        assert!(
            window[0] <= window[1] + f32::EPSILON,
            "elapsed_fractions must be monotonically non-decreasing, got {:?}",
            geometry.elapsed_fractions
        );
    }
}

#[test]
fn geometry_elevation_data_range_matches_source() {
    let plot = minimal_plot();
    // Elevation ranges from 50.0 to 150.0
    let raw_points: Vec<ProfileSample> = (0..20)
        .map(|i| {
            let progress = i as f32 / 19.0;
            let elevation = 50.0 + i as f64 * (100.0 / 19.0);
            let elapsed = i as f32 / 19.0;
            sample(progress, elevation, elapsed)
        })
        .collect();

    let geometry = ElevationGeometry::new(&plot, 1.0, &raw_points).unwrap();

    let (min_elev, max_elev) = geometry.elevation_data_range.unwrap();
    assert!(
        (min_elev - 50.0).abs() < 1e-6,
        "min elevation should be 50.0, got {min_elev}"
    );
    assert!(
        (max_elev - 150.0).abs() < 1e-6,
        "max elevation should be 150.0, got {max_elev}"
    );
}

#[test]
fn geometry_elapsed_fractions_bounded_0_1() {
    let plot = minimal_plot();
    // Elapsed fractions that span a full 0..1 range
    let raw_points: Vec<ProfileSample> = (0..15)
        .map(|i| {
            let progress = i as f32 / 14.0;
            let elevation = 1000.0 + i as f64;
            let elapsed = i as f32 / 14.0;
            sample(progress, elevation, elapsed)
        })
        .collect();

    let geometry = ElevationGeometry::new(&plot, 1.0, &raw_points).unwrap();

    for &frac in &geometry.elapsed_fractions {
        assert!(
            (-f32::EPSILON..=1.0 + f32::EPSILON).contains(&frac),
            "elapsed_fraction {frac} out of [0, 1] range"
        );
    }
}

#[test]
fn solid_geometry_has_no_grade_runs() {
    let samples: Vec<ProfileSample> = (0..10)
        .map(|i| ProfileSample {
            grade: Some(8.0),
            ..sample(i as f32 / 9.0, i as f64, i as f32 / 9.0)
        })
        .collect();

    let geometry = ElevationGeometry::new(&minimal_plot(), 1.0, &samples).unwrap();

    assert!(geometry.grade_runs.is_empty());
}

#[test]
fn grade_geometry_splits_the_profile_into_band_runs() {
    let plot = ValidatedElevationPlot {
        coloring: ElevationColoring::Grade {
            bands: vec![
                GradeBand {
                    from: -100.0,
                    color: "#0000ff".into(),
                },
                GradeBand {
                    from: 0.0,
                    color: "#00ff00".into(),
                },
                GradeBand {
                    from: 6.0,
                    color: "#ff0000".into(),
                },
            ],
            color_area: true,
        },
        ..minimal_plot()
    };
    // Flat for the first half, steep for the second; both halves are far wider than the minimum run.
    let samples: Vec<ProfileSample> = (0..=100)
        .map(|i| ProfileSample {
            grade: Some(if i < 50 { 1.0 } else { 9.0 }),
            ..sample(i as f32 / 100.0, i as f64, i as f32 / 100.0)
        })
        .collect();

    let geometry = ElevationGeometry::new(&plot, 1.0, &samples).unwrap();

    // 4 px columns on a 400 px plot, averaged two columns either side: the steep band starts
    // once most of a column's window is steep, just past the halfway mark.
    let bands: Vec<_> = geometry.grade_runs.iter().map(|run| run.band).collect();
    assert_eq!(bands, vec![Some(1), Some(2)]);
    assert_eq!(geometry.grade_runs[0].start, 0.0);
    assert!((geometry.grade_runs[1].start - 0.51).abs() < 1e-6);
}
