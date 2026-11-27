pub use crate::*;

// 定义窗口布局策略接口以及级联、平铺等具体实现。

use crate::{Rect, WindowMode, WindowSizeChangeReason, WindowType};
use crate::window_node::WindowNode;
use crate::minimize_app::{MinimizeApp, MinimizeReason};
use crate::starting_window::WINDOW_MODE_SUPPORT_FLOATING;
use crate::window_system_effect::WindowSystemEffect;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

// ---------- helpers ----------

/// Stub: get virtual pixel ratio for a display; real implementation would query display info.
pub fn get_vpr(_display_id: u64) -> f32 {
    1.0
}

pub const WINDOW_TITLE_BAR_HEIGHT: u32 = 48;

const EDGE_INTERVAL: u32 = 48;
const MID_INTERVAL: u32 = 24;
const DEFAULT_ASPECT_RATIO: f32 = 0.6; // typical floating window aspect
const MIN_FLOATING_WIDTH: u32 = 320; // minimum floating width in virtual pixels

// ---------- DisplayInfo and trait ----------

// unit_id: unit.rust.layout.policy
// description: 定义窗口布局策略接口，包含 perform_layout 和 fix_window_rect_within_display 方法。同时定义布局所需的 DisplayInfo 结构体。
// requirements_refs: requirements://wmserver/files/include_window_layout_policy_h
// BEGIN GENERATED BODY unit.rust.layout.policy
pub struct DisplayInfo {
    pub width: i32,
    pub height: i32,
}

pub trait WindowLayoutPolicy {
    fn perform_layout(
        &self,
        display: &DisplayInfo,
        display_id: u64,
        windows: &[std::sync::Arc<std::sync::Mutex<crate::window_node::WindowNode>>],
        effect: Option<&WindowSystemEffect>,
    ) -> Vec<(u32, crate::Rect)>;

    fn fix_window_rect_within_display(&self, rect: &mut crate::Rect, window_type: crate::WindowType, display_rect: &crate::Rect);
}
// END GENERATED BODY unit.rust.layout.policy


#[derive(Debug, Clone, Default)]
pub struct WindowSizeLimits {
    pub min_width: Option<u32>,
    pub max_width: Option<u32>,
    pub min_height: Option<u32>,
    pub max_height: Option<u32>,
    pub min_ratio: Option<f32>,
    pub max_ratio: Option<f32>,
}

/// Check a rect against size limits. Returns true if the rect satisfies all limits.
pub fn is_rect_satisfied_with_size_limits(rect: &Rect, limits: &WindowSizeLimits) -> bool {
    if rect.height == 0 {
        return false;
    }
    let cur_ratio = rect.width as f32 / rect.height as f32;
    limits.min_width.map_or(true, |min| rect.width >= min) &&
    limits.max_width.map_or(true, |max| rect.width <= max) &&
    limits.min_height.map_or(true, |min| rect.height >= min) &&
    limits.max_height.map_or(true, |max| rect.height <= max) &&
    limits.min_ratio.map_or(true, |min| cur_ratio >= min) &&
    limits.max_ratio.map_or(true, |max| cur_ratio <= max)
}

/// Extract size limits from a window node's property.
pub fn get_node_size_limits(node: &crate::window_node::WindowNode) -> WindowSizeLimits {
    let p = &node.property;
    WindowSizeLimits {
        min_width: p.min_width,
        max_width: p.max_width,
        min_height: p.min_height,
        max_height: p.max_height,
        min_ratio: p.min_ratio,
        max_ratio: p.max_ratio,
    }
}

// unit_id: unit.rust.layout.cascade
// description: 实现级联布局策略，包含计算偏移位置、处理回绕和底部边界限制。
// requirements_refs: requirements://wmserver/files/include_window_layout_policy_cascade_h, requirements://wmserver/files/src_window_layout_policy_cpp
// BEGIN GENERATED BODY unit.rust.layout.cascade

static LIMIT_RECTS: OnceLock<Mutex<HashMap<u64, Rect>>> = OnceLock::new();
static LAST_CASCADE_RECTS: OnceLock<Mutex<HashMap<u64, Rect>>> = OnceLock::new();

fn get_limit_rects() -> &'static Mutex<HashMap<u64, Rect>> {
    LIMIT_RECTS.get_or_init(|| Mutex::new(HashMap::new()))
}

