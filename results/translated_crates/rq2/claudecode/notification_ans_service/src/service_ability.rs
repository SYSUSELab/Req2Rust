use crate::error::AnsResult;
use crate::service::AdvancedNotificationService;
use std::sync::Arc;

/// Advanced notification service ability - the system ability entry point
/// Matching OHOS Notification::AdvancedNotificationServiceAbility
pub struct AdvancedNotificationServiceAbility {
    system_ability_id: i32,
    run_on_create: bool,
    service: Option<Arc<AdvancedNotificationService>>,
    is_data_share_ready: parking_lot::Mutex<bool>,
}

impl AdvancedNotificationServiceAbility {
    pub fn new(system_ability_id: i32, run_on_create: bool) -> Self {
        AdvancedNotificationServiceAbility {
            system_ability_id,
            run_on_create,
            service: None,
            is_data_share_ready: parking_lot::Mutex::new(false),
        }
    }

    /// Start the service ability
    pub fn on_start(&mut self) -> AnsResult<()> {
        if self.service.is_some() {
            return Ok(());
        }

        let service = AdvancedNotificationService::get_instance();
        service.create_dialog_manager();
        service.init_publish_process();

        // Register as system ability (in OHOS this uses SA framework)
        self.register_system_ability()?;

        // Add system ability listeners
        self.add_system_ability_listener(crate::constants::DISTRIBUTED_KV_DATA_SERVICE_ABILITY_ID);
        self.add_system_ability_listener(crate::constants::COMMON_EVENT_SERVICE_ID);
        self.add_system_ability_listener(crate::constants::BUNDLE_MGR_SERVICE_SYS_ABILITY_ID);
        self.add_system_ability_listener(crate::constants::DISTRIBUTED_HARDWARE_DEVICEMANAGER_SA_ID);

        log::info!(
            "AdvancedNotificationServiceAbility started: sa_id={}",
            self.system_ability_id
        );

        Ok(())
    }

    /// Stop the service ability
    pub fn on_stop(&mut self) {
        self.service = None;
        log::info!("AdvancedNotificationServiceAbility stopped");
    }

    /// Handle when a system ability is added
    pub fn on_add_system_ability(&self, system_ability_id: i32, device_id: &str) {
        log::debug!(
            "SystemAbility added: id={}, device={}",
            system_ability_id,
            device_id
        );

        match system_ability_id {
            id if id == crate::constants::DISTRIBUTED_KV_DATA_SERVICE_ABILITY_ID => {
                self.handle_distributed_kv_ready();
            }
            id if id == crate::constants::COMMON_EVENT_SERVICE_ID => {
                self.handle_common_event_ready();
            }
            id if id == crate::constants::BUNDLE_MGR_SERVICE_SYS_ABILITY_ID => {
                self.handle_bundle_mgr_ready();
            }
            id if id == crate::constants::DISTRIBUTED_HARDWARE_DEVICEMANAGER_SA_ID => {
                self.handle_distributed_hardware_ready();
            }
            _ => {}
        }
    }

    /// Handle when a system ability is removed
    pub fn on_remove_system_ability(&self, system_ability_id: i32, device_id: &str) {
        log::debug!(
            "SystemAbility removed: id={}, device={}",
            system_ability_id,
            device_id
        );
    }

    /// Handle extension requests (backup/restore)
    pub fn on_extension(&self, extension: &str, data: &[u8]) -> AnsResult<Vec<u8>> {
        log::info!("Extension requested: {}", extension);

        match extension {
            "backup" => {
                // Handle backup
                Ok(Vec::new())
            }
            "restore" => {
                // Handle restore
                Ok(Vec::new())
            }
            _ => {
                log::warn!("Unknown extension: {}", extension);
                Ok(Vec::new())
            }
        }
    }

    // ---- Private Methods ----

    fn register_system_ability(&self) -> AnsResult<()> {
        // In OHOS, this would call REGISTER_SYSTEM_ABILITY_BY_ID macro
        // For Rust, we'd use FFI to the OHOS SA framework
        log::info!(
            "Registering system ability: id={}",
            self.system_ability_id
        );
        Ok(())
    }

    fn add_system_ability_listener(&self, sa_id: i32) {
        log::debug!("Adding SA listener: id={}", sa_id);
    }

    fn handle_distributed_kv_ready(&self) {
        log::info!("Distributed KV data service ready");
        // Check if settings data is ready
        if self.is_settings_data_ready() {
            let mut ready = self.is_data_share_ready.lock();
            if *ready {
                return;
            }
            *ready = true;
        }
    }

    fn handle_common_event_ready(&self) {
        log::info!("Common event service ready");
        // Subscribe to data share ready event
        let mut ready = self.is_data_share_ready.lock();
        if *ready {
            return;
        }
        // In OHOS, subscribe to "usual.event.DATA_SHARE_READY"
        log::debug!("Subscribing to DATA_SHARE_READY event");
    }

    fn handle_bundle_mgr_ready(&self) {
        log::info!("Bundle manager service ready");
        let mut ready = self.is_data_share_ready.lock();
        if *ready {
            return;
        }
        // Reset distributed enabled
        let _ = AdvancedNotificationService::get_instance().reset_distributed_enabled();
    }

    fn handle_distributed_hardware_ready(&self) {
        log::info!("Distributed hardware manager ready");
        // Register DMS for all-scenario collaboration
    }

    fn is_settings_data_ready(&self) -> bool {
        // Check datashare settings data readiness
        crate::datashare_observer::AdvancedDatashareObserver::get_instance()
            .check_if_settings_data_ready()
    }
}

impl AdvancedNotificationService {
    pub fn reset_distributed_enabled(&self) -> AnsResult<()> {
        log::info!("Reset distributed enabled state");
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_service_ability_lifecycle() {
        let mut ability = AdvancedNotificationServiceAbility::new(3204, true);
        assert!(ability.on_start().is_ok());
        ability.on_stop();
    }
}
