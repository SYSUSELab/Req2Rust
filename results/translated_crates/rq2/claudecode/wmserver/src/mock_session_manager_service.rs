use crate::types::*;
use std::collections::HashMap;

/// MockSessionManagerService - mock implementation for session management.
/// Translated from OHOS Rosen::MockSessionManagerService.
pub struct MockSessionManagerService {
    screen_session_manager_id: u64,
    scene_session_manager_id: u64,
    current_wms_user_id: i32,
    current_screen_id: i32,
    session_manager_service_map: HashMap<i32, u64>,
    sms_recover_listener_map: HashMap<i32, HashMap<i32, u64>>,
    sms_lite_recover_listener_map: HashMap<i32, HashMap<i32, u64>>,
    wms_connection_status_map: HashMap<i32, bool>,
    user_id_bundle_names_map: HashMap<i32, Vec<String>>,
    sms_death_recipient_map: HashMap<i32, u64>,
}

impl MockSessionManagerService {
    pub fn new() -> Self {
        MockSessionManagerService {
            screen_session_manager_id: 0,
            scene_session_manager_id: 0,
            current_wms_user_id: 0,
            current_screen_id: 0,
            session_manager_service_map: HashMap::new(),
            sms_recover_listener_map: HashMap::new(),
            sms_lite_recover_listener_map: HashMap::new(),
            wms_connection_status_map: HashMap::new(),
            user_id_bundle_names_map: HashMap::new(),
            sms_death_recipient_map: HashMap::new(),
        }
    }

    pub fn get_screen_session_manager_lite(&self) -> u64 {
        self.screen_session_manager_id
    }

    pub fn get_scene_session_manager(&self) -> u64 {
        self.scene_session_manager_id
    }

    pub fn set_session_manager_service(
        &mut self,
        session_manager_service_id: u64,
    ) -> bool {
        self.session_manager_service_map
            .insert(self.current_wms_user_id, session_manager_service_id);
        true
    }

    pub fn get_session_manager_service(&self) -> Option<u64> {
        self.session_manager_service_map
            .get(&self.current_wms_user_id)
            .copied()
    }

    pub fn notify_wms_connected(
        &mut self,
        user_id: i32,
        screen_id: i32,
        is_cold_start: bool,
    ) {
        self.current_wms_user_id = user_id;
        self.current_screen_id = screen_id;
        self.wms_connection_status_map.insert(user_id, true);
    }

    pub fn notify_scene_board_available(&mut self) {
        // Notify that scene board is available
    }

    pub fn register_sms_recover_listener(
        &mut self,
        listener_id: u64,
    ) -> WMError {
        let user_map = self.sms_recover_listener_map
            .entry(self.current_wms_user_id)
            .or_insert_with(HashMap::new);
        user_map.insert(listener_id as i32, listener_id);
        WMError::Ok
    }

    pub fn unregister_sms_recover_listener(&mut self, listener_id: u64) -> WMError {
        if let Some(user_map) = self.sms_recover_listener_map.get_mut(&self.current_wms_user_id) {
            user_map.remove(&(listener_id as i32));
        }
        WMError::Ok
    }

    pub fn register_sms_lite_recover_listener(
        &mut self,
        listener_id: u64,
    ) -> WMError {
        let user_map = self.sms_lite_recover_listener_map
            .entry(self.current_wms_user_id)
            .or_insert_with(HashMap::new);
        user_map.insert(listener_id as i32, listener_id);
        WMError::Ok
    }

    pub fn unregister_sms_lite_recover_listener(&mut self, listener_id: u64) -> WMError {
        if let Some(user_map) = self.sms_lite_recover_listener_map.get_mut(&self.current_wms_user_id) {
            user_map.remove(&(listener_id as i32));
        }
        WMError::Ok
    }

    pub fn set_snapshot_skip_by_user_id_and_bundle_names(
        &mut self,
        user_id: i32,
        bundle_name_list: Vec<String>,
    ) -> WMError {
        self.user_id_bundle_names_map.insert(user_id, bundle_name_list);
        WMError::Ok
    }

    pub fn set_snapshot_skip_by_id_names_map(
        &mut self,
        user_id_and_bundle_names: HashMap<i32, Vec<String>>,
    ) -> WMError {
        self.user_id_bundle_names_map = user_id_and_bundle_names;
        WMError::Ok
    }
}
