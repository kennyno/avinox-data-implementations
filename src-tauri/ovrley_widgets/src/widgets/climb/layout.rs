//! Header, grade-colored profile of one climb, and the values line beneath it.
use super::{
    format::{ClimbContent, ClimbView},
    track::ClimbTrack,
    validation::ValidatedClimb,
    AREA_OPACITY, GAP_RATIO, MARKER_RADIUS_RATIO, PROGRESS_TICKS, VALUE_SEPARATOR,
};
use crate::{
    error::WidgetResult,
    model::{scene::ValidatedScenePresentation, standard_widgets::widget_font_weight},
    render::text::{
        measure_text_with_font, parse_color, resolve_font, rgba_color, FontResolver,
        ResolvedTextStyle,
    },
    widgets::{
        elevation::{
            grade::{band_shader, grade_runs, GRADE_COLUMN_PX, GRADE_SMOOTHING_COLUMNS},
            sampling::ProfileSample,
        },
        lap_timer::{frame::TextRun, LINE_HEIGHT_RATIO},
    },
};
use skia_safe::{Canvas, ClipOp, Font, Paint, PaintStyle, Path, PathBuilder, Point, Rect};

#[derive(Clone, Debug)]
pub struct ClimbLayout {
    config: ValidatedClimb,
    value_style: ResolvedTextStyle,
    label_style: ResolvedTextStyle,
    value_font: Font,
    label_font: Font,
    /// Profile box in scene coordinates.
    profile: Rect,
    values_top: f32,
    /// Header, profile and values of a typical frame; hidden frames keep it selectable.
    nominal: Rect,
    /// Shadow, text border and antialiasing margin around the content.
    padding: f32,
}

/// The grade-colored profile of one climb, in coordinates local to the profile box.
struct ProfileDrawing {
    area: Path,
    line: Path,
    paint: Paint,
    /// Ridden share of the profile width; absent ahead of the climb.
    ridden_width: Option<f32>,
    marker: Option<Point>,
}

pub struct ClimbFrame {
    runs: Vec<TextRun>,
    profile: Option<ProfileDrawing>,
    origin: Point,
    remaining_opacity: f32,
    marker_paint: Paint,
    marker_radius: f32,
    pub content_bounds: Rect,
    pub bounds: Rect,
    pub content_width: f32,
}

fn text_style(config: &ValidatedClimb, scene: &ValidatedScenePresentation) -> ResolvedTextStyle {
    let opacity = config.opacity;
    let size = config.font_size * scene.scale;
    ResolvedTextStyle {
        x: config.x,
        y: config.y,
        font_name: Some(config.font_name.clone()),
        font_size: size,
        font_weight: widget_font_weight(),
        italic: false,
        letter_spacing: 0.0,
        line_height: size * LINE_HEIGHT_RATIO,
        color: rgba_color(config.color, 1.0),
        opacity,
        shadow_color: (!scene.shadow_color.is_empty())
            .then(|| parse_color(&scene.shadow_color, opacity)),
        shadow_strength: scene.shadow_strength * scene.scale,
        shadow_distance: scene.shadow_distance * scene.scale,
        border_color: (!scene.border_color.is_empty())
            .then(|| parse_color(&scene.border_color, opacity)),
        border_thickness: scene.border_thickness * scene.scale,
        numerals: scene.numerals,
    }
}

fn hex(rgba: [u8; 4]) -> String {
    format!("#{:02x}{:02x}{:02x}", rgba[0], rgba[1], rgba[2])
}

