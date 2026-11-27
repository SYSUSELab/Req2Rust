use crate::types::*;
use std::collections::HashMap;

/// WindowZorderPolicy - determines window priority based on type.
/// Translated from OHOS Rosen::WindowZorderPolicy.
#[derive(Debug)]
pub struct WindowZorderPolicy {
    window_priority_map: HashMap<WindowType, i32>,
}

impl WindowZorderPolicy {
    pub fn new() -> Self {
        let mut map = HashMap::new();
        // sub-window types
        map.insert(WindowType::Media, -1);
        map.insert(WindowType::AppSubWindow, 2);
        map.insert(WindowType::SystemSubWindow, 2);
        map.insert(WindowType::AppComponent, 2);
        // main window
        map.insert(WindowType::AppMainWindow, 1);
        // system-specific windows
        map.insert(WindowType::Wallpaper, 0);
        map.insert(WindowType::Desktop, 1);
        map.insert(WindowType::Dialog, 3);
        map.insert(WindowType::AppLaunching, 101);
        map.insert(WindowType::DockSlice, 1);
        map.insert(WindowType::Placeholder, 1);
        map.insert(WindowType::LauncherRecent, 102);
        map.insert(WindowType::LauncherDock, 103);
        map.insert(WindowType::IncomingCall, 104);
        map.insert(WindowType::SearchingBar, 105);
        map.insert(WindowType::SystemAlarmWindow, 106);
        map.insert(WindowType::Float, 107);
        map.insert(WindowType::SystemFloat, 107);
        map.insert(WindowType::GlobalSearch, 107);
        map.insert(WindowType::FloatCamera, 107);
        map.insert(WindowType::InputMethodFloat, 108);
        map.insert(WindowType::Toast, 109);
        map.insert(WindowType::StatusBar, 110);
        map.insert(WindowType::Panel, 111);
        map.insert(WindowType::VolumeOverlay, 112);
        map.insert(WindowType::NavigationBar, 113);
        map.insert(WindowType::Keyguard, 114);
        map.insert(WindowType::Screenshot, 117);
        map.insert(WindowType::VoiceInteraction, 117);
        map.insert(WindowType::DraggingEffect, 118);
        map.insert(WindowType::SystemToast, 119);
        map.insert(WindowType::Pointer, 120);
        map.insert(WindowType::BootAnimation, 121);
        map.insert(WindowType::FreezeDisplay, 122);
        map.insert(WindowType::ScreenControl, 123);

        WindowZorderPolicy {
            window_priority_map: map,
        }
    }

    pub fn get_window_priority(&self, window_type: WindowType) -> i32 {
        self.window_priority_map
            .get(&window_type)
            .copied()
            .unwrap_or(0)
    }
}

impl Default for WindowZorderPolicy {
    fn default() -> Self {
        WindowZorderPolicy::new()
    }
}
