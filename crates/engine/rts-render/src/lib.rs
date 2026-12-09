//! Shared 2D rendering primitives for both game variants and the map editor.
//!
//! The first backend uses egui's painter, which is GPU-backed by eframe/wgpu in
//! native applications. Simulation state is deliberately not owned here.

use egui::{
    Color32, CornerRadius, Painter, PointerButton, Pos2, Rect, Response, Sense, Stroke,
    StrokeKind, Vec2,
};
use map_editor_model::MapDocument;
use rts_core::CellCoord;

/// Simple affine camera retained for callers that need a screen-space origin.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Camera2d {
    pub origin: Vec2,
    pub zoom: f32,
}

impl Default for Camera2d {
    fn default() -> Self {
        Self {
            origin: Vec2::ZERO,
            zoom: 1.0,
        }
    }
}

impl Camera2d {
    pub fn world_to_screen(self, world: Vec2) -> Vec2 {
        self.origin + world * self.zoom
    }

    pub fn screen_to_world(self, screen: Vec2) -> Vec2 {
        (screen - self.origin) / self.zoom.max(0.001)
    }

    pub fn set_zoom(&mut self, zoom: f32) {
        if zoom.is_finite() {
            self.zoom = zoom.clamp(0.25, 8.0);
        }
    }

    /// Changes zoom while keeping the world point under screen_anchor stationary.
    pub fn set_zoom_around(&mut self, zoom: f32, screen_anchor: Vec2) -> bool {
        if !zoom.is_finite()
            || !screen_anchor.x.is_finite()
            || !screen_anchor.y.is_finite()
        {
            return false;
        }

        let next_zoom = zoom.clamp(0.25, 8.0);
        if (next_zoom - self.zoom).abs() <= f32::EPSILON {
            return false;
        }

        let world_anchor = self.screen_to_world(screen_anchor);
        self.zoom = next_zoom;
        self.origin = screen_anchor - world_anchor * self.zoom;
        true
    }

    pub fn pan_by(&mut self, screen_delta: Vec2) -> bool {
        if !screen_delta.x.is_finite() || !screen_delta.y.is_finite() {
            return false;
        }
        self.origin += screen_delta;
        true
    }
}

/// Source-derived map viewport camera.
///
/// MapPanel stores a map-space camera rectangle whose aspect ratio matches the
/// client area. Zoom is an integer level (1 through 8 by default). Wheel zoom
/// changes by the configured step and preserves the map point under the cursor.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MapCamera {
    bounds: Rect,
    map_size: Vec2,
    viewport_size: Vec2,
    zoom: i32,
    min_zoom: i32,
    max_zoom: i32,
    zoom_step: i32,
    initialized: bool,
}

impl Default for MapCamera {
    fn default() -> Self {
        Self {
            bounds: Rect::from_min_size(Pos2::ZERO, Vec2::splat(1.0)),
            map_size: Vec2::ZERO,
            viewport_size: Vec2::ZERO,
            zoom: 1,
            min_zoom: 1,
            max_zoom: 8,
            zoom_step: 1,
            initialized: false,
        }
    }
}

impl MapCamera {
    pub const fn zoom(&self) -> i32 {
        self.zoom
    }

    pub const fn zoom_limits(&self) -> (i32, i32) {
        (self.min_zoom, self.max_zoom)
    }

    pub const fn zoom_step(&self) -> i32 {
        self.zoom_step
    }

    /// Validates and updates the source-style minimum/maximum zoom range.
    pub fn set_zoom_limits(&mut self, min_zoom: i32, max_zoom: i32) -> bool {
        if min_zoom <= 0 || max_zoom < min_zoom {
            return false;
        }

        self.min_zoom = min_zoom;
        self.max_zoom = max_zoom;
        self.set_zoom_preserving_origin(self.zoom.clamp(min_zoom, max_zoom));
        true
    }

    /// Sets the zoom increment. The current level is rounded down to a multiple
    /// of the increment, matching the original ZoomStep property semantics.
    pub fn set_zoom_step(&mut self, zoom_step: i32) -> bool {
        if zoom_step <= 0 {
            return false;
        }

        self.zoom_step = zoom_step;
        let rounded = (self.zoom / zoom_step) * zoom_step;
        self.set_zoom_preserving_origin(rounded.clamp(self.min_zoom, self.max_zoom));
        true
    }