pub fn prepare_climb_layout(
    config: &ValidatedClimb,
    scene: &ValidatedScenePresentation,
    fonts: &dyn FontResolver,
) -> WidgetResult<ClimbLayout> {
    let scale = scene.scale;
    let value_style = text_style(config, scene);
    let label_size = config.label_font_size * scale;
    let label_style = ResolvedTextStyle {
        font_name: Some(config.label_font_name.clone()),
        font_size: label_size,
        line_height: label_size * LINE_HEIGHT_RATIO,
        color: rgba_color(config.label_color, 1.0),
        ..value_style.clone()
    };
    let value_font = resolve_font(
        fonts,
        value_style.font_name.as_deref(),
        value_style.font_size,
    )?;
    let label_font = resolve_font(fonts, label_style.font_name.as_deref(), label_size)?;
    let gap = value_style.font_size * GAP_RATIO;
    let profile = Rect::from_xywh(
        config.x,
        config.y + label_style.line_height + gap,
        config.profile_width * scale,
        config.profile_height * scale,
    );
    let values_top = profile.bottom + gap;
    let nominal = Rect::new(
        config.x,
        config.y,
        profile.right,
        values_top + value_style.line_height,
    );
    let padding = value_style.shadow_distance.abs()
        + value_style.shadow_strength * 3.0
        + value_style.border_thickness
        + value_style.font_size * MARKER_RADIUS_RATIO
        + 2.0;
    Ok(ClimbLayout {
        config: config.clone(),
        value_style,
        label_style,
        value_font,
        label_font,
        profile,
        values_top,
        nominal,
        padding,
    })
}

impl ClimbLayout {
    fn run(
        &self,
        text: &str,
        left: f32,
        top: f32,
        style: &ResolvedTextStyle,
        font: &Font,
    ) -> WidgetResult<TextRun> {
        let width = measure_text_with_font(text, font, style.numerals).width;
        TextRun::cell(text, left + width, top, style, font)
    }

    fn outset(&self, content: Rect) -> Rect {
        let mut bounds = content;
        bounds.outset((self.padding, self.padding));
        Rect::new(
            bounds.left.floor(),
            bounds.top.floor(),
            bounds.right.ceil(),
            bounds.bottom.ceil(),
        )
    }

    /// The frame drawing `content` from `track`.
    pub fn prepare_frame(
        &self,
        track: Option<&ClimbTrack>,
        content: &ClimbContent,
    ) -> WidgetResult<ClimbFrame> {
        let mut marker_paint = Paint::default();
        marker_paint.set_anti_alias(true);
        marker_paint.set_color(rgba_color(self.config.color, self.config.opacity));
        let mut frame = ClimbFrame {
            runs: Vec::new(),
            profile: None,
            origin: Point::new(self.profile.left, self.profile.top),
            remaining_opacity: self.config.remaining_opacity,
            marker_paint,
            marker_radius: self.value_style.font_size * MARKER_RADIUS_RATIO,
            content_bounds: self.nominal,
            bounds: self.outset(self.nominal),
            content_width: self.nominal.width(),
        };
        let (ClimbContent::Shown(view), Some(track)) = (content, track) else {
            return Ok(frame);
        };
        let label = if view.riding {
            &self.config.label
        } else {
            &self.config.next_label
        };
        let label = label.to_uppercase();
        let gap = self.value_style.font_size * GAP_RATIO;
        let mut left = self.config.x;
        if !label.trim().is_empty() {
            let run = self.run(
                &label,
                left,
                self.config.y,
                &self.label_style,
                &self.label_font,
            )?;
            left = run.right + gap;
            frame.runs.push(run);
        }
        frame.runs.push(self.run(
            &view.header,
            left,
            self.config.y,
            &self.label_style,
            &self.label_font,
        )?);
        frame.runs.push(self.run(
            &view.values.join(VALUE_SEPARATOR),
            self.config.x,
            self.values_top,
            &self.value_style,
            &self.value_font,
        )?);
        frame.profile = self.profile_drawing(track, view)?;

        let mut content_bounds = self.profile;
        let mut bounds = self.outset(self.profile);
        for run in &frame.runs {
            content_bounds.join(run.content);
            bounds.join(run.bounds);
        }
        frame.content_width = content_bounds.width();
        frame.content_bounds = content_bounds;
        frame.bounds = Rect::new(
            bounds.left.floor(),
            bounds.top.floor(),
            bounds.right.ceil(),
            bounds.bottom.ceil(),
        );
        Ok(frame)
    }

