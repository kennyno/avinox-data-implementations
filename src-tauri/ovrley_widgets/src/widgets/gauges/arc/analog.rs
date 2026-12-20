//! Analog dial decoration: numbered scale, redline band and the per-frame needle.
//!
//! The scale and redline are frame-invariant and belong to the cached static
//! layer. Only the needle moves, so it is resolved once into an
//! [`AnalogNeedle`] and painted on every frame from the fill fraction.

use super::geometry::{arc_point, ArcGaugeGeometry};
use crate::{
    model::{scene::ValidatedScenePresentation, types::MetricKind},
    render::{
        shadow::shadow_paint,
        text::{parse_color, ResolvedTextStyle},
    },
    widgets::{
        gauges::validation::{ValidatedAnalogGaugeStyle, ValidatedArcGaugeWidget},
        value::format::convert_standard_metric_value,
    },
};
use skia_safe::{
    paint::{Cap, Style},
    Canvas, Color, Paint, PathBuilder, Point, Rect,
};

/// The scale step is chosen so roughly this many major ticks fit the range.
const TARGET_MAJOR_TICK_COUNT: f64 = 8.0;
/// Minor ticks split each major interval into this many parts.
const MINOR_TICKS_PER_MAJOR: i64 = 2;
const MINOR_TICK_LENGTH_RATIO: f32 = 0.55;
/// Ticks start this many track thicknesses inside the track's inner edge.
const TICK_GAP_RATIO: f32 = 0.5;
/// Major tick stroke width relative to the major tick length.
const MAJOR_TICK_WIDTH_RATIO: f32 = 0.16;
const MINOR_TICK_WIDTH_RATIO: f32 = 0.6;
/// Space between the major ticks and the scale labels, relative to the label size.
const LABEL_GAP_RATIO: f32 = 0.35;
/// Needle tip width relative to its width at the hub.
const NEEDLE_TIP_WIDTH_RATIO: f32 = 0.25;
/// Counterweight length behind the hub, relative to the needle length.
const NEEDLE_TAIL_RATIO: f32 = 0.18;
const HUB_RADIUS_RATIO: f32 = 1.1;
/// The hub's darker cap, relative to the hub radius.
const HUB_CAP_RATIO: f32 = 0.45;
/// The cap's black alpha before the widget opacity is applied.
const HUB_CAP_ALPHA: f32 = 0.43;

/// One scale tick at its position along the sweep; major ticks carry a label.
#[derive(Clone, Debug, PartialEq)]
pub struct AnalogTick {
    pub fraction: f32,
    pub label: Option<String>,
}

/// Rounds a raw step to 1, 2 or 5 times a power of ten.
fn nice_step(raw: f64) -> f64 {
    let magnitude = 10f64.powf(raw.log10().floor());
    let normalized = raw / magnitude;
    let nice = if normalized <= 1.0 {
        1.0
    } else if normalized <= 2.0 {
        2.0
    } else if normalized <= 5.0 {
        5.0
    } else {
        10.0
    };
    nice * magnitude
}

/// Decimal places a label needs to show values spaced by `step`.
fn label_decimals(step: f64) -> usize {
    if step >= 1.0 {
        0
    } else {
        (-step.log10().floor()) as usize
    }
}

/// Builds the dial scale for the activity range in the widget's display unit.
///
/// Ticks sit on round display values, so their fractions are spaced linearly
/// in display space. That matches the fill fraction because every metric that
/// offers the analog dial converts with an affine function. A range that is
/// empty in display space draws no scale.
pub fn analog_scale(
    metric: MetricKind,
    display_unit: Option<&str>,
    range: (f64, f64),
    altitude_offset_m: f64,
) -> Vec<AnalogTick> {
    let low = convert_standard_metric_value(metric, display_unit, range.0 + altitude_offset_m);
    let high = convert_standard_metric_value(metric, display_unit, range.1 + altitude_offset_m);
    let span = high - low;
    if !(span.is_finite() && span > 0.0) {
        return Vec::new();
    }
    let step = nice_step(span / TARGET_MAJOR_TICK_COUNT);
    let minor_step = step / MINOR_TICKS_PER_MAJOR as f64;
    let decimals = label_decimals(step);
    // A small tolerance keeps ticks that land on the range ends despite float error.
    let tolerance = minor_step * 1e-6;
    let first = ((low - tolerance) / minor_step).ceil() as i64;
    let last = ((high + tolerance) / minor_step).floor() as i64;
    (first..=last)
        .map(|index| {
            let value = index as f64 * minor_step;
            AnalogTick {
                fraction: ((value - low) / span).clamp(0.0, 1.0) as f32,
                label: (index.rem_euclid(MINOR_TICKS_PER_MAJOR) == 0)
                    // Adding zero turns a negative zero into "0".
                    .then(|| format!("{:.*}", decimals, value + 0.0)),
            }
        })
        .collect()
}

