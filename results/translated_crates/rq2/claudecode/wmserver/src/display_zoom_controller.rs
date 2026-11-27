use crate::types::*;

/// DisplayZoomController - handles display zoom operations.
/// Translated from OHOS Rosen::DisplayZoomController.
pub struct DisplayZoomController {
    zoom_info: DisplayZoomInfo,
    skipped_window_types: Vec<WindowType>,
}

#[derive(Debug, Clone, Copy)]
pub struct DisplayZoomInfo {
    pub pivot_x: i32,
    pub pivot_y: i32,
    pub scale: f32,
    pub translate_x: i32,
    pub translate_y: i32,
}

impl Default for DisplayZoomInfo {
    fn default() -> Self {
        DisplayZoomInfo {
            pivot_x: 0,
            pivot_y: 0,
            scale: 1.0,
            translate_x: 0,
            translate_y: 0,
        }
    }
}

impl DisplayZoomController {
    pub fn new() -> Self {
        let skipped_types = vec![
            WindowType::NavigationBar,
            WindowType::InputMethodFloat,
        ];

        DisplayZoomController {
            zoom_info: DisplayZoomInfo::default(),
            skipped_window_types: skipped_types,
        }
    }

    pub fn set_anchor_and_scale(&mut self, x: i32, y: i32, scale: f32) {
        self.zoom_info.pivot_x = x;
        self.zoom_info.pivot_y = y;
        self.zoom_info.scale = scale;
    }

    pub fn set_anchor_offset(&mut self, delta_x: i32, delta_y: i32) {
        self.zoom_info.translate_x += delta_x;
        self.zoom_info.translate_y += delta_y;
    }

    pub fn off_window_zoom(&mut self) {
        self.zoom_info = DisplayZoomInfo::default();
    }

    pub fn update_all_windows_zoom_info(&self, _display_id: u64) {
        // Update zoom transforms for all windows on this display
    }

    pub fn update_window_zoom_info(&self, _window_id: u32) {
        // Update zoom transform for a specific window
    }

    pub fn is_type_skipped(&self, window_type: WindowType) -> bool {
        self.skipped_window_types.contains(&window_type)
    }
}