fn get_last_cascade_rects() -> &'static Mutex<HashMap<u64, Rect>> {
    LAST_CASCADE_RECTS.get_or_init(|| Mutex::new(HashMap::new()))
}

pub struct CascadeLayout {
    pub floating_bottom_pos_y: Option<i32>,
}

impl CascadeLayout {
    pub fn new() -> Self {
        CascadeLayout {
            floating_bottom_pos_y: None,
        }
    }

    pub fn set_limit_rect(display_id: u64, rect: Rect) {
        get_limit_rects().lock().unwrap().insert(display_id, rect);
    }

    pub fn get_limit_rect(display_id: u64) -> Option<Rect> {
        get_limit_rects().lock().unwrap().get(&display_id).copied()
    }

    pub fn set_last_cascade_rect(display_id: u64, rect: Rect) {
        get_last_cascade_rects().lock().unwrap().insert(display_id, rect);
    }

    pub fn get_last_cascade_rect(display_id: u64) -> Option<Rect> {
        get_last_cascade_rects().lock().unwrap().get(&display_id).copied()
    }
}

impl WindowLayoutPolicy for CascadeLayout {
    fn perform_layout(
        &self,
        display: &crate::DisplayInfo,
        display_id: u64,
        windows: &[std::sync::Arc<std::sync::Mutex<WindowNode>>],
        effect: Option<&WindowSystemEffect>,
    ) -> Vec<(u32, Rect)> {
        let mut result = Vec::new();
        let vpr = get_vpr(display_id);
        let offset = (WINDOW_TITLE_BAR_HEIGHT as f32 * vpr) as i32;
        let display_rect = Rect::new(0, 0, display.width as u32, display.height as u32);

        let limit_rect = Self::get_limit_rect(display_id)
            .unwrap_or_else(|| Rect::new(0, 0, display.width as u32, display.height as u32));

        // initialize last cascade rect to limit_rect if not set
        let mut last_rect = Self::get_last_cascade_rect(display_id).unwrap_or(limit_rect);

        for window in windows {
            let (window_id, current_rect, reason, window_type) = {
                let node = match window.lock() {
                    Ok(n) => n,
                    Err(_) => continue,
                };
                (node.id, node.get_rect(), node.size_change_reason, node.property.type_)
            };

            let clamped_width = current_rect.width as i32;
            let clamped_height = current_rect.height as i32;

            let limit_right = limit_rect.x + limit_rect.width as i32;
            let limit_bottom = limit_rect.y + limit_rect.height as i32;

            // compute new position using last_rect
            let mut new_x;
            let mut new_y;

            if last_rect.x + offset >= limit_rect.x &&
               last_rect.x + offset + clamped_width <= limit_right {
                new_x = last_rect.x + offset;
            } else {
                new_x = limit_rect.x;
            }

            if last_rect.y + offset >= limit_rect.y &&
               last_rect.y + offset + clamped_height <= limit_bottom {
                new_y = last_rect.y + offset;
            } else {
                new_y = limit_rect.y;
            }

            let mut final_rect = Rect {
                x: new_x,
                y: new_y,
                width: clamped_width.max(0) as u32,
                height: clamped_height.max(0) as u32,
            };

            self.fix_window_rect_within_display(&mut final_rect, window_type, &display_rect);

            // Apply floating bottom limit only when reason is UNDEFINED and floating_bottom_pos_y is set.
            if reason == crate::WindowSizeChangeReason::Undefined {
                if let Some(bottom_y) = self.floating_bottom_pos_y {
                    let bottom_limit = (bottom_y as f32 * vpr) as i32;
                    if final_rect.y + final_rect.height as i32 >= bottom_limit {
                        // Reset to limit_rect origin for this display.
                        final_rect.y = limit_rect.y;
                        // re-fix after adjust
                        self.fix_window_rect_within_display(&mut final_rect, window_type, &display_rect);
                    }
                }
            }

            // Update last_rect to be this window's rect (as placed) for next call
            last_rect = final_rect;

            result.push((window_id, final_rect));
            if let Some(effect) = effect {
                if let Ok(mut node) = window.lock() {
                    let _ = effect.set_window_effect(&mut *node, false);
                }
            }
        }

        // Store the last rect for future calls
        Self::set_last_cascade_rect(display_id, last_rect);

        result
    }