    fn profile_drawing(
        &self,
        track: &ClimbTrack,
        view: &ClimbView,
    ) -> WidgetResult<Option<ProfileDrawing>> {
        let climb = &track.climbs[view.index];
        let points = track.climb_points(climb);
        if points.len() < 2 {
            return Ok(None);
        }
        let (width, height) = (self.profile.width(), self.profile.height());
        let low = points
            .iter()
            .map(|p| p.altitude)
            .fold(f64::INFINITY, f64::min);
        let high = points
            .iter()
            .map(|p| p.altitude)
            .fold(f64::NEG_INFINITY, f64::max);
        let range = (high - low).max(1.0);
        let share =
            |distance: f64| ((distance - climb.start_distance) / climb.length()).clamp(0.0, 1.0);
        let at = |distance: f64, altitude: f64| {
            Point::new(
                share(distance) as f32 * width,
                height - ((altitude - low) / range) as f32 * height,
            )
        };
        let mut line = PathBuilder::new();
        let mut area = PathBuilder::new();
        area.move_to((at(points[0].distance, points[0].altitude).x, height));
        for (index, point) in points.iter().enumerate() {
            let location = at(point.distance, point.altitude);
            if index == 0 {
                line.move_to(location);
            } else {
                line.line_to(location);
            }
            area.line_to(location);
        }
        let last = points[points.len() - 1];
        area.line_to((at(last.distance, last.altitude).x, height));
        area.close();

        let samples: Vec<ProfileSample> = points
            .iter()
            .map(|point| ProfileSample {
                progress01: share(point.distance) as f32,
                elevation: point.altitude,
                elapsed_fraction: 0.0,
                grade: point.grade,
            })
            .collect();
        let runs = grade_runs(
            &samples,
            &self.config.grade_bands,
            GRADE_COLUMN_PX / self.config.profile_width,
            GRADE_SMOOTHING_COLUMNS,
        );
        let mut paint = Paint::default();
        paint.set_anti_alias(true);
        paint.set_shader(band_shader(
            &runs,
            &self.config.grade_bands,
            &hex(self.config.color),
            width,
        )?);
        paint.set_alpha_f(self.config.opacity);

        let (ridden_width, marker) = if view.riding {
            let ridden = view.ticks as f32 / PROGRESS_TICKS as f32 * width;
            let distance = climb.start_distance + f64::from(ridden / width) * climb.length();
            let after = points
                .partition_point(|point| point.distance < distance)
                .clamp(1, points.len() - 1);
            let (a, b) = (points[after - 1], points[after]);
            let t = if b.distance > a.distance {
                (distance - a.distance) / (b.distance - a.distance)
            } else {
                0.0
            };
            let altitude = a.altitude + (b.altitude - a.altitude) * t.clamp(0.0, 1.0);
            (Some(ridden), Some(at(distance, altitude)))
        } else {
            (None, None)
        };
        Ok(Some(ProfileDrawing {
            area: area.detach(),
            line: line.detach(),
            paint,
            ridden_width,
            marker,
        }))
    }
}

impl ClimbFrame {
    pub fn draw(&self, canvas: &Canvas) {
        if let Some(profile) = &self.profile {
            canvas.save();
            canvas.translate(self.origin);
            let draw = |canvas: &Canvas, opacity: f32| {
                let mut area = profile.paint.clone();
                area.set_alpha_f(profile.paint.alpha_f() * opacity * AREA_OPACITY);
                canvas.draw_path(&profile.area, &area);
                let mut line = profile.paint.clone();
                line.set_alpha_f(profile.paint.alpha_f() * opacity);
                line.set_style(PaintStyle::Stroke);
                line.set_stroke_width(self.marker_radius * 0.5);
                canvas.draw_path(&profile.line, &line);
            };
            match profile.ridden_width {
                Some(ridden) => {
                    let bounds = profile
                        .area
                        .bounds()
                        .with_outset((self.marker_radius, self.marker_radius));
                    canvas.save();
                    canvas.clip_rect(
                        Rect::new(bounds.left, bounds.top, ridden, bounds.bottom),
                        ClipOp::Intersect,
                        true,
                    );
                    draw(canvas, 1.0);
                    canvas.restore();
                    canvas.save();
                    canvas.clip_rect(
                        Rect::new(ridden, bounds.top, bounds.right, bounds.bottom),
                        ClipOp::Intersect,
                        true,
                    );
                    draw(canvas, self.remaining_opacity);
                    canvas.restore();
                }
                None => draw(canvas, self.remaining_opacity),
            }
            if let Some(marker) = profile.marker {
                canvas.draw_circle(marker, self.marker_radius, &self.marker_paint);
            }
            canvas.restore();
        }
        for run in &self.runs {
            run.draw(canvas);
        }
    }
}
