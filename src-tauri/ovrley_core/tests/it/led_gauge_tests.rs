use crate::common;

use ovrley_core::activity::schema::DenseActivityReport;
use ovrley_core::fonts::NativeFonts;
use ovrley_core::normalize::{validate_render_config, RenderConfig};
use ovrley_widgets::model::types::{DisplayType, MetricKind, TrackFillStyle};
use ovrley_widgets::widgets::gauges::frame::GaugeLayout;
use ovrley_widgets::widgets::gauges::validation::ValidatedArcGaugeStyle;
use ovrley_widgets::widgets::value::validation::ValidatedValue;
use skia_safe::{surfaces, Color};
use std::collections::BTreeMap;

/// Center (120, 120), 240° dial from 150°, track centerline radius 92 and ten
/// bars of about 21.7° separated by about 2.5° gaps.
const BAR_SWEEP: f32 = 21.7;
const BAR_PITCH: f32 = 24.0;

fn on_track(angle: f32) -> (i32, i32) {
    let radians = angle.to_radians();
    (
        (120.0 + 92.0 * radians.cos()).round() as i32,
        (120.0 + 92.0 * radians.sin()).round() as i32,
    )
}

/// Points just inside the start and end of bar `index`.
fn bar_edges(index: usize) -> ((i32, i32), (i32, i32)) {
    let start = 150.0 + index as f32 * BAR_PITCH;
    (on_track(start + 3.0), on_track(start + BAR_SWEEP - 3.0))
}

#[test]
fn led_style_is_validated_at_ingress() {
    let config = validate_single(full_led_gauge_config()).unwrap();
    let ValidatedValue::ArcGauge(gauge) = &config.values[0] else {
        panic!("led gauge should validate as an arc gauge");
    };
    assert_eq!(gauge.display_type, DisplayType::LedGauge);
    assert_eq!(gauge.style, ValidatedArcGaugeStyle::Led);
    assert_eq!(gauge.track_fill_style, TrackFillStyle::Bars);
    assert_eq!(gauge.bar_geometry.unwrap().count, 10);

    for (field, value, message) in [
        (
            "track_fill_style",
            serde_json::json!("fill"),
            "requires 'bars'",
        ),
        ("bar_count", serde_json::Value::Null, "required"),
        ("arc_angle", serde_json::json!(400), "arc_angle"),
    ] {
        let mut invalid = full_led_gauge_config();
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
fn each_segment_is_one_flat_color_sampled_from_the_gradient() {
    let mut led = render_at(full_led_gauge_config(), 1, 1.0);
    let (start, end) = bar_edges(0);
    let (first_start, first_end) = (led.get_color(start), led.get_color(end));
    assert_eq!(first_start.a(), 255);
    assert_eq!(first_start, first_end);
    // Red at offset 0 to blue at offset 1: the first bar is mostly red, the last mostly blue.
    assert!(
        first_start.r() > 200 && first_start.b() < 40,
        "{first_start:?}"
    );
    let last = led.get_color(bar_edges(9).0);
    assert!(last.b() > 200 && last.r() < 40, "{last:?}");

    // The same bars on an arc gauge shade the gradient across each bar.
    let mut arc_config = full_led_gauge_config();
    arc_config["display_type"] = serde_json::json!("arc");
    let mut arc = render_at(arc_config, 1, 1.0);
    let (arc_start, arc_end) = (arc.get_color(start), arc.get_color(end));
    assert!(
        arc_end.b() > arc_start.b() + 10,
        "{arc_start:?} {arc_end:?}"
    );
}

#[test]
fn only_whole_segments_up_to_the_value_light_up() {
    let mut half = render_at(full_led_gauge_config(), 2, 0.5);
    let lit = half.get_color(bar_edges(4).1);
    let unlit = half.get_color(bar_edges(5).0);
    assert_eq!(lit.a(), 255);
    // The empty track is white at 20% opacity.
    assert!(
        unlit.a() < 80 && unlit.r() == unlit.g() && unlit.g() == unlit.b(),
        "{unlit:?}"
    );
}

struct Rendered(skia_safe::Surface);

impl Rendered {
    fn get_color(&mut self, point: (i32, i32)) -> Color {
        self.0.peek_pixels().unwrap().get_color(point)
    }
}

fn render_at(value: serde_json::Value, state_index: usize, fill01: f32) -> Rendered {
    let (layout, state, font_dirs) = rendered_layout(value, state_index);
    let fonts = NativeFonts(&font_dirs);
    let frame = layout.prepare_frame(state, &fonts).unwrap();
    assert_eq!(frame.state.fill01, fill01);
    let mut surface = surfaces::raster_n32_premul((260, 260)).unwrap();
    surface.canvas().clear(Color::TRANSPARENT);
    frame.draw(surface.canvas(), &layout);
    Rendered(surface)
}

fn rendered_layout(
    value: serde_json::Value,
    state_index: usize,
) -> (
    GaugeLayout,
    ovrley_widgets::widgets::gauges::metric::GaugeFrameState,
    Vec<std::path::PathBuf>,
) {
    let config = validate_single(value).unwrap();
    let font_dirs = vec![common::test_config::repo_git_root().join("fonts")];
    let dense = dense_speed_activity(vec![Some(0.0), Some(100.0), Some(50.0)]);
    let (layout, mut frame_states) =
        common::gauge::gauge_layout(&config, &dense, &NativeFonts(&font_dirs));
    (layout, frame_states.remove(state_index), font_dirs)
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

fn full_led_gauge_config() -> serde_json::Value {
    serde_json::json!({
        "value": "speed",
        "x": 20,
        "y": 20,
        "display_type": "led_gauge",
        "width": 200,
        "height": 200,
        "rotation": 0,
        "arc_angle": 240,
        "track_fill_style": "bars",
        "bar_count": 10,
        "bar_gap": 4,
        "inner_widget_offset_x": 0,
        "inner_widget_offset_y": 0,
        "track_thickness": 16,
        "track_corner_radius": 0,
        "track_border_thickness": 0,
        "track_border_color": "#ffffff",
        "track_empty_color": "#ffffff",
        "track_empty_opacity": 0.2,
        "track_filled_color": "#ffffff",
        "track_filled_opacity": 1,
        "track_filled_gradient": true,
        "track_filled_gradient_stops": [
            { "offset": 0, "color": "#ff0000" },
            { "offset": 1, "color": "#0000ff" }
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