    fn fix_window_rect_within_display(&self, rect: &mut Rect, window_type: WindowType, display_rect: &crate::Rect) {
        match window_type {
            WindowType::SystemBar => {
                rect.y = display_rect.y;
            }
            WindowType::NavigationBar => {
                rect.y = display_rect.y + display_rect.height as i32 - rect.height as i32;
            }
            _ => {
                // waterfall display compression not available; stub returns false -> no clamping
                // If compression were active, we would clamp Y:
                // rect.y = rect.y.max(display_rect.y);
                // rect.y = rect.y.min(display_rect.y + display_rect.height as i32);
            }
        }
    }
}
// END GENERATED BODY unit.rust.layout.cascade

// unit_id: unit.rust.layout.tile
// description: 实现平铺布局策略，支持前置队列、预设矩形、边缘间隔和垂直居中。
// requirements_refs: requirements://wmserver/files/include_window_layout_policy_tile_h, requirements://wmserver/files/src_window_layout_policy_cpp
// BEGIN GENERATED BODY unit.rust.layout.tile
pub struct TileLayout {
    pub split_ratio: f32,
    max_tile_win_num: Mutex<HashMap<u64, u32>>,
    preset_rects: Mutex<HashMap<u64, Vec<Vec<Rect>>>>,
    foreground_nodes: Mutex<HashMap<u64, Vec<Arc<Mutex<WindowNode>>>>>,
    limit_rects: Mutex<HashMap<u64, Rect>>,
}

impl TileLayout {
    pub fn new() -> Self {
        Self {
            split_ratio: 0.5,
            max_tile_win_num: Mutex::new(HashMap::new()),
            preset_rects: Mutex::new(HashMap::new()),
            foreground_nodes: Mutex::new(HashMap::new()),
            limit_rects: Mutex::new(HashMap::new()),
        }
    }

    /// Initialize tile rects for a display.
    pub fn init_tile_rects(&self, display_id: u64, display_rect: Rect, vpr: f32) {
        // Store limit rect for later use.
        {
            let mut limits = self.limit_rects.lock().unwrap();
            limits.insert(display_id, display_rect);
        }

        // Calculate max tile window number.
        let max_num = {
            let edge_vp = (EDGE_INTERVAL * 2) as f32 * vpr;
            let mid_vp = MID_INTERVAL as f32 * vpr;
            let drawable_w = display_rect.width as f32 - edge_vp + mid_vp;
            let min_w = MIN_FLOATING_WIDTH as f32 * vpr;
            if drawable_w <= 0.0 {
                0
            } else {
                ((drawable_w / (min_w + mid_vp)).floor() as u32)
            }
        };
        self.max_tile_win_num.lock().unwrap().insert(display_id, max_num);

        let display_w_i32 = display_rect.width as i32;
        let display_h_i32 = display_rect.height as i32;
        let origin_x = display_rect.x;
        let origin_y = display_rect.y;

        let mut levels: Vec<Vec<Rect>> = Vec::new();
        // level 1: single window
        {
            let w_i32 = ((display_w_i32 as f32 * DEFAULT_ASPECT_RATIO) as i32)
                .min(display_w_i32)
                .max(MIN_FLOATING_WIDTH as i32);
            let h_i32 = ((display_h_i32 as f32 * DEFAULT_ASPECT_RATIO) as i32)
                .min(display_h_i32)
                .max(1);
            let w = w_i32 as u32;
            let h = h_i32 as u32;
            let x = origin_x + (display_w_i32 - w_i32) / 2;
            let y = origin_y + (display_h_i32 - h_i32) / 2;
            levels.push(vec![Rect::new(x, y, w, h)]);
        }

        // levels 2..=max_num
        for num in 2..=max_num {
            let num_i32 = num as i32;
            let edge = (EDGE_INTERVAL as f32 * vpr) as i32;
            let mid = (MID_INTERVAL as f32 * vpr) as i32;
            let total_space = display_w_i32 - edge * 2 - mid * (num_i32 - 1);
            let w_i32 = (total_space / num_i32).max(1);
            let h_i32 = ((display_h_i32 as f32 * DEFAULT_ASPECT_RATIO) as i32)
                .min(display_h_i32)
                .max(1);
            let w = w_i32 as u32;
            let h = h_i32 as u32;
            let y = origin_y + (display_h_i32 - h_i32) / 2;
            let mut cur = Vec::with_capacity(num as usize);
            for i in 0..num {
                let x = origin_x + edge + i as i32 * (w_i32 + mid);
                cur.push(Rect::new(x, y, w, h));
            }
            levels.push(cur);
        }
        self.preset_rects.lock().unwrap().insert(display_id, levels);
    }

