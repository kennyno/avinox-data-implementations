//! Uniform resizing: text, profile and gaps scale together with the opposite visible corner fixed.
use super::{format::climb_content, layout::prepare_climb_layout, validation::validate_climb};
use crate::{
    activity::ActivitySampler,
    error::WidgetResult,
    model::scene::{validate_scene_presentation, ScenePresentationConfig},
    render::text::FontResolver,
    widgets::value::config::ValueConfig,
};
use serde::Serialize;

#[derive(Serialize)]
pub struct ResizeUpdate {
    pub x: f32,
    pub y: f32,
    pub font_size: f32,
    pub label_font_size: f32,
    pub profile_width: f32,
    pub profile_height: f32,
}

#[allow(clippy::too_many_arguments)]
pub fn resize_climb(
    widget: ValueConfig,
    scene: ScenePresentationConfig,
    factor: f32,
    fixed: [f32; 2],
    point: [f32; 2],
    activity: Option<&ActivitySampler>,
    second: f64,
    fonts: &dyn FontResolver,
) -> WidgetResult<ResizeUpdate> {
    let mut config = validate_climb(widget, 0)?;
    let scene = validate_scene_presentation(scene)?;
    // The font clamp bounds the factor every other dimension follows, so proportions hold.
    let font_size = (config.font_size * factor).clamp(8.0, 400.0);
    let factor = font_size / config.font_size;
    config.font_size = font_size;
    config.label_font_size *= factor;
    config.profile_width *= factor;
    config.profile_height *= factor;
    let track = activity.map(ActivitySampler::climb_track);
    let content = climb_content(&config, track, second);
    let bounds = prepare_climb_layout(&config, &scene, fonts)?
        .prepare_frame(track, &content)?
        .bounds;
    Ok(ResizeUpdate {
        x: config.x + point[0] - (bounds.left + bounds.width() * fixed[0]),
        y: config.y + point[1] - (bounds.top + bounds.height() * fixed[1]),
        font_size: config.font_size,
        label_font_size: config.label_font_size,
        profile_width: config.profile_width,
        profile_height: config.profile_height,
    })
}
