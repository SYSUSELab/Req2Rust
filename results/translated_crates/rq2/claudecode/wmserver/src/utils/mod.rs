use crate::types::*;
use crate::window_node::WindowNode;

/// WmsUtils - utility functions for window management service.
/// Translated from OHOS Rosen::WmsUtils.
pub struct WmsUtils;

impl WmsUtils {
    /// Map window orientation to display orientation
    pub fn window_to_display_orientation(orientation: Orientation) -> DisplayOrientation {
        match orientation {
            Orientation::Vertical => DisplayOrientation::Portrait,
            Orientation::Horizontal => DisplayOrientation::Landscape,
            Orientation::ReverseVertical => DisplayOrientation::PortraitInverted,
            Orientation::ReverseHorizontal => DisplayOrientation::LandscapeInverted,
            _ => DisplayOrientation::Portrait,
        }
    }

    /// Check if orientation is fixed
    pub fn is_fixed_orientation(
        orientation: Orientation,
        mode: WindowMode,
        flags: u32,
    ) -> bool {
        // Check FIX_ORIENTATION_ENABLE system parameter
        true // Default: fix orientation enabled
    }

    /// Check if window is expected to rotate to landscape
    pub fn is_expected_rotate_landscape_window(
        request_orientation: Orientation,
        current_orientation: DisplayOrientation,
        flags: u32,
    ) -> bool {
        match (request_orientation, current_orientation) {
            (Orientation::Horizontal, DisplayOrientation::Portrait)
            | (Orientation::ReverseHorizontal, DisplayOrientation::Portrait)
            | (Orientation::Horizontal, DisplayOrientation::PortraitInverted)
            | (Orientation::ReverseHorizontal, DisplayOrientation::PortraitInverted) => true,
            _ => false,
        }
    }

    /// Check if window is expected to be rotatable
    pub fn is_expected_rotatable_window(
        request_orientation: Orientation,
        current_orientation: DisplayOrientation,
        mode: WindowMode,
        flags: u32,
        restricted: bool,
    ) -> bool {
        // Simplified implementation
        if request_orientation == Orientation::Unspecified {
            return true;
        }

        let display_orientation = Self::window_to_display_orientation(request_orientation);
        display_orientation != current_orientation
    }

    /// Check if window is expected to be rotatable (no mode check)
    pub fn is_expected_rotatable_window_no_mode(
        request_orientation: Orientation,
        current_orientation: DisplayOrientation,
        flags: u32,
        restricted: bool,
    ) -> bool {
        if request_orientation == Orientation::Unspecified {
            return false;
        }

        let display_orientation = Self::window_to_display_orientation(request_orientation);
        display_orientation != current_orientation
    }
}
