use crate::common;

use ovrley_core::activity::schema::DenseActivityReport;
use ovrley_core::fonts::NativeFonts;
use ovrley_core::normalize::{validate_render_config, RenderConfig};
use ovrley_widgets::model::types::{DisplayType, MetricKind};
use ovrley_widgets::widgets::gauges::arc::{analog_scale, AnalogTick};
use ovrley_widgets::widgets::gauges::frame::GaugeLayout;
use ovrley_widgets::widgets::gauges::validation::{
    ValidatedAnalogGaugeStyle, ValidatedArcGaugeStyle,
};
use ovrley_widgets::widgets::value::config::ValueConfig;
use ovrley_widgets::widgets::value::validation::ValidatedValue;
use skia_safe::{surfaces, Color};
use std::collections::BTreeMap;

const KMH_PER_MPS: f64 = 3.6;

fn labels(ticks: &[AnalogTick]) -> Vec<&str> {
    ticks
        .iter()
        .filter_map(|tick| tick.label.as_deref())
        .collect()
}

#[test]
fn value_config_deserializes_analog_gauge_fields() {
    let value: ValueConfig = serde_json::from_value(full_analog_gauge_config()).unwrap();

    assert_eq!(value.display_type, DisplayType::AnalogGauge);
    assert_eq!(value.needle_color.as_deref(), Some("#ff5a1f"));
    assert_eq!(value.needle_width, Some(6.0));
    assert_eq!(value.redline_start, Some(0.75));
    assert_eq!(value.redline_color.as_deref(), Some("#e5383b"));
}

#[test]
fn scale_labels_round_display_values_with_minor_ticks_between() {
    // 0..25 m/s is 0..90 km/h: a 20 km/h step with a minor tick every 10 km/h.
    let ticks = analog_scale(MetricKind::Speed, Some("kmh"), (0.0, 25.0), 0.0);

    assert_eq!(labels(&ticks), ["0", "20", "40", "60", "80"]);
    assert_eq!(ticks.len(), 10);
    assert_eq!(ticks[0].fraction, 0.0);
    let eighty = ticks
        .iter()
        .find(|tick| tick.label.as_deref() == Some("80"))
        .unwrap();
    assert!((eighty.fraction - 80.0 / 90.0).abs() < 1e-5);
    assert_eq!(ticks.last().unwrap().fraction, 1.0);
    assert!(ticks.last().unwrap().label.is_none());
}

#[test]
fn scale_labels_follow_the_display_unit() {
    let range = (0.0, 100.0 / KMH_PER_MPS);
    assert_eq!(
        labels(&analog_scale(MetricKind::Speed, Some("kmh"), range, 0.0)),
        ["0", "20", "40", "60", "80", "100"]
    );
    // The same range in mph is 0..62.1, so the scale stops at 60.
    assert_eq!(
        labels(&analog_scale(MetricKind::Speed, Some("mph"), range, 0.0)),
        ["0", "10", "20", "30", "40", "50", "60"]
    );
}

#[test]
fn small_scales_keep_the_decimals_their_step_needs() {
    // 0..1 m/s is 0..3.6 km/h: a 0.5 km/h step.
    let ticks = analog_scale(MetricKind::Speed, Some("kmh"), (0.0, 1.0), 0.0);
    assert_eq!(
        labels(&ticks),
        ["0.0", "0.5", "1.0", "1.5", "2.0", "2.5", "3.0", "3.5"]
    );
}

#[test]
fn negative_scales_never_print_negative_zero() {
    let ticks = analog_scale(MetricKind::Altitude, Some("m"), (-40.0, 40.0), 0.0);
    let labels = labels(&ticks);
    assert!(labels.contains(&"0"), "{labels:?}");
    assert!(!labels.contains(&"-0"), "{labels:?}");
}

#[test]
fn an_empty_range_draws_no_scale() {
    assert!(analog_scale(MetricKind::Speed, Some("kmh"), (5.0, 5.0), 0.0).is_empty());
}