    /// Recomputes the camera bounds after a map or viewport size change.
    ///
    /// On the first update the map is centered on axes where the viewport's
    /// fitted camera is larger than the map. Subsequent updates preserve the
    /// current map-space origin where possible, then clamp it to valid bounds.
    pub fn update(&mut self, map_size: Vec2, viewport_size: Vec2) -> bool {
        if !valid_size(map_size) || !valid_size(viewport_size) {
            return false;
        }

        if self.initialized
            && self.map_size == map_size
            && self.viewport_size == viewport_size
        {
            return false;
        }

        let location = if self.initialized {
            self.bounds.min.to_vec2()
        } else {
            Vec2::ZERO
        };

        self.map_size = map_size;
        self.viewport_size = viewport_size;
        self.recalculate_bounds(location);
        self.initialized = true;
        true
    }

    /// Sets an absolute zoom level while preserving the map coordinate under
    /// the cursor's viewport-local position.
    pub fn set_zoom_at(&mut self, zoom: i32, local_anchor: Pos2) -> bool {
        if !self.initialized
            || !local_anchor.x.is_finite()
            || !local_anchor.y.is_finite()
        {
            return false;
        }

        let next_zoom = zoom.clamp(self.min_zoom, self.max_zoom);
        if next_zoom == self.zoom {
            return false;
        }

        let anchor_fraction = Vec2::new(
            (local_anchor.x / self.viewport_size.x).clamp(0.0, 1.0),
            (local_anchor.y / self.viewport_size.y).clamp(0.0, 1.0),
        );
        let old_size = self.bounds.size();
        let anchor_world = self.bounds.min.to_vec2() + component_mul(old_size, anchor_fraction);

        self.zoom = next_zoom;
        let next_size = self.visible_size();
        let next_location = anchor_world - component_mul(next_size, anchor_fraction);
        self.recalculate_bounds(next_location);
        true
    }

    /// Applies one configured zoom step in the direction of the wheel.
    ///
    /// The original WinForms handler uses Math.Sign(e.Delta), so wheel
    /// magnitude is intentionally ignored.
    pub fn zoom_by_wheel(&mut self, wheel_delta: f32, local_anchor: Pos2) -> bool {
        if !wheel_delta.is_finite() || wheel_delta == 0.0 {
            return false;
        }

        let direction = if wheel_delta > 0.0 { 1 } else { -1 };
        self.set_zoom_at(self.zoom + direction * self.zoom_step, local_anchor)
    }

    /// Moves the camera opposite the pointer drag, matching image panning.
    pub fn pan_by_screen(&mut self, screen_delta: Vec2) -> bool {
        if !self.initialized
            || !screen_delta.x.is_finite()
            || !screen_delta.y.is_finite()
        {
            return false;
        }

        let bounds_size = self.bounds.size();
        let world_delta = Vec2::new(
            -screen_delta.x * bounds_size.x / self.viewport_size.x,
            -screen_delta.y * bounds_size.y / self.viewport_size.y,
        );
        let next_location = self.bounds.min.to_vec2() + world_delta;
        self.recalculate_bounds(next_location);
        true
    }

    /// Converts a map-space point to global screen coordinates inside viewport.
    pub fn world_to_screen(&self, viewport: Rect, world: Pos2) -> Option<Pos2> {
        if !self.initialized || !valid_rect(viewport) {
            return None;
        }

        let bounds = self.bounds;
        Some(Pos2::new(
            viewport.left() + (world.x - bounds.left()) * viewport.width() / bounds.width(),
            viewport.top() + (world.y - bounds.top()) * viewport.height() / bounds.height(),
        ))
    }

    /// Converts a global screen point to map-space coordinates.
    pub fn screen_to_world(&self, viewport: Rect, screen: Pos2) -> Option<Pos2> {
        if !self.initialized || !valid_rect(viewport) {
            return None;
        }

        let bounds = self.bounds;
        Some(Pos2::new(
            bounds.left() + (screen.x - viewport.left()) * bounds.width() / viewport.width(),
            bounds.top() + (screen.y - viewport.top()) * bounds.height() / viewport.height(),
        ))
    }

    pub fn visible_world_bounds(&self) -> Option<Rect> {
        self.initialized.then_some(self.bounds)
    }