/// Scaled radii and stroke widths shared by the static scale and the needle.
#[derive(Clone, Copy, Debug)]
struct DialMetrics {
    tick_outer: f32,
    major_length: f32,
    minor_length: f32,
    major_width: f32,
    minor_width: f32,
}

impl DialMetrics {
    fn new(
        gauge: &ValidatedArcGaugeWidget,
        style: &ValidatedAnalogGaugeStyle,
        geometry: ArcGaugeGeometry,
        scale: f32,
    ) -> Self {
        let thickness = gauge.track_thickness * scale;
        let tick_outer = (geometry.radius
            - thickness * (0.5 + TICK_GAP_RATIO)
            - gauge.track_border_thickness * scale
            - 2.0 * scale)
            .max(0.0);
        let major_length = (style.tick_length * scale).min(tick_outer);
        let major_width = (major_length * MAJOR_TICK_WIDTH_RATIO).max(scale);
        Self {
            tick_outer,
            major_length,
            minor_length: major_length * MINOR_TICK_LENGTH_RATIO,
            major_width,
            minor_width: (major_width * MINOR_TICK_WIDTH_RATIO).max(scale * 0.75),
        }
    }
}

fn tick_angle(geometry: ArcGaugeGeometry, fraction: f32) -> f32 {
    geometry.start_angle + geometry.sweep_angle * fraction
}

/// Paints the redline band and scale ticks into the static layer.
pub(super) fn draw_analog_scale(
    canvas: &Canvas,
    gauge: &ValidatedArcGaugeWidget,
    style: &ValidatedAnalogGaugeStyle,
    geometry: ArcGaugeGeometry,
    ticks: &[AnalogTick],
    scale: f32,
    text_style: &ResolvedTextStyle,
) {
    let metrics = DialMetrics::new(gauge, style, geometry, scale);
    if metrics.major_length <= 0.0 {
        return;
    }
    let redline_color = parse_color(&style.redline_color, text_style.opacity);
    if style.redline_start < 1.0 {
        let radius = metrics.tick_outer - metrics.minor_length * 0.5;
        let start = tick_angle(geometry, style.redline_start);
        let sweep = geometry.sweep_angle * (1.0 - style.redline_start);
        let oval = Rect::from_xywh(
            geometry.center_x - radius,
            geometry.center_y - radius,
            radius * 2.0,
            radius * 2.0,
        );
        let mut band = stroke_paint(redline_color, metrics.minor_length);
        band.set_stroke_cap(Cap::Butt);
        canvas.draw_arc(oval, start, sweep, false, &band);
    }
    let tick_color = parse_color(&style.tick_color, text_style.opacity);
    for tick in ticks {
        let (length, width) = match tick.label {
            Some(_) => (metrics.major_length, metrics.major_width),
            None => (metrics.minor_length, metrics.minor_width),
        };
        let color = if style.redline_start < 1.0 && tick.fraction >= style.redline_start {
            redline_color
        } else {
            tick_color
        };
        let angle = tick_angle(geometry, tick.fraction);
        canvas.draw_line(
            arc_point(
                geometry.center_x,
                geometry.center_y,
                metrics.tick_outer,
                angle,
            ),
            arc_point(
                geometry.center_x,
                geometry.center_y,
                metrics.tick_outer - length,
                angle,
            ),
            &stroke_paint(color, width),
        );
    }
}

/// Centers of the scale labels, inside the major ticks, paired with their text.
pub(super) fn analog_label_anchors<'a>(
    gauge: &ValidatedArcGaugeWidget,
    style: &ValidatedAnalogGaugeStyle,
    geometry: ArcGaugeGeometry,
    ticks: &'a [AnalogTick],
    scale: f32,
    label_font_size: f32,
) -> impl Iterator<Item = (&'a str, Point)> {
    let metrics = DialMetrics::new(gauge, style, geometry, scale);
    let radius =
        (metrics.tick_outer - metrics.major_length - label_font_size * (LABEL_GAP_RATIO + 0.5))
            .max(0.0);
    ticks.iter().filter_map(move |tick| {
        tick.label.as_deref().map(|label| {
            let angle = tick_angle(geometry, tick.fraction);
            (
                label,
                arc_point(geometry.center_x, geometry.center_y, radius, angle),
            )
        })
    })
}

fn stroke_paint(color: Color, width: f32) -> Paint {
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint.set_style(Style::Stroke);
    paint.set_stroke_cap(Cap::Round);
    paint.set_stroke_width(width);
    paint.set_color(color);
    paint
}

#[derive(Clone, Debug)]
struct NeedleShadow {
    paint: Paint,
    distance: f32,
    /// Visible reach of the blur beyond the needle ink.
    extent: f32,
}

/// The tapered needle and hub, resolved once and drawn at the current value each frame.
#[derive(Clone, Debug)]
pub struct AnalogNeedle {
    paint: Paint,
    cap_paint: Paint,
    shadow: Option<NeedleShadow>,
    length: f32,
    tail: f32,
    half_width: f32,
    hub_radius: f32,
}