#[test]
fn analog_style_is_validated_at_ingress() {
    let config = validate_single(full_analog_gauge_config()).unwrap();
    let ValidatedValue::ArcGauge(gauge) = &config.values[0] else {
        panic!("analog gauge should validate as an arc gauge");
    };
    assert_eq!(gauge.display_type, DisplayType::AnalogGauge);
    assert_eq!(
        gauge.style,
        ValidatedArcGaugeStyle::Analog(ValidatedAnalogGaugeStyle {
            tick_length: 14.0,
            tick_color: "#ffffff".into(),
            needle_color: "#ff5a1f".into(),
            needle_width: 6.0,
            redline_start: 0.75,
            redline_color: "#e5383b".into(),
        })
    );

    for (field, value, message) in [
        ("tick_length", serde_json::json!(-1), ">= 0"),
        ("tick_length", serde_json::Value::Null, "required"),
        ("tick_color", serde_json::json!("white"), "tick_color"),
        ("needle_color", serde_json::Value::Null, "needle_color"),
        ("needle_width", serde_json::json!(0), "> 0"),
        ("needle_width", serde_json::json!(101), "<= 100"),
        ("redline_start", serde_json::json!(1.5), "0.0..1.0"),
        ("redline_start", serde_json::Value::Null, "required"),
        ("redline_color", serde_json::json!("red"), "redline_color"),
        ("arc_angle", serde_json::json!(20), "arc_angle"),
    ] {
        let mut invalid = full_analog_gauge_config();
        invalid[field] = value;
        let Err(error) = validate_single(invalid) else {
            panic!("invalid {field} should fail validation");
        };
        let error = error.to_string();
        assert!(
            error.contains(field) && error.contains(message),
            "{field}: {error}"
        );
    }
}

#[test]
fn needle_points_at_the_current_value() {
    // Center (120, 120), track radius 96, needle length 86. At fill 1.0 the
    // 240° dial ends at 30°; it starts at 150°.
    let along = |angle: f32| {
        let radians = angle.to_radians();
        (
            (120.0 + 50.0 * radians.cos()).round() as i32,
            (120.0 + 50.0 * radians.sin()).round() as i32,
        )
    };
    let mut rendered = render_full(full_analog_gauge_config());

    let needle = rendered.get_color(along(30.0));
    assert!(
        needle.a() == 255 && needle.r() > 200 && (60..=120).contains(&needle.g()),
        "{needle:?}"
    );
    assert_eq!(rendered.get_color(along(150.0)).a(), 0);
}

#[test]
fn redline_band_covers_the_end_of_the_scale() {
    // 0° is 87.5% along the dial, inside the band that starts at 75%; the band
    // centerline sits half a minor tick inside the tick ring (radius 86).
    let band_point = (120 + 82, 120);
    let mut with = render_full(full_analog_gauge_config());
    let band = with.get_color(band_point);
    assert!(
        band.a() > 200 && band.r() > 200 && band.g() < 90,
        "{band:?}"
    );

    let mut hidden = full_analog_gauge_config();
    hidden["redline_start"] = serde_json::json!(1);
    let band = render_full(hidden).get_color(band_point);
    assert!(band.r() == band.g() && band.g() == band.b(), "{band:?}");
}

#[test]
fn needle_sweep_stays_inside_the_content_bounds() {
    // A narrow dial leaves the hub below its track; the bounds must still hold it.
    let mut value = full_analog_gauge_config();
    value["arc_angle"] = serde_json::json!(90);
    let (GaugeLayout::Arc(layout), _, _) = rendered_layout(value) else {
        panic!("arc-shaped layout");
    };
    let (x, y) = (layout.geometry.center_x, layout.geometry.center_y);
    let bounds = layout.content_bounds;
    assert!(bounds.left < x && x < bounds.right && bounds.top < y && y < bounds.bottom);
    assert!(layout.needle.is_some());
}

struct Rendered(skia_safe::Surface);

impl Rendered {
    fn get_color(&mut self, point: (i32, i32)) -> Color {
        self.0.peek_pixels().unwrap().get_color(point)
    }
}