    /// Add a window to the tile queue. If the node does not support floating mode,
    /// it is minimized and not added. If the queue is full, the oldest (front) window
    /// is minimized and removed before adding.
    pub fn push_back_node_in_tile_queue(&self, node: Arc<Mutex<WindowNode>>) {
        let (display_id, node_id, supports_floating, size_limits) = {
            let guard = node.lock().unwrap();
            let supports = guard.property.mode_support_info & WINDOW_MODE_SUPPORT_FLOATING != 0;
            let limits = get_node_size_limits(&guard);
            (guard.display_id, guard.id, supports, limits)
        };
        if !supports_floating {
            MinimizeApp::add_need_minimize_app(node, MinimizeReason::InvalidModeOrSizeInTile);
            return;
        }

        // Check size limits against the next tile position before pushing.
        let max_num = {
            let max_map = self.max_tile_win_num.lock().unwrap();
            *max_map.get(&display_id).unwrap_or(&0) as usize
        };
        if max_num == 0 {
            MinimizeApp::add_need_minimize_app(node, MinimizeReason::InvalidModeOrSizeInTile);
            return;
        }
        let current_len = {
            let fg = self.foreground_nodes.lock().unwrap();
            fg.get(&display_id).map_or(0, |v| v.len())
        };
        let level_index = if current_len >= max_num { max_num - 1 } else { current_len };
        {
            let preset_map = self.preset_rects.lock().unwrap();
            if let Some(levels) = preset_map.get(&display_id) {
                if let Some(level) = levels.get(level_index) {
                    if let Some(rect) = level.first() {
                        if !is_rect_satisfied_with_size_limits(rect, &size_limits) {
                            MinimizeApp::add_need_minimize_app(node, MinimizeReason::InvalidModeOrSizeInTile);
                            return;
                        }
                    }
                }
            } // if no preset, allow (will be checked later)
        }

        let mut fg = self.foreground_nodes.lock().unwrap();
        let entry = fg.entry(display_id).or_insert_with(Vec::new);
        // Check if already in queue.
        if entry.iter().any(|n| n.lock().map(|g| g.id == node_id).unwrap_or(false)) {
            return;
        }
        while entry.len() >= max_num && max_num > 0 {
            let old = entry.remove(0);
            MinimizeApp::add_need_minimize_app(old, MinimizeReason::LayoutTile);
        }
        entry.push(node);
    }

    /// Remove a window from the tile queue.
    pub fn remove_node(&self, node: Arc<Mutex<WindowNode>>) {
        let display_id = node.lock().unwrap().display_id;
        let mut fg = self.foreground_nodes.lock().unwrap();
        if let Some(entry) = fg.get_mut(&display_id) {
            entry.retain(|n| n.lock().unwrap().id != node.lock().unwrap().id);
        }
    }

    /// Ensure that preset rects are initialized for the display.
    fn ensure_preset_rects(&self, display_id: u64, display: &crate::DisplayInfo) {
        let missing = {
            let preset_map = self.preset_rects.lock().unwrap();
            !preset_map.contains_key(&display_id)
        };
        if missing {
            let display_rect = Rect::new(0, 0, display.width as u32, display.height as u32);
            let vpr = get_vpr(display_id);
            self.init_tile_rects(display_id, display_rect, vpr);
        }
    }
}

