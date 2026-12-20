//! Frame-content cache for the climb widget's raster surface.
use super::{
    format::{climb_content, ClimbContent},
    layout::{prepare_climb_layout, ClimbLayout},
    track::ClimbTrack,
    validation::{validate_climb, ValidatedClimb},
};
use crate::{
    activity::ActivitySampler,
    error::{WidgetError, WidgetResult},
    host::WidgetHost,
    model::scene::{
        validate_scene_presentation, ScenePresentationConfig, ValidatedScenePresentation,
    },
    render::preview::{render_tile, PreviewRasterScale, StaticRaster},
    render::text::FontResolver,
    widgets::value::{
        config::ValueConfig,
        preview::{TileBounds, WidgetGeometry, TEXT_COLOR_TYPE},
    },
};
use skia_safe::{Canvas, Point, Rect, Surface};

/// A composited export frame, reused while its content holds.
struct DrawnFrame {
    content: ClimbContent,
    raster: StaticRaster,
    bounds: Rect,
}

pub struct PreviewClimb {
    config: ValidatedClimb,
    scene: ValidatedScenePresentation,
    preview_raster_scale: PreviewRasterScale,
    layout: Option<ClimbLayout>,
    last_content: Option<ClimbContent>,
    drawn: Option<DrawnFrame>,
    surface: Option<Surface>,
    pub pixels: Vec<u8>,
    pub geometry: Vec<u8>,
    /// Scene bounds of the last rendered tile; absent until the first render.
    pub bounds: Option<TileBounds>,
    pub revision: u32,
}

fn track(activity: Option<&ActivitySampler>) -> Option<&ClimbTrack> {
    activity.map(ActivitySampler::climb_track)
}

impl PreviewClimb {
    pub fn new(
        widget: ValueConfig,
        scene: ScenePresentationConfig,
        raster_scale: PreviewRasterScale,
    ) -> WidgetResult<Self> {
        let config = validate_climb(widget, 0)?;
        let host = WidgetHost::from_scene(&scene, raster_scale)?;
        Ok(Self::from_validated(
            config,
            validate_scene_presentation(scene)?,
            &host,
        ))
    }

    pub fn from_validated(
        config: ValidatedClimb,
        scene: ValidatedScenePresentation,
        host: &WidgetHost,
    ) -> Self {
        Self {
            config,
            scene,
            preview_raster_scale: host.raster_scale,
            layout: None,
            last_content: None,
            drawn: None,
            surface: None,
            pixels: Vec::new(),
            geometry: Vec::new(),
            bounds: None,
            revision: 0,
        }
    }

    /// The content the frame at `second` draws; equal content draws identical pixels.
    pub fn frame_key(&self, activity: Option<&ActivitySampler>, second: f64) -> ClimbContent {
        climb_content(&self.config, track(activity), second)
    }

    /// A new activity brings other climbs.
    pub fn invalidate_activity(&mut self) {
        self.last_content = None;
        self.drawn = None;
    }

    fn layout(&mut self, fonts: &dyn FontResolver) -> WidgetResult<&ClimbLayout> {
        if self.layout.is_none() {
            self.layout = Some(prepare_climb_layout(&self.config, &self.scene, fonts)?);
        }
        Ok(self.layout.as_ref().expect("layout prepared"))
    }

    /// Scene rectangle a render at `second` draws into.
    pub fn layout_bounds(
        &mut self,
        activity: Option<&ActivitySampler>,
        second: f64,
        fonts: &dyn FontResolver,
    ) -> WidgetResult<TileBounds> {
        let content = self.frame_key(activity, second);
        Ok(self
            .layout(fonts)?
            .prepare_frame(track(activity), &content)?
            .bounds
            .into())
    }

    /// Draws the frame at `second` onto a host canvas in scene coordinates.
    pub fn draw(
        &mut self,
        canvas: &Canvas,
        activity: Option<&ActivitySampler>,
        second: f64,
        fonts: &dyn FontResolver,
    ) -> WidgetResult<TileBounds> {
        let content = self.frame_key(activity, second);
        if self.drawn.as_ref().map(|drawn| &drawn.content) != Some(&content) {
            let raster_scale = self.preview_raster_scale;
            let frame = self
                .layout(fonts)?
                .prepare_frame(track(activity), &content)?;
            let raster = StaticRaster::new(
                raster_scale,
                Point::default(),
                frame.bounds,
                TEXT_COLOR_TYPE,
                |canvas| {
                    frame.draw(canvas);
                    Ok(())
                },
            )?;
            self.drawn = Some(DrawnFrame {
                content,
                raster,
                bounds: frame.bounds,
            });
        }
        let drawn = self.drawn.as_ref().expect("climb frame drawn");
        drawn.raster.draw(canvas, None);
        Ok(drawn.bounds.into())
    }

    pub fn render(
        &mut self,
        activity: Option<&ActivitySampler>,
        second: f64,
        fonts: &dyn FontResolver,
    ) -> WidgetResult<()> {
        let content = self.frame_key(activity, second);
        if self.last_content.as_ref() == Some(&content) {
            return Ok(());
        }
        let frame = self
            .layout(fonts)?
            .prepare_frame(track(activity), &content)?;
        let (width, height, bounds) = render_tile(
            &mut self.surface,
            &mut self.pixels,
            TEXT_COLOR_TYPE,
            self.preview_raster_scale,
            frame.bounds,
            |canvas| {
                frame.draw(canvas);
                Ok(())
            },
        )?;
        let tile = TileBounds::from(bounds);
        self.geometry = serde_json::to_vec(&WidgetGeometry::new(
            tile,
            (width, height),
            self.preview_raster_scale.value(),
            frame.content_width,
            frame.content_bounds.into(),
        ))
        .map_err(|error| WidgetError::Render(error.to_string()))?;
        self.bounds = Some(tile);
        self.revision = self.revision.wrapping_add(1);
        self.last_content = Some(content);
        Ok(())
    }
}