fn render_full(value: serde_json::Value) -> Rendered {
    let (layout, state, font_dirs) = rendered_layout(value);
    let fonts = NativeFonts(&font_dirs);
    let frame = layout.prepare_frame(state, &fonts).unwrap();
    assert_eq!(frame.state.fill01, 1.0);
    let mut surface = surfaces::raster_n32_premul((260, 260)).unwrap();
    surface.canvas().clear(Color::TRANSPARENT);
    frame.draw(surface.canvas(), &layout);
    Rendered(surface)
}

fn rendered_layout(
    value: serde_json::Value,
) -> (
    GaugeLayout,
    ovrley_widgets::widgets::gauges::metric::GaugeFrameState,
    Vec<std::path::PathBuf>,
) {
    let config = validate_single(value).unwrap();
    let font_dirs = vec![common::test_config::repo_git_root().join("fonts")];
    let dense = dense_speed_activity(vec![Some(0.0), Some(100.0)]);
    let (layout, mut frame_states) =
        common::gauge::gauge_layout(&config, &dense, &NativeFonts(&font_dirs));
    (layout, frame_states.remove(1), font_dirs)
}

fn validate_single(
    value: serde_json::Value,
) -> Result<ovrley_core::normalize::ValidatedRenderConfig, ovrley_core::CoreError> {
    let mut scene = common::builders::scene_json();
    scene["scale"] = serde_json::json!(1);
    scene["shadow_strength"] = serde_json::json!(0);
    validate_render_config(RenderConfig {
        scene: serde_json::from_value(scene).unwrap(),
        backdrops: vec![],
        rasters: vec![],
        labels: vec![],
        values: vec![serde_json::from_value(value).unwrap()],
        plots: serde_json::Value::Object(serde_json::Map::new()),
        extra: BTreeMap::new(),
    })
}

fn full_analog_gauge_config() -> serde_json::Value {
    serde_json::json!({
        "value": "speed",
        "x": 20,
        "y": 20,
        "display_type": "analog_gauge",
        "width": 200,
        "height": 200,
        "rotation": 0,
        "arc_angle": 240,
        "tick_length": 14,
        "tick_color": "#ffffff",
        "needle_color": "#ff5a1f",
        "needle_width": 6,
        "redline_start": 0.75,
        "redline_color": "#e5383b",
        "inner_widget_offset_x": 0,
        "inner_widget_offset_y": 50,
        "track_thickness": 8,
        "track_corner_radius": 4,
        "track_border_thickness": 0,
        "track_border_color": "#ffffff",
        "track_empty_color": "#ffffff",
        "track_empty_opacity": 0.2,
        "track_filled_color": "#ff5a1f",
        "track_filled_opacity": 1,
        "track_filled_gradient": false,
        "track_filled_gradient_stops": [
            { "offset": 0, "color": "#40e0d0" },
            { "offset": 1, "color": "#c65102" }
        ],
        "track_fill_flat": false,
        "show_min_max_labels": false,
        "min_max_label_font": "Arial.ttf",
        "min_max_label_font_size": 12,
        "min_max_label_color": "#ffffff",
        "font": "Arial.ttf",
        "font_size": 40,
        "color": "#ffffff",
        "opacity": 1,
        "show_units": true,
        "unit_color": "#aaaaaa",
        "display_unit": "kmh",
        "prefix": "",
        "suffix": "",
        "decimals": 0
    })
}

fn dense_speed_activity(speed: Vec<Option<f64>>) -> DenseActivityReport {
    let frame_count = speed.len();
    let mut series = common::builders::empty_dense_series();
    series.speed = speed;
    DenseActivityReport {
        frame_count,
        frame_elapsed_seconds: (0..frame_count).map(|index| index as f64).collect(),
        frame_distance_progress: vec![Some(0.0); frame_count],
        full_activity_distance: None,
        full_activity_total_ascent: None,
        full_activity_metric_ranges: ovrley_core::activity::sampling::calculate_metric_range(
            &series.speed,
        )
        .map(|range| (MetricKind::Speed, range))
        .into_iter()
        .collect(),
        series,
    }
}