impl WindowLayoutPolicy for TileLayout {
    fn perform_layout(&self, display: &crate::DisplayInfo, _display_id: u64, _windows: &[Arc<Mutex<WindowNode>>], effect: Option<&WindowSystemEffect>) -> Vec<(u32, Rect)> {
        let mut result = Vec::new();
        let display_ids: Vec<u64> = {
            let fg = self.foreground_nodes.lock().unwrap();
            fg.keys().cloned().collect()
        };
        for display_id in display_ids {
            let display_rect = Rect::new(0, 0, display.width as u32, display.height as u32);
            self.ensure_preset_rects(display_id, display);

            let max_num = {
                let max_map = self.max_tile_win_num.lock().unwrap();
                *max_map.get(&display_id).unwrap_or(&0) as usize
            };
            if max_num == 0 {
                let mut fg = self.foreground_nodes.lock().unwrap();
                if let Some(nodes) = fg.get_mut(&display_id) {
                    for node in nodes.drain(..) {
                        MinimizeApp::add_need_minimize_app(node, MinimizeReason::InvalidModeOrSizeInTile);
                    }
                }
                continue;
            }

            let levels = {
                let preset_map = self.preset_rects.lock().unwrap();
                preset_map.get(&display_id).cloned().unwrap_or_default()
            };
            if levels.is_empty() {
                continue;
            }

            // Drain current queue; this vector will be re-filled with remaining nodes between retries.
            let mut remaining_nodes: Vec<Arc<Mutex<WindowNode>>> = {
                let mut fg = self.foreground_nodes.lock().unwrap();
                match fg.get_mut(&display_id) {
                    Some(n) => n.drain(..).collect(),
                    None => continue,
                }
            };

            const MAX_RETRY: usize = 5;
            let mut retry_count = 0;
            'retry_loop: while retry_count < MAX_RETRY && !remaining_nodes.is_empty() {
                retry_count += 1;

                let effective_count = remaining_nodes.len().min(max_num);
                if effective_count == 0 {
                    for node in remaining_nodes.drain(..) {
                        MinimizeApp::add_need_minimize_app(node, MinimizeReason::InvalidModeOrSizeInTile);
                    }
                    break;
                }
                let level_index = effective_count - 1;
                let rect_level = match levels.get(level_index) {
                    Some(l) => l.clone(),
                    None => {
                        for node in remaining_nodes.drain(..) {
                            MinimizeApp::add_need_minimize_app(node, MinimizeReason::InvalidModeOrSizeInTile);
                        }
                        break;
                    }
                };

                let mut assigned_nodes: Vec<Arc<Mutex<WindowNode>>> = Vec::new();
                let mut recovered_nodes: Vec<Arc<Mutex<WindowNode>>> = Vec::new();
                let mut need_retry = false;

                // Process nodes one by one; we remove them from remaining_nodes as we go.
                let mut idx = 0;
                while idx < remaining_nodes.len() {
                    let node_arc = remaining_nodes[idx].clone();
                    let (id, size_limits, window_type) = {
                        let node = node_arc.lock().unwrap();
                        (node.id, get_node_size_limits(&node), node.property.type_)
                    };

                    if assigned_nodes.len() >= max_num {
                        // Already filled all slots; minimize the rest.
                        remaining_nodes.remove(idx);
                        MinimizeApp::add_need_minimize_app(node_arc, MinimizeReason::InvalidModeOrSizeInTile);
                        continue;
                    }

                    let rect = match rect_level.get(assigned_nodes.len()) {
                        Some(r) => *r,
                        None => {
                            // rect_level exhausted; minimize remaining nodes.
                            for _ in idx..remaining_nodes.len() {
                                let n = remaining_nodes.remove(idx);
                                MinimizeApp::add_need_minimize_app(n, MinimizeReason::InvalidModeOrSizeInTile);
                            }
                            break;
                        }
                    };

                    if is_rect_satisfied_with_size_limits(&rect, &size_limits) {
                        let mut final_rect = rect;
                        self.fix_window_rect_within_display(&mut final_rect, window_type, &display_rect);
                        result.push((id, final_rect));
                        if let Some(effect) = effect {
                            if let Ok(mut n) = node_arc.lock() {
                                let _ = effect.set_window_effect(&mut *n, false);
                            }
                        }
                        assigned_nodes.push(node_arc);
                        remaining_nodes.remove(idx);
                        // idx stays the same because the next element shifted into this position.
                    } else {
                        // Node doesn't fit.
                        if remaining_nodes.len() == max_num {
                            // Queue is full; try to recover a node from minimize list.
                            if let Some(recovered) = MinimizeApp::get_recoverd_node_from_minimize_list() {
                                let rec_id = recovered.lock().unwrap().id;
                                if !remaining_nodes.iter().any(|n| n.lock().unwrap().id == rec_id) {
                                    recovered_nodes.push(recovered);
                                    MinimizeApp::add_need_minimize_app(node_arc.clone(), MinimizeReason::InvalidModeOrSizeInTile);
                                    remaining_nodes.remove(idx);
                                    need_retry = true;
                                    break; // break inner while to re-layout with recovered nodes
                                }
                            }
                        }
                        // No recovery possible or not full; just minimize and remove.
                        MinimizeApp::add_need_minimize_app(node_arc.clone(), MinimizeReason::InvalidModeOrSizeInTile);
                        remaining_nodes.remove(idx);
                    }
                }

                if need_retry {
                    // Append recovered nodes to remaining_nodes (C++ pushes them to back).
                    for rec in recovered_nodes.drain(..) {
                        remaining_nodes.push(rec);
                    }
                    continue 'retry_loop;
                } else {
                    // Normal completion: assigned_nodes becomes the new foreground queue.
                    let mut fg = self.foreground_nodes.lock().unwrap();
                    if let Some(slot) = fg.get_mut(&display_id) {
                        *slot = assigned_nodes;
                    } else {
                        fg.insert(display_id, assigned_nodes);
                    }
                    // Any leftover remaining_nodes were already removed, so break.
                    break 'retry_loop;
                }
            }

            // If loop ended with remaining_nodes still not empty (max retries exceeded),
            // minimize them.
            for node in remaining_nodes.drain(..) {
                MinimizeApp::add_need_minimize_app(node, MinimizeReason::InvalidModeOrSizeInTile);
            }
        }
        result
    }

    fn fix_window_rect_within_display(&self, rect: &mut crate::Rect, window_type: WindowType, display_rect: &crate::Rect) {
        match window_type {
            WindowType::SystemBar => {
                rect.y = display_rect.y;
            }
            WindowType::NavigationBar => {
                rect.y = display_rect.y + display_rect.height as i32 - rect.height as i32;
            }
            _ => {
                // waterfall display compression not available; stub returns false -> no clamping
                // If compression were active, we would clamp Y:
                // rect.y = rect.y.max(display_rect.y);
                // rect.y = rect.y.min(display_rect.y + display_rect.height as i32);
            }
        }
    }
}

