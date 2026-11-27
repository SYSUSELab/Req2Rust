use crate::types::*;
use std::collections::HashMap;

/// DisplayGroupInfo - tracks display info across a display group.
/// Translated from OHOS Rosen::DisplayGroupInfo.
#[derive(Debug)]
pub struct DisplayGroupInfo {
    display_group_id: u64,
    default_display_id: u64,
    left_display_id: u64,
    right_display_id: u64,
    display_infos_map: HashMap<u64, DisplayInfo>,
}

impl DisplayGroupInfo {
    pub fn new() -> Self {
        DisplayGroupInfo {
            display_group_id: 0,
            default_display_id: 0,
            left_display_id: 0,
            right_display_id: 0,
            display_infos_map: HashMap::new(),
        }
    }

    pub fn init(&mut self, display_group_id: u64, display_info: &DisplayInfo) {
        self.display_group_id = display_group_id;
        self.display_infos_map.insert(display_info.id, display_info.clone());
    }

    pub fn add_display_info(&mut self, display_info: &DisplayInfo) {
        self.display_infos_map.insert(display_info.id, display_info.clone());
    }

    pub fn remove_display_info(&mut self, display_id: u64) {
        self.display_infos_map.remove(&display_id);
    }

    pub fn update_left_and_right_display_id(&mut self) {
        if self.display_infos_map.len() < 2 {
            return;
        }
        let mut ids: Vec<u64> = self.display_infos_map.keys().copied().collect();
        ids.sort();
        self.left_display_id = ids[0];
        self.right_display_id = ids[1];
    }

    pub fn set_display_rotation(&mut self, display_id: u64, rotation: Rotation) {
        if let Some(info) = self.display_infos_map.get_mut(&display_id) {
            info.rotation = rotation;
        }
    }

    pub fn set_display_orientation(&mut self, display_id: u64, orientation: DisplayOrientation) {
        if let Some(info) = self.display_infos_map.get_mut(&display_id) {
            info.orientation = orientation;
        }
    }

    pub fn set_display_state_change_type(&mut self, display_id: u64, change_type: DisplayStateChangeType) {
        if let Some(info) = self.display_infos_map.get_mut(&display_id) {
            info.display_state_change_type = change_type;
        }
    }

    pub fn set_display_virtual_pixel_ratio(&mut self, display_id: u64, vpr: f32) {
        if let Some(info) = self.display_infos_map.get_mut(&display_id) {
            info.virtual_pixel_ratio = vpr;
        }
    }

    pub fn set_display_rect(&mut self, display_id: u64, display_rect: Rect) {
        // DisplayInfo width/height tracked via display_rect
        if let Some(info) = self.display_infos_map.get_mut(&display_id) {
            info.width = display_rect.width;
            info.height = display_rect.height;
        }
    }

    pub fn set_default_display_id(&mut self, default_display_id: u64) {
        self.default_display_id = default_display_id;
    }

    pub fn get_display_rotation(&self, display_id: u64) -> Rotation {
        self.display_infos_map
            .get(&display_id)
            .map(|i| i.rotation)
            .unwrap_or(Rotation::Rotation0)
    }

    pub fn get_display_state_change_type(&self, display_id: u64) -> DisplayStateChangeType {
        self.display_infos_map
            .get(&display_id)
            .map(|i| i.display_state_change_type)
            .unwrap_or(DisplayStateChangeType::Unknown)
    }

    pub fn get_display_virtual_pixel_ratio(&self, display_id: u64) -> f32 {
        self.display_infos_map
            .get(&display_id)
            .map(|i| i.virtual_pixel_ratio)
            .unwrap_or(1.0)
    }

    pub fn get_all_display_rects(&self) -> HashMap<u64, Rect> {
        self.display_infos_map
            .iter()
            .map(|(id, info)| {
                (*id, Rect::new(0, 0, info.width, info.height))
            })
            .collect()
    }

    pub fn get_display_rect(&self, display_id: u64) -> Rect {
        self.display_infos_map
            .get(&display_id)
            .map(|i| Rect::new(0, 0, i.width, i.height))
            .unwrap_or(Rect::EMPTY_RECT)
    }

    pub fn get_display_info(&self, display_id: u64) -> Option<&DisplayInfo> {
        self.display_infos_map.get(&display_id)
    }

    pub fn get_default_display_info(&self) -> Option<&DisplayInfo> {
        self.display_infos_map.get(&self.default_display_id)
    }

    pub fn update_display_info(&mut self, display_info: &DisplayInfo) {
        self.display_infos_map.insert(display_info.id, display_info.clone());
    }

    pub fn get_all_display_info(&self) -> Vec<&DisplayInfo> {
        self.display_infos_map.values().collect()
    }

    pub fn get_all_display_ids(&self) -> Vec<u64> {
        self.display_infos_map.keys().copied().collect()
    }

    pub fn get_left_display_id(&self) -> u64 {
        self.left_display_id
    }

    pub fn get_right_display_id(&self) -> u64 {
        self.right_display_id
    }

    pub fn get_default_display_id(&self) -> u64 {
        self.default_display_id
    }
}
