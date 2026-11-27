use crate::agent::VisibilityState;
use crate::agent::WindowManagerAgentController;
use crate::RSOcclusionData;
use crate::WindowVisibilityInfo;
use crate::window_node::{WindowNode, WindowNodeContainer};

pub const WINDOW_FLAG_SHOW_WHEN_LOCKED: u32 = 1 << 2;
pub const WINDOW_LAYER_DRAWING: i32 = 3;

fn layer_state_to_visibility_state(layer_state: i32) -> VisibilityState {
    match layer_state {
        0 => VisibilityState::FullyVisible,
        1 => VisibilityState::PartiallyVisible,
        2 => VisibilityState::TotallyOccluded,
        _ => VisibilityState::Unknown,
    }
}

pub fn filter_visible_entries(occlusion_data: &RSOcclusionData) -> Vec<(u64, VisibilityState)> {
    occlusion_data.visible_data.iter()
        .filter(|(_, &layer_state)| layer_state < WINDOW_LAYER_DRAWING)
        .map(|(&id, &layer_state)| (id, layer_state_to_visibility_state(layer_state)))
        .collect()
}

pub fn get_window_visibility_change_info(
    curr_visible_data: &[(u64, VisibilityState)],
    last_visible_data: &mut Vec<(u64, VisibilityState)>,
) -> Vec<(u64, VisibilityState)> {
    let mut changes = Vec::new();
    let mut sorted_curr = curr_visible_data.to_vec();
    sorted_curr.sort_by_key(|(id, _)| *id);
    last_visible_data.sort_by_key(|(id, _)| *id);
    let mut i = 0;
    let mut j = 0;
    while i < last_visible_data.len() && j < sorted_curr.len() {
        if last_visible_data[i].0 < sorted_curr[j].0 {
            changes.push((last_visible_data[i].0, VisibilityState::TotallyOccluded));
            i += 1;
        } else if last_visible_data[i].0 > sorted_curr[j].0 {
            changes.push(sorted_curr[j]);
            j += 1;
        } else {
            if last_visible_data[i].1 != sorted_curr[j].1 {
                changes.push(sorted_curr[j]);
            }
            i += 1;
            j += 1;
        }
    }
    while i < last_visible_data.len() {
        changes.push((last_visible_data[i].0, VisibilityState::TotallyOccluded));
        i += 1;
    }
    while j < sorted_curr.len() {
        changes.push(sorted_curr[j]);
        j += 1;
    }
    *last_visible_data = sorted_curr;
    changes
}

fn set_surface_node_visible(node_arc: &std::sync::Arc<std::sync::Mutex<WindowNode>>, top_priority: i32, visible: bool) {
    let node = node_arc.lock().unwrap();
    let node_flags = node.property.flags;
    let node_priority = node.priority;
    // Parent flags: SHOW_WHEN_LOCKED on the parent should also prevent visibility change
    let parent_flags = node.parent.as_ref().map_or(0, |p| p.lock().unwrap().property.flags);
    if node_priority < top_priority
        && node.current_visibility
        && (node_flags & WINDOW_FLAG_SHOW_WHEN_LOCKED == 0)
        && (parent_flags & WINDOW_FLAG_SHOW_WHEN_LOCKED == 0)
    {
        // Use leash surface if available, else main surface node
        let target_surface = node.leash_surface.as_ref().or(node.surface_node.as_ref());
        if let Some(surface) = target_surface {
            surface.set_visible(visible);
        }
    }
    let children = node.children.clone();
    drop(node);
    for child in &children {
        set_surface_node_visible(child, top_priority, visible);
    }
}

pub fn set_below_screenlock_visible(
    container: &mut WindowNodeContainer,
    top_priority: i32,
    visible: bool,
) {
    let roots = container.root_nodes.clone();
    for root_arc in &roots {
        set_surface_node_visible(root_arc, top_priority, visible);
    }
}

pub fn notify_visibility_change_agents(
    infos: &[WindowVisibilityInfo],
    agent_controller: &WindowManagerAgentController,
) {
    if !infos.is_empty() {
        agent_controller.update_window_visibility_info(infos);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn test_filter_visible_entries() {
        let mut visible_data = HashMap::new();
        visible_data.insert(100, 0); // FullyVisible
        visible_data.insert(200, 1); // PartiallyVisible
        visible_data.insert(300, 2); // TotallyOccluded
        visible_data.insert(400, 3); // WINDOW_LAYER_DRAWING, should be excluded
        visible_data.insert(500, 4); // WINDOW_LAYER_NO_DRAWING, excluded
        let data = RSOcclusionData { visible_data };
        let entries = filter_visible_entries(&data);
        assert_eq!(entries.len(), 3);
        assert!(entries.iter().any(|(id, _)| *id == 100));
        assert!(entries.iter().any(|(id, _)| *id == 200));
        assert!(entries.iter().any(|(id, _)| *id == 300));
        assert!(!entries.iter().any(|(id, _)| *id == 400 || *id == 500));
    }

    #[test]
    fn test_diff_with_filtered_input() {
        let curr = vec![(1, VisibilityState::FullyVisible), (2, VisibilityState::PartiallyVisible)];
        let mut last = vec![(2, VisibilityState::FullyVisible), (3, VisibilityState::TotallyOccluded)];
        let changes = get_window_visibility_change_info(&curr, &mut last);
        // window 1 appears (should be added), window 2 state changes (partially vs fully), window 3 disappears (totally occluded)
        assert_eq!(changes.len(), 3);
        assert!(changes.contains(&(1, VisibilityState::FullyVisible)));
        assert!(changes.contains(&(2, VisibilityState::PartiallyVisible)));
        assert!(changes.contains(&(3, VisibilityState::TotallyOccluded)));
        // last_visible_data should be updated
        assert_eq!(last, vec![(1, VisibilityState::FullyVisible), (2, VisibilityState::PartiallyVisible)]);
    }
}