/// Set ROTATION size change reason on all given windows.
pub fn set_rotation_reason(windows: &[Arc<Mutex<WindowNode>>]) {
    for window in windows {
        if let Ok(mut node) = window.lock() {
            node.size_change_reason = crate::WindowSizeChangeReason::Rotate;
        }
    }
}

pub fn get_maximize_rect(window_id: u32) -> crate::Rect {
    // TODO: implement real maximize rectangle calculation
    crate::Rect::new(0, 0, 0, 0)
}

// END GENERATED BODY unit.rust.layout.tile

#[cfg(test)]
mod cascade_layout_tests {
    use super::*;
    use crate::window_node::WindowNode;
    use crate::{WindowType, WindowMode, WindowSizeChangeReason, Rect};
    use std::sync::{Arc, Mutex};

    fn make_window(id: u32, width: i32, height: i32) -> Arc<Mutex<WindowNode>> {
        let mut prop = crate::WindowProperty::new(WindowType::AppMain, WindowMode::Floating);
        prop.rect = Rect::new(0, 0, width as u32, height as u32);
        let node = Arc::new(Mutex::new(WindowNode::new(id, prop)));
        {
            let mut n = node.lock().unwrap();
            n.property.rect = Rect::new(0, 0, width as u32, height as u32);
        }
        node
    }

    #[test]
    fn test_cascade_layout_basic_offset() {
        let cascade = CascadeLayout::new();
        let display = DisplayInfo { width: 1080, height: 2340 };
        let display_id = 0;
        // Set a limit rect simulating status bar (0,36,1080,2304)
        let limit = Rect::new(0, 36, 1080, 2304);
        CascadeLayout::set_limit_rect(display_id, limit);
        // Reset last cascade rect to limit for clean start
        CascadeLayout::set_last_cascade_rect(display_id, limit);

        let w1 = make_window(1, 400, 600);
        let w2 = make_window(2, 400, 600);
        let windows = vec![w1, w2];

        let result = cascade.perform_layout(&display, display_id, &windows, None);
        assert_eq!(result.len(), 2);

        let (_, r1) = &result[0];
        let (_, r2) = &result[1];

        let vpr = get_vpr(display_id);
        let expected_offset = (WINDOW_TITLE_BAR_HEIGHT as f32 * vpr) as i32;

        assert_eq!(r1.x, limit.x + expected_offset);
        assert_eq!(r1.y, limit.y + expected_offset);
        assert_eq!(r2.x, r1.x + expected_offset);
        assert_eq!(r2.y, r1.y + expected_offset);
    }

