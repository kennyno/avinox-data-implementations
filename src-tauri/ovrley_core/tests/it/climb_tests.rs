use ovrley_core::activity::finalize::finalize_raw_activity;
use ovrley_core::activity::parsers::fit::extract_fit_activity;
use ovrley_core::activity::schema::ParsedActivity;
use std::path::Path;

fn finalized(name: &str) -> ParsedActivity {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/activity")
        .join(name);
    let raw = extract_fit_activity(&std::fs::read(path).unwrap(), name).unwrap();
    finalize_raw_activity(&raw, None).unwrap().parsed_activity
}

#[test]
fn finalizing_finds_the_climbs_of_a_mountain_ride() {
    let activity = finalized("Day_2_Sa_Calobra.fit");
    assert_eq!(activity.climbs.len(), 4, "{:?}", activity.climbs);
    // The climb up from the Sa Calobra harbour: about 10 km and 660 m at over 6%.
    let harbour = activity.climbs[2];
    assert!((9_500.0..11_000.0).contains(&harbour.length()), "{harbour:?}");
    assert!((620.0..700.0).contains(&harbour.gain()), "{harbour:?}");
    assert!(harbour.grade() > 6.0, "{harbour:?}");
    assert!(activity
        .climbs
        .windows(2)
        .all(|pair| pair[0].end_distance <= pair[1].start_distance));
}

#[test]
fn climb_metrics_measure_what_is_left_of_the_climb_being_ridden() {
    let activity = finalized("Day_2_Sa_Calobra.fit");
    let harbour = activity.climbs[2];
    let index = activity
        .distance
        .iter()
        .position(|d| d.is_some_and(|d| d >= harbour.start_distance + harbour.length() / 2.0))
        .unwrap();
    let distance = activity.distance[index].unwrap();
    let remaining = activity.climb_distance_remaining[index].unwrap();
    assert!((distance + remaining - harbour.end_distance).abs() < 1e-6);
    let progress = activity.climb_progress[index].unwrap();
    assert!((49.0..52.0).contains(&progress), "{progress}");
    let ascent = activity.climb_ascent_remaining[index].unwrap();
    let grade = activity.climb_grade_remaining[index].unwrap();
    assert!((grade - ascent / remaining * 100.0).abs() < 1e-9);
    assert!(ascent > 0.0 && ascent < harbour.gain());

    let flat = activity
        .distance
        .iter()
        .position(|d| d.is_some_and(|d| d < activity.climbs[0].start_distance))
        .unwrap();
    assert_eq!(activity.climb_distance_remaining[flat], None);
    assert_eq!(activity.climb_progress[flat], None);
}

#[test]
fn climbs_survive_the_activity_json_round_trip() {
    let activity = finalized("Day_2_Sa_Calobra.fit");
    let json = serde_json::to_string(&activity).unwrap();
    let parsed = ovrley_core::activity::parse_activity_json(&json).unwrap();
    assert_eq!(parsed.climbs, activity.climbs);
}