impl AnalogNeedle {
    pub(super) fn new(
        gauge: &ValidatedArcGaugeWidget,
        style: &ValidatedAnalogGaugeStyle,
        geometry: ArcGaugeGeometry,
        scene: &ValidatedScenePresentation,
        text_style: &ResolvedTextStyle,
    ) -> Self {
        let scale = scene.scale;
        let length = DialMetrics::new(gauge, style, geometry, scale).tick_outer;
        let half_width = style.needle_width * scale * 0.5;
        let mut paint = Paint::default();
        paint.set_anti_alias(true);
        paint.set_style(Style::Fill);
        paint.set_color(parse_color(&style.needle_color, text_style.opacity));
        let mut cap_paint = paint.clone();
        cap_paint.set_color(Color::BLACK);
        cap_paint.set_alpha_f(HUB_CAP_ALPHA * text_style.opacity);
        let sigma = scene.shadow_strength * scale;
        let shadow = shadow_paint(
            &paint,
            parse_color(&scene.shadow_color, text_style.opacity),
            sigma,
        )
        .map(|paint| NeedleShadow {
            paint,
            distance: scene.shadow_distance * scale,
            // Matches the 3σ outset the arc track reserves for its own shadow.
            extent: sigma * 3.0,
        });
        Self {
            paint,
            cap_paint,
            shadow,
            length,
            tail: length * NEEDLE_TAIL_RATIO,
            half_width,
            hub_radius: half_width * 2.0 * HUB_RADIUS_RATIO,
        }
    }

    /// Ink rectangle swept by the needle across the whole dial, and the same
    /// rectangle grown to hold its shadow.
    pub(super) fn bounds(&self, geometry: ArcGaugeGeometry) -> (Rect, Rect) {
        let mut ink = sector_bounds(geometry, self.length, 0.0);
        ink.join(sector_bounds(geometry, self.tail, 180.0));
        let margin = self.hub_radius.max(self.half_width);
        ink.outset((margin, margin));
        let mut bounds = ink;
        if let Some(shadow) = &self.shadow {
            let mut halo = ink;
            halo.outset((shadow.extent, shadow.extent));
            halo.offset((shadow.distance, shadow.distance));
            bounds.join(halo);
        }
        (ink, bounds)
    }

    pub(super) fn draw(&self, canvas: &Canvas, geometry: ArcGaugeGeometry, fill01: f32) {
        let path = self.path(geometry, fill01);
        if let Some(shadow) = &self.shadow {
            canvas.save();
            canvas.translate((shadow.distance, shadow.distance));
            canvas.draw_path(&path, &shadow.paint);
            canvas.restore();
        }
        canvas.draw_path(&path, &self.paint);
        let center = Point::new(geometry.center_x, geometry.center_y);
        canvas.draw_circle(center, self.hub_radius * HUB_CAP_RATIO, &self.cap_paint);
    }

    fn path(&self, geometry: ArcGaugeGeometry, fill01: f32) -> skia_safe::Path {
        let angle = tick_angle(geometry, fill01.clamp(0.0, 1.0));
        let direction = arc_point(0.0, 0.0, 1.0, angle);
        let normal = Point::new(-direction.y, direction.x);
        let center = Point::new(geometry.center_x, geometry.center_y);
        let at = |along: f32, across: f32| center + direction * along + normal * across;
        let tip_half_width = self.half_width * NEEDLE_TIP_WIDTH_RATIO;
        let mut path = PathBuilder::new();
        path.move_to(at(-self.tail, self.half_width * 0.6));
        path.line_to(at(0.0, self.half_width));
        path.line_to(at(self.length, tip_half_width));
        path.line_to(at(self.length, -tip_half_width));
        path.line_to(at(0.0, -self.half_width));
        path.line_to(at(-self.tail, -self.half_width * 0.6));
        path.close();
        path.add_circle(center, self.hub_radius, None);
        path.detach()
    }
}

/// Bounding box of the circular sector of `radius` that the needle sweeps,
/// optionally rotated by `rotation` degrees for the counterweight.
fn sector_bounds(geometry: ArcGaugeGeometry, radius: f32, rotation: f32) -> Rect {
    let center = Point::new(geometry.center_x, geometry.center_y);
    let start = geometry.start_angle + rotation;
    let end = start + geometry.sweep_angle;
    let (low, high) = (start.min(end), start.max(end));
    // Rect::join skips empty rectangles, so single points are accumulated by hand.
    let mut bounds = Rect::new(center.x, center.y, center.x, center.y);
    let mut include = |angle: f32| {
        let point = arc_point(center.x, center.y, radius, angle);
        bounds.left = bounds.left.min(point.x);
        bounds.top = bounds.top.min(point.y);
        bounds.right = bounds.right.max(point.x);
        bounds.bottom = bounds.bottom.max(point.y);
    };
    include(low);
    include(high);
    // Every axis direction inside the sweep is an extreme of the sector.
    let mut axis = (low / 90.0).ceil() * 90.0;
    while axis < high {
        include(axis);
        axis += 90.0;
    }
    bounds
}