    #[test]
    fn test_cascade_wrap_x() {
        let cascade = CascadeLayout::new();
        let display = DisplayInfo { width: 1080, height: 2340 };
        let display_id = 0;
        let limit = Rect::new(0, 36, 1000, 2304); // narrow limit to force wrap
        CascadeLayout::set_limit_rect(display_id, limit);
        CascadeLayout::set_last_cascade_rect(display_id, limit);

        let w1 = make_window(1, 400, 600);
        let w2 = make_window(2, 400, 600);
        let w3 = make_window(3, 400, 600); // should force wrap
        let windows = vec![w1, w2, w3];

        let result = cascade.perform_layout(&display, display_id, &windows, None);
        assert_eq!(result.len(), 3);

        let vpr = get_vpr(display_id);
        let expected_offset = (WINDOW_TITLE_BAR_HEIGHT as f32 * vpr) as i32;
        let (_, r1) = &result[0];
        let (_, r2) = &result[1];
        let (_, r3) = &result[2];

        // first two should be offset diagonally
        assert_eq!(r2.x, r1.x + expected_offset);
        assert_eq!(r2.y, r1.y + expected_offset);

        // third should wrap X to limit.x (since r2.x + offset + width > limit_right)
        assert_eq!(r3.x, limit.x);
        // Y stays the same (no Y wrap yet)
        assert_eq!(r3.y, r2.y + expected_offset);
    }

    #[test]
    fn test_cascade_wrap_y() {
        let cascade = CascadeLayout::new();
        let display = DisplayInfo { width: 1080, height: 2340 };
        let display_id = 0;
        // tall enough windows to trigger Y wrap quickly
        let limit = Rect::new(0, 36, 1080, 1000);
        CascadeLayout::set_limit_rect(display_id, limit);
        CascadeLayout::set_last_cascade_rect(display_id, limit);

        let mut windows = Vec::new();
        for i in 0..10 {
            windows.push(make_window(i, 400, 600));
        }
        let result = cascade.perform_layout(&display, display_id, &windows, None);
        assert_eq!(result.len(), 10);

        let vpr = get_vpr(display_id);
        let offset = (WINDOW_TITLE_BAR_HEIGHT as f32 * vpr) as i32;
        let mut prev_rect = None;
        for (_, rect) in &result {
            if let Some((px, py, pw, ph)) = prev_rect {
                let limit_right = limit.x + limit.width as i32;
                let limit_bottom = limit.y + limit.height as i32;
                let expected_x = if px + offset + 400 <= limit_right { px + offset } else { limit.x };
                let expected_y = if py + offset + 600 <= limit_bottom { py + offset } else { limit.y };
                assert_eq!(rect.x, expected_x);
                assert_eq!(rect.y, expected_y);
            }
            prev_rect = Some((rect.x, rect.y, rect.width as i32, rect.height as i32));
        }
    }

    #[test]
    fn test_floating_bottom_limit() {
        let mut cascade = CascadeLayout::new();
        cascade.floating_bottom_pos_y = Some(2000);
        let display = DisplayInfo { width: 1080, height: 2340 };
        let display_id = 0;
        let limit = Rect::new(0, 36, 1080, 2304);
        CascadeLayout::set_limit_rect(display_id, limit);
        CascadeLayout::set_last_cascade_rect(display_id, limit);

        let w1 = make_window(1, 400, 600);
        {
            let mut n = w1.lock().unwrap();
            n.size_change_reason = WindowSizeChangeReason::Undefined;
        }
        let windows = vec![w1];
        let result = cascade.perform_layout(&display, display_id, &windows, None);
        let (_, r1) = &result[0];
        // bottom limit should reset y to limit.y if rect would exceed
        // with limit.y=36, offset=48, window height 600 -> y=84, bottom=684 < 2000, no reset
        assert_eq!(r1.y, limit.y + 48);

        // Now set bottom_y small to trigger reset
        cascade.floating_bottom_pos_y = Some(500);
        let result2 = cascade.perform_layout(&display, display_id, &windows, None);
        let (_, r1b) = &result2[0];
        // bottom limit 500, y+height > 500, so y reset to limit.y = 36
        assert_eq!(r1b.y, limit.y);
    }
}