    fn set_zoom_preserving_origin(&mut self, zoom: i32) {
        if self.zoom == zoom {
            return;
        }
        self.zoom = zoom;
        if self.initialized {
            self.recalculate_bounds(self.bounds.min.to_vec2());
        }
    }

    fn visible_size(&self) -> Vec2 {
        let map_aspect = self.map_size.x / self.map_size.y;
        let viewport_aspect = self.viewport_size.x / self.viewport_size.y;

        if viewport_aspect > map_aspect {
            let height = self.map_size.y / self.zoom as f32;
            Vec2::new(height * viewport_aspect, height)
        } else {
            let width = self.map_size.x / self.zoom as f32;
            Vec2::new(width, width / viewport_aspect)
        }
    }

    fn recalculate_bounds(&mut self, location: Vec2) {
        let size = self.visible_size();
        let left = clamp_camera_axis(location.x, self.map_size.x, size.x);
        let top = clamp_camera_axis(location.y, self.map_size.y, size.y);
        self.bounds = Rect::from_min_size(Pos2::new(left, top), size);
    }
}

fn valid_size(size: Vec2) -> bool {
    size.x.is_finite() && size.y.is_finite() && size.x > 0.0 && size.y > 0.0
}

fn valid_rect(rect: Rect) -> bool {
    valid_size(rect.size())
}

fn component_mul(left: Vec2, right: Vec2) -> Vec2 {
    Vec2::new(left.x * right.x, left.y * right.y)
}

