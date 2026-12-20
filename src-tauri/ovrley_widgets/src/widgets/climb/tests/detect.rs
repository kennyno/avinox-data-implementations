use crate::widgets::climb::detect::{climb_at, climb_position, detect_climbs, next_climb, Climb};

/// Samples every 5 m of a profile given as (length m, grade %) stretches from 100 m altitude.
fn profile(stretches: &[(f64, f64)]) -> (Vec<Option<f64>>, Vec<Option<f64>>) {
    let (mut distance, mut altitude) = (vec![Some(0.0)], vec![Some(100.0)]);
    let (mut d, mut a) = (0.0, 100.0);
    for &(length, grade) in stretches {
        let steps = (length / 5.0) as usize;
        for _ in 0..steps {
            d += 5.0;
            a += 5.0 * grade / 100.0;
            distance.push(Some(d));
            altitude.push(Some(a));
        }
    }
    (distance, altitude)
}

fn near(value: f64, expected: f64, tolerance: f64) -> bool {
    (value - expected).abs() <= tolerance
}

#[test]
fn a_steady_climb_runs_from_its_foot_to_its_summit() {
    let (distance, altitude) = profile(&[(1000.0, 0.0), (2000.0, 6.0), (1000.0, 0.0)]);
    let climbs = detect_climbs(&distance, &altitude);
    assert_eq!(climbs.len(), 1);
    let climb = climbs[0];
    assert!(near(climb.start_distance, 1000.0, 60.0), "{climb:?}");
    assert!(near(climb.end_distance, 3000.0, 60.0), "{climb:?}");
    assert!(near(climb.gain(), 120.0, 6.0), "{climb:?}");
    assert!(near(climb.grade(), 6.0, 0.5), "{climb:?}");
}

#[test]
fn flat_and_gentle_roads_have_no_climbs() {
    let (distance, altitude) = profile(&[(3000.0, 0.0), (2000.0, 2.0), (2000.0, -1.0)]);
    assert!(detect_climbs(&distance, &altitude).is_empty());
}

#[test]
fn short_or_low_rises_are_not_climbs() {
    // 300 m at 10% is too short; 1 km at 2% gains too little and is too gentle.
    let (distance, altitude) =
        profile(&[(500.0, 0.0), (300.0, 10.0), (1000.0, 0.0), (1000.0, 2.0)]);
    assert!(detect_climbs(&distance, &altitude).is_empty());
}

#[test]
fn a_short_dip_stays_inside_the_climb() {
    // Drops 6 m after gaining 60 m: under both tolerances.
    let (distance, altitude) = profile(&[
        (500.0, 0.0),
        (1000.0, 6.0),
        (200.0, -3.0),
        (1000.0, 6.0),
        (500.0, 0.0),
    ]);
    let climbs = detect_climbs(&distance, &altitude);
    assert_eq!(climbs.len(), 1, "{climbs:?}");
    assert!(near(climbs[0].gain(), 114.0, 6.0), "{climbs:?}");
}

#[test]
fn a_real_descent_splits_two_climbs() {
    let (distance, altitude) = profile(&[
        (500.0, 0.0),
        (1000.0, 6.0),
        (800.0, -6.0),
        (1000.0, 6.0),
        (500.0, 0.0),
    ]);
    let climbs = detect_climbs(&distance, &altitude);
    assert_eq!(climbs.len(), 2, "{climbs:?}");
    assert!(climbs[0].end_distance < climbs[1].start_distance);
}

#[test]
fn missing_samples_are_skipped_and_no_samples_make_no_climbs() {
    let (mut distance, mut altitude) = profile(&[(500.0, 0.0), (1500.0, 5.0)]);
    distance[40] = None;
    altitude[80] = None;
    assert_eq!(detect_climbs(&distance, &altitude).len(), 1);
    assert!(detect_climbs(&[], &[]).is_empty());
    assert!(detect_climbs(&[None, Some(1.0)], &[Some(1.0), None]).is_empty());
}

fn two_climbs() -> Vec<Climb> {
    vec![
        Climb {
            start_distance: 1000.0,
            end_distance: 2000.0,
            start_altitude: 100.0,
            end_altitude: 180.0,
        },
        Climb {
            start_distance: 5000.0,
            end_distance: 5500.0,
            start_altitude: 150.0,
            end_altitude: 200.0,
        },
    ]
}

#[test]
fn a_climb_includes_its_foot_but_not_its_summit() {
    let climbs = two_climbs();
    assert_eq!(climb_at(&climbs, 999.0), None);
    assert_eq!(climb_at(&climbs, 1000.0), Some(0));
    assert_eq!(climb_at(&climbs, 1999.0), Some(0));
    assert_eq!(climb_at(&climbs, 2000.0), None);
    assert_eq!(climb_at(&climbs, 5200.0), Some(1));
}

#[test]
fn the_next_climb_is_the_first_foot_ahead() {
    let climbs = two_climbs();
    assert_eq!(next_climb(&climbs, 0.0), Some(0));
    assert_eq!(next_climb(&climbs, 1500.0), Some(1));
    assert_eq!(next_climb(&climbs, 5200.0), None);
}

#[test]
fn position_reports_what_is_left_to_the_summit() {
    let position = climb_position(&two_climbs(), 1250.0, 120.0).unwrap();
    assert_eq!(position.index, 0);
    assert_eq!(position.distance_remaining, 750.0);
    assert_eq!(position.ascent_remaining, 60.0);
    assert_eq!(position.grade_remaining, 8.0);
    assert_eq!(position.progress, 25.0);
    assert_eq!(climb_position(&two_climbs(), 3000.0, 120.0), None);
}

#[test]
fn a_point_above_the_summit_has_nothing_left_to_climb() {
    let position = climb_position(&two_climbs(), 1900.0, 185.0).unwrap();
    assert_eq!(position.ascent_remaining, 0.0);
    assert_eq!(position.grade_remaining, 0.0);
}
