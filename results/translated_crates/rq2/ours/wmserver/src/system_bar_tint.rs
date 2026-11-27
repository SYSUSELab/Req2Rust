use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use crate::WMError;
use crate::window_node::{WindowNode, WindowNodeContainer};
use crate::display_group_controller::SysBarTint;
use crate::agent::SystemBarRegionTint;
use crate::agent::WindowManagerAgentController;
use crate::{WindowType, WindowMode, SystemBarProperty, Rect, Orientation};

// FIX_ORIENTATION_ENABLE: should be a system parameter in production; use const for now.
const FIX_ORIENTATION_ENABLE: bool = true;

fn default_system_bar_property() -> SystemBarProperty {
    SystemBarProperty {
        enable: true,
        background_color: 0xFF000000,
        content_color: 0xFFFFFFFF,
        enable_animation: false,
        setting_flag: 0,
    }
}

// C++ IsAboveSystemBarNode: priority > status_bar_priority && > navigation_bar_priority.
// Simplification: currently only InputMethodFloat is considered above; full zorder integration later.
fn is_above_system_bar_node(node: &WindowNode) -> bool {
    node.priority > crate::window_node::STATUS_BAR_PRIORITY && node.priority > crate::window_node::NAVIGATION_BAR_PRIORITY
}

fn is_split_immersive_node(node: &WindowNode) -> bool {
    matches!(node.property.mode, WindowMode::SplitPrimary | WindowMode::SplitSecondary) ||
        node.property.type_ == WindowType::DockSlide
}

// Equivalent of C++ DisplayOrientation for rotation check.
#[derive(PartialEq, Eq)]
enum DisplayOrientation {
    Portrait = 0,
    Landscape = 1,
    PortraitInverted = 2,
    LandscapeInverted = 3,
}

fn map_orientation_to_display_orientation(orientation: Orientation) -> Option<DisplayOrientation> {
    match orientation {
        Orientation::Portrait => Some(DisplayOrientation::Portrait),
        Orientation::Landscape => Some(DisplayOrientation::Landscape),
        Orientation::PortraitInverted => Some(DisplayOrientation::PortraitInverted),
        Orientation::LandscapeInverted => Some(DisplayOrientation::LandscapeInverted),
        _ => None, // Unspecified
    }
}

// Simplified version of C++ WmsUtils::IsExpectedRotateLandscapeWindow / IsExpectedRotatableWindow.
// The real code also checks FIX_ORIENTATION_ENABLE (assume true), WINDOW_FLAG_NEED_AVOID (1 << 6 guessed),
// a restricted mode, and the display's actual orientation.
fn is_expected_rotate_landscape_window(
    requested_orientation: Orientation,
    display_orientation: Orientation,
    flags: u32,
) -> bool {
    if !FIX_ORIENTATION_ENABLE {
        return false;
    }

    // Basic horizontal check
    if requested_orientation != Orientation::Landscape
        && requested_orientation != Orientation::LandscapeInverted
    {
        return false;
    }

    // WINDOW_FLAG_NEED_AVOID: if set, do not rotate (avoid area windows)
    const WINDOW_FLAG_NEED_AVOID: u32 = 1 << 6; // placeholder; real value from C++ WindowFlag
    if flags & WINDOW_FLAG_NEED_AVOID != 0 {
        return false;
    }

    // Map requested orientation to expected display orientation
    let expected_disp = match map_orientation_to_display_orientation(requested_orientation) {
        Some(d) => d,
        None => return false,
    };

    let current_disp = match map_orientation_to_display_orientation(display_orientation) {
        Some(d) => d,
        None => return false,
    };

    // If the display is already in the same orientation as requested, no rotation needed
    if expected_disp == current_disp {
        return false;
    }

    // Restricted mode (default true): only rotate when the difference is odd
    let restricted = true;
    if restricted {
        let diff = (expected_disp as i32) - (current_disp as i32);
        if diff.abs() % 2 == 0 {
            return false;
        }
    }

    true
}

