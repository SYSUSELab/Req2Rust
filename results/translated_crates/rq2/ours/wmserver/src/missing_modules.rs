// Stub implementations for external dependencies not yet available in this crate.
// These are minimal placeholders to allow compilation; they must be replaced with
// real implementations from OHOS subsystems before this module is production-ready.

use crate::{Rect, WindowType, SystemBarProperty, Orientation, WMError};
use crate::window_node::WindowNode;
use std::path::{PathBuf, Path};

pub fn get_config_path(relative: &str) -> Option<PathBuf> {
    // In production, this would call the system to get the config directory.
    // For now, assume the file exists in the current working directory.
    let path = Path::new(relative);
    if path.exists() {
        Some(path.to_path_buf())
    } else {
        None
    }
}

pub mod screen_lock {
    pub fn is_locked() -> bool {
        false
    }
}

pub mod dock {
    pub fn notify_window_state_change(_window_id: u32, _is_floating: bool) {
    }
}

pub mod window_utils {
    pub fn minimize_other_app_windows(_window_id: u32) {
    }

    pub fn set_aspect_ratio(_window_id: u32, _ratio: f32) {
    }
}

pub mod config {
    pub fn get_api_version() -> u32 {
        0
    }
}

pub mod window_helper {
    use crate::Rect;

    pub fn calculate_touch_hot_areas(
        _rect: Rect,
        hot_areas: &[Rect],
    ) -> Result<(Vec<Rect>, Vec<Rect>), ()> {
        Ok((hot_areas.to_vec(), hot_areas.to_vec()))
    }
}

pub mod utils {
    use crate::window_node::WindowNode;

    pub fn is_window_rotatable(_node: &WindowNode) -> bool {
        false
    }
}

pub mod display_manager {
    use crate::Orientation;

    pub fn set_orientation(_window_id: u32, _orientation: Orientation) {
    }

    pub fn get_all_display_ids() -> Vec<u64> {
        vec![0] // stub: return a default display for build/test
    }

    pub fn get_screen_group_id_by_display_id(display_id: u64) -> u64 {
        display_id // stub: assume one-to-one mapping
    }

    pub fn get_default_display_id() -> u64 {
        0 // stub: return default display id
    }
}