fn clamp_camera_axis(location: f32, map_extent: f32, view_extent: f32) -> f32 {
    if view_extent < map_extent {
        location.clamp(0.0, map_extent - view_extent)
    } else {
        (map_extent - view_extent) * 0.5
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RenderPalette {
    pub clear: Color32,
    pub ground: Color32,
    pub terrain: Color32,
    pub overlay: Color32,
    pub template: Color32,
    pub smudge: Color32,
    pub grid: Color32,
    pub selection: Color32,
}

impl Default for RenderPalette {
    fn default() -> Self {
        Self {
            clear: Color32::from_rgb(17, 25, 22),
            ground: Color32::from_rgb(67, 91, 57),
            terrain: Color32::from_rgb(94, 111, 63),
            overlay: Color32::from_rgb(137, 117, 76),
            template: Color32::from_rgb(119, 123, 116),
            smudge: Color32::from_rgb(75, 68, 56),
            grid: Color32::from_rgba_unmultiplied(12, 18, 14, 100),
            selection: Color32::YELLOW,
        }
    }
}

pub struct MapCanvas {
    /// Base map-space pixels occupied by one logical map cell at zoom level 1.
    pub cell_size: f32,
    pub selected: Option<CellCoord>,
    pub show_grid: bool,
    pub palette: RenderPalette,
    pub camera: MapCamera,
}

impl Default for MapCanvas {
    fn default() -> Self {
        Self {
            cell_size: 20.0,
            selected: None,
            show_grid: true,
            palette: RenderPalette::default(),
            camera: MapCamera::default(),
        }
    }
}

impl MapCanvas {
    /// Allocate a viewport, render only visible cells, and return the clicked cell.
    ///
    /// The middle mouse button pans the camera. The wheel changes the integer
    /// zoom while preserving the map point under the pointer. Primary dragging
    /// continues to report cells for painting tools.
    pub fn show(&mut self, ui: &mut egui::Ui, map: &MapDocument) -> (Response, Option<CellCoord>) {
        let available = ui.available_size_before_wrap();
        let viewport_size = Vec2::new(
            finite_extent(available.x),
            finite_extent(available.y),
        );
        let (rect, response) = ui.allocate_exact_size(viewport_size, Sense::click_and_drag());

        let cell_size = self.cell_size.clamp(4.0, 64.0);
        let dimensions = map.dimensions();
        let map_size = Vec2::new(
            dimensions.width() as f32 * cell_size,
            dimensions.height() as f32 * cell_size,
        );
        self.camera.update(map_size, rect.size());

        let (pointer_position, wheel_delta, middle_down, pointer_delta) = ui.input(|input| {
            (
                input.pointer.hover_pos(),
                input.raw_scroll_delta.y,
                input.pointer.button_down(PointerButton::Middle),
                input.pointer.delta(),
            )
        });

        let mut camera_changed = false;
        if response.hovered() {
            if let Some(pointer_position) = pointer_position {
                let local_pointer = pointer_position - rect.min;
                let local_anchor = Pos2::new(local_pointer.x, local_pointer.y);
                if wheel_delta.abs() > f32::EPSILON {
                    camera_changed |= self.camera.zoom_by_wheel(wheel_delta, local_anchor);
                }
                if middle_down && pointer_delta != Vec2::ZERO {
                    camera_changed |= self.camera.pan_by_screen(pointer_delta);
                }
            }
        }
        if camera_changed {
            ui.ctx().request_repaint();
        }

        let painter = ui.painter_at(rect).with_clip_rect(rect);
        painter.rect_filled(rect, CornerRadius::ZERO, self.palette.clear);
        self.paint_cells(&painter, rect, map, cell_size);

        if let Some(selected) = self.selected {
            if let Some(selected_rect) = map_cell_screen_rect(
                &self.camera,
                rect,
                selected,
                cell_size,
            ) {
                painter.rect_stroke(
                    selected_rect.shrink(1.0),
                    CornerRadius::ZERO,
                    Stroke::new(2.0, self.palette.selection),
                    StrokeKind::Inside,
                );
            }
        }

        let clicked = if response.clicked() || response.dragged() {
            response.interact_pointer_pos().and_then(|position| {
                let world = self.camera.screen_to_world(rect, position)?;
                let x = (world.x / cell_size).floor();
                let y = (world.y / cell_size).floor();
                if x >= 0.0
                    && y >= 0.0
                    && x < dimensions.width() as f32
                    && y < dimensions.height() as f32
                {
                    Some(CellCoord::new(x as u16, y as u16))
                } else {
                    None
                }
            })
        } else {
            None
        };

        (response, clicked)
    }

    fn paint_cells(
        &self,
        painter: &Painter,
        viewport: Rect,
        map: &MapDocument,
        cell_size: f32,
    ) {
        let dimensions = map.dimensions();
        let Some(visible) = self.camera.visible_world_bounds() else {
            return;
        };

        let start_x = (visible.left() / cell_size)
            .floor()
            .clamp(0.0, dimensions.width() as f32) as u16;
        let end_x = (visible.right() / cell_size)
            .ceil()
            .clamp(0.0, dimensions.width() as f32) as u16;
        let start_y = (visible.top() / cell_size)
            .floor()
            .clamp(0.0, dimensions.height() as f32) as u16;
        let end_y = (visible.bottom() / cell_size)
            .ceil()
            .clamp(0.0, dimensions.height() as f32) as u16;

        for y in start_y..end_y {
            for x in start_x..end_x {
                let coordinate = CellCoord::new(x, y);
                let Some(layers) = map.cell(coordinate) else {
                    continue;
                };
                let color = if layers.template.is_some() {
                    self.palette.template
                } else if layers.overlay.is_some() {
                    self.palette.overlay
                } else if layers.smudge.is_some() {
                    self.palette.smudge
                } else if layers.terrain.is_some() {
                    self.palette.terrain
                } else {
                    self.palette.ground
                };

                let Some(cell) = map_cell_screen_rect(
                    &self.camera,
                    viewport,
                    coordinate,
                    cell_size,
                ) else {
                    continue;
                };
                painter.rect_filled(cell, CornerRadius::ZERO, color);
                if self.show_grid {
                    painter.rect_stroke(
                        cell,
                        CornerRadius::ZERO,
                        Stroke::new(0.5, self.palette.grid),
                        StrokeKind::Inside,
                    );
                }
            }
        }
    }
}

fn finite_extent(value: f32) -> f32 {
    if value.is_finite() {
        value.max(80.0)
    } else {
        80.0
    }
}

fn map_cell_screen_rect(
    camera: &MapCamera,
    viewport: Rect,
    cell: CellCoord,
    cell_size: f32,
) -> Option<Rect> {
    let map_min = Pos2::new(cell.x as f32 * cell_size, cell.y as f32 * cell_size);
    let map_max = Pos2::new(
        (cell.x as f32 + 1.0) * cell_size,
        (cell.y as f32 + 1.0) * cell_size,
    );
    Some(Rect::from_min_max(
        camera.world_to_screen(viewport, map_min)?,
        camera.world_to_screen(viewport, map_max)?,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_camera() -> (MapCamera, Rect) {
        let viewport = Rect::from_min_size(
            Pos2::new(30.0, 50.0),
            Vec2::new(400.0, 300.0),
        );
        let mut camera = MapCamera::default();
        assert!(camera.update(Vec2::new(1_000.0, 500.0), viewport.size()));
        (camera, viewport)
    }

    fn approximately_equal(left: Pos2, right: Pos2) -> bool {
        (left.x - right.x).abs() < 0.001 && (left.y - right.y).abs() < 0.001
    }

    #[test]
    fn affine_camera_zoom_is_clamped_and_round_trips() {
        let mut camera = Camera2d::default();
        camera.set_zoom(100.0);
        assert_eq!(camera.zoom, 8.0);
        let point = Vec2::new(12.0, 19.0);
        assert_eq!(camera.screen_to_world(camera.world_to_screen(point)), point);
    }

    #[test]
    fn affine_camera_anchor_stays_fixed_during_zoom() {
        let mut camera = Camera2d::default();
        let anchor = Vec2::new(70.0, 90.0);
        let world = camera.screen_to_world(anchor);
        assert!(camera.set_zoom_around(2.0, anchor));
        assert_eq!(camera.world_to_screen(world), anchor);
    }

    #[test]
    fn map_camera_world_screen_transforms_round_trip() {
        let (camera, viewport) = test_camera();
        let world = Pos2::new(412.5, 211.0);
        let screen = camera.world_to_screen(viewport, world).expect("camera is initialized");
        let round_trip = camera
            .screen_to_world(viewport, screen)
            .expect("camera is initialized");
        assert!(approximately_equal(round_trip, world));
    }

    #[test]
    fn map_camera_zoom_preserves_the_map_point_under_the_cursor() {
        let (mut camera, viewport) = test_camera();
        let local_anchor = Pos2::new(180.0, 120.0);
        let screen_anchor = viewport.min + local_anchor.to_vec2();
        let before = camera
            .screen_to_world(viewport, screen_anchor)
            .expect("camera is initialized");

        assert!(camera.set_zoom_at(4, local_anchor));

        let after = camera
            .screen_to_world(viewport, screen_anchor)
            .expect("camera is initialized");
        assert!(approximately_equal(before, after));
    }

    #[test]
    fn wheel_zoom_uses_only_the_sign_and_respects_zoom_limits_and_step() {
        let (mut camera, _) = test_camera();
        let anchor = Pos2::new(200.0, 150.0);

        assert!(camera.zoom_by_wheel(240.0, anchor));
        assert_eq!(camera.zoom(), 2);
        assert!(camera.zoom_by_wheel(-120.0, anchor));
        assert_eq!(camera.zoom(), 1);

        assert!(camera.set_zoom_limits(2, 6));
        assert_eq!(camera.zoom(), 2);
        assert!(camera.set_zoom_step(2));
        assert!(camera.zoom_by_wheel(1.0, anchor));
        assert_eq!(camera.zoom(), 4);
        assert!(camera.set_zoom_at(6, anchor));
        assert!(!camera.zoom_by_wheel(1.0, anchor));
        assert_eq!(camera.zoom(), 6);
        assert_eq!(camera.zoom_limits(), (2, 6));
    }

    #[test]
    fn map_camera_rejects_invalid_zoom_configuration_and_sizes() {
        let mut camera = MapCamera::default();
        assert!(!camera.set_zoom_limits(0, 8));
        assert!(!camera.set_zoom_limits(8, 1));
        assert!(!camera.set_zoom_step(0));
        assert!(!camera.update(Vec2::ZERO, Vec2::new(100.0, 100.0)));
        assert!(camera.visible_world_bounds().is_none());
    }

    #[test]
    fn middle_drag_pan_moves_the_camera_and_keeps_it_clamped() {
        let (mut camera, _) = test_camera();
        assert!(camera.set_zoom_at(4, Pos2::new(200.0, 150.0)));
        let before = camera.visible_world_bounds().expect("camera is initialized");
        assert!(camera.pan_by_screen(Vec2::new(20.0, 0.0)));
        let after = camera.visible_world_bounds().expect("camera is initialized");
        assert!(after.left() < before.left());
        assert!(after.left() >= 0.0);
        assert!(after.right() <= 1_000.0);
    }
}