pub fn get_expect_immersive_property(
    container: &WindowNodeContainer,
    display_id: u64,
    is_tile_layout: bool,
) -> (HashMap<WindowType, SystemBarProperty>, Option<Arc<Mutex<WindowNode>>>) {
    let mut sys_bar_props: HashMap<WindowType, SystemBarProperty> = HashMap::new();
    sys_bar_props.insert(WindowType::SystemBar, default_system_bar_property());
    sys_bar_props.insert(WindowType::NavigationBar, default_system_bar_property());

    let root_nodes = &container.root_nodes;
    let indices: Vec<usize> = if is_tile_layout {
        vec![0, 2]
    } else {
        vec![0, 1, 2]
    };

    for &idx in &indices {
        if idx >= root_nodes.len() {
            continue;
        }
        let root = &root_nodes[idx];
        let children = {
            let root_guard = match root.lock() {
                Ok(g) => g,
                Err(_) => continue,
            };
            root_guard.children.clone()
        };
        for child_arc in children.iter().rev() {
            let child = match child_arc.lock() {
                Ok(c) => c,
                Err(_) => continue,
            };
            if is_above_system_bar_node(&child) {
                continue;
            }
            if child.property.mode == WindowMode::Fullscreen
                && child.property.type_ != WindowType::Panel // WINDOW_TYPE_PANEL check
            {
                // Horizontal landscape: copy properties but disable all system bars
                let requested_orientation = child.property.orientation;
                let flags = child.property.flags;
                // TODO: get actual display orientation from DisplayGroupInfo; placeholder Portrait
                match crate::display_group_controller::get_global_display_info(display_id) {
                    Some(info) => {
                        let display_orientation = info.orientation;
                        if is_expected_rotate_landscape_window(requested_orientation, display_orientation, flags) {
                            for (&wt, prop) in &child.property.system_bar_properties {
                                if let Some(target) = sys_bar_props.get_mut(&wt) {
                                    *target = prop.clone();
                                    target.enable = false;
                                }
                            }
                            return (sys_bar_props, None); // triggerWindow is None as in C++
                        } else {
                            // Normal fullscreen immersive
                            for (&wt, prop) in &child.property.system_bar_properties {
                                if let Some(target) = sys_bar_props.get_mut(&wt) {
                                    *target = prop.clone();
                                }
                            }
                            return (sys_bar_props, Some(child_arc.clone()));
                        }
                    }
                    None => {
                        // When display info is missing, skip the rotate landscape check
                        // and just copy properties without disabling (same as normal fullscreen).
                        for (&wt, prop) in &child.property.system_bar_properties {
                            if let Some(target) = sys_bar_props.get_mut(&wt) {
                                *target = prop.clone();
                            }
                        }
                        return (sys_bar_props, Some(child_arc.clone()));
                    }
                }
            }
            if is_split_immersive_node(&child) {
                for (&wt, prop) in &child.property.system_bar_properties {
                    if let Some(target) = sys_bar_props.get_mut(&wt) {
                        *target = prop.clone();
                        target.enable = false;
                    }
                }
                return (sys_bar_props, Some(child_arc.clone()));
            }
        }
    }

    (sys_bar_props, None)
}

pub fn notify_if_system_bar_tint_changed(
    container: &WindowNodeContainer,
    display_id: u64,
    is_tile_layout: bool,
    sys_bar_tint_map: &mut HashMap<WindowType, SysBarTint>,
    agent_controller: &WindowManagerAgentController,
) -> WMError {
    let (expect_sys_bar_props, _trigger_window) =
        get_expect_immersive_property(container, display_id, is_tile_layout);

    let mut tints: Vec<SystemBarRegionTint> = Vec::new();
    for (&wt, tint_entry) in sys_bar_tint_map.iter_mut() {
        let expect_prop = expect_sys_bar_props
            .get(&wt)
            .cloned()
            .unwrap_or_else(default_system_bar_property);
        if tint_entry.prop == expect_prop {
            continue;
        }
        tint_entry.prop = expect_prop.clone();
        tints.push(SystemBarRegionTint {
            window_type: wt,
            property: expect_prop,
            rect: tint_entry.rect,
        });
    }
    if !tints.is_empty() {
        agent_controller.update_system_bar_region_tints(display_id, &tints);
    }
    WMError::OK
}

pub fn notify_if_system_bar_region_changed(
    display_id: u64,
    sys_bar_tint_map: &mut HashMap<WindowType, SysBarTint>,
    sys_bar_node_map: &HashMap<WindowType, Option<Arc<Mutex<WindowNode>>>>,
    agent_controller: &WindowManagerAgentController,
) -> WMError {
    let mut tints: Vec<SystemBarRegionTint> = Vec::new();
    for (&wt, tint_entry) in sys_bar_tint_map.iter_mut() {
        if let Some(Some(node_arc)) = sys_bar_node_map.get(&wt) {
            if let Ok(node) = node_arc.lock() {
                let new_region = Rect::new(
                    node.property.rect.x,
                    node.property.rect.y,
                    node.property.rect.width,
                    node.property.rect.height,
                );
                if tint_entry.rect == new_region {
                    continue;
                }
                tint_entry.rect = new_region;
                tints.push(SystemBarRegionTint {
                    window_type: wt,
                    property: tint_entry.prop.clone(),
                    rect: new_region,
                });
            }
        }
    }
    if !tints.is_empty() {
        agent_controller.update_system_bar_region_tints(display_id, &tints);
    }
    WMError::OK
}
