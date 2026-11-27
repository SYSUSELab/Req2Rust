use crate::preferences::NotificationPreferences;
use std::sync::atomic::{AtomicBool, Ordering};

pub struct DistributedController {
    preferences: std::sync::Arc<NotificationPreferences>,
    ready: std::sync::Arc<AtomicBool>,
}

impl DistributedController {
    pub fn new(preferences: std::sync::Arc<NotificationPreferences>, ready: std::sync::Arc<AtomicBool>) -> Self {
        Self { preferences, ready }
    }

    pub fn mark_ready(&self) {
        self.ready.store(true, Ordering::Release);
    }

    pub fn enable_distributed(&self, enabled: bool) -> Result<(), crate::ErrCode> {
        #[cfg(not(feature = "distributed_notification_supported"))]
        return Err(crate::ERR_INVALID_OPERATION);

        // Internal permission check: subsystem/system app and NOTIFICATION_CONTROLLER
        if !crate::access_token_helper::verify_native_token() && !crate::access_token_helper::is_system_app() {
            return Err(crate::ERR_ANS_NON_SYSTEM_APP);
        }
        crate::access_token_helper::check_notification_controller_permission()?;
        if !self.ready.load(Ordering::Acquire) { return Err(crate::ERR_ANS_INVALID_PARAM); }
        self.preferences.set_distributed_enabled_global(enabled)
    }

    pub fn is_distributed_enabled(&self) -> Result<bool, crate::ErrCode> {
        #[cfg(not(feature = "distributed_notification_supported"))]
        return Err(crate::ERR_INVALID_OPERATION);
        if !self.ready.load(Ordering::Acquire) { return Err(crate::ERR_ANS_INVALID_PARAM); }

        match self.preferences.is_distributed_enabled_global() {
            Ok(enabled) => Ok(enabled),
            Err(_) => Ok(false),
        }
    }

    pub fn set_distributed_enabled_by_bundle(&self, bundle: &crate::NotificationBundleOption, device_type: &str, enabled: bool) -> Result<(), crate::ErrCode> {
        self.check_distributed_permission()?;

        let valid_bundle = crate::bundle_manager::generate_valid_bundle_option(bundle)
            .ok_or(crate::ERR_ANS_INVALID_BUNDLE)?;
        let user_id = crate::os_account_helper::get_os_account_local_id_from_uid(valid_bundle.uid)?;
        self.preferences.set_distributed_enabled_for_bundle(user_id, &valid_bundle, device_type, enabled)
    }

    pub fn get_distributed_enabled_by_bundle(&self, bundle: &crate::NotificationBundleOption, device_type: &str) -> Result<bool, crate::ErrCode> {
        self.check_distributed_permission()?;
        let valid_bundle = crate::bundle_manager::generate_valid_bundle_option(bundle)
            .ok_or(crate::ERR_ANS_INVALID_BUNDLE)?;
        let user_id = crate::os_account_helper::get_os_account_local_id_from_uid(valid_bundle.uid)?;
        let default_enabled = crate::bundle_manager::check_api_compatibility(&valid_bundle);
        self.preferences.get_distributed_enabled(&valid_bundle, device_type, user_id, default_enabled)
    }

    pub fn enable_self(&self) -> Result<(), crate::ErrCode> {
        self.set_self_distributed_enabled(true)
    }

    pub fn disable_self(&self) -> Result<(), crate::ErrCode> {
        self.set_self_distributed_enabled(false)
    }

    fn set_self_distributed_enabled(&self, enabled: bool) -> Result<(), crate::ErrCode> {
        #[cfg(not(feature = "distributed_notification_supported"))]
        return Err(crate::ERR_INVALID_OPERATION);

        let calling_bundle = crate::access_token_helper::get_client_bundle_name();
        if calling_bundle.is_empty() {
            return Err(crate::ERR_ANS_INVALID_BUNDLE);
        }
        let uid = crate::access_token_helper::get_calling_uid();
        let bundle = crate::NotificationBundleOption {
            bundle_name: calling_bundle,
            uid,
            instance_key: String::new(),
        };
        if !crate::bundle_manager::get_distributed_enable_in_application_info(&bundle) {
            return Err(crate::ERR_ANS_PERMISSION_DENIED);
        }
        if !self.ready.load(Ordering::Acquire) {
            return Err(crate::ERR_ANS_INVALID_PARAM);
        }
        let user_id = crate::os_account_helper::get_current_active_user_id().unwrap_or(100);
        self.preferences.set_default_distributed_enabled(user_id, &bundle, enabled)
    }

    pub fn is_distributed_enable_by_bundle(&self, bundle: &crate::NotificationBundleOption) -> Result<bool, crate::ErrCode> {
        #[cfg(not(feature = "distributed_notification_supported"))]
        return Err(crate::ERR_INVALID_OPERATION);
        self.check_distributed_permission()?;

        let valid_bundle = crate::bundle_manager::generate_valid_bundle_option(bundle)
            .ok_or(crate::ERR_ANS_INVALID_BUNDLE)?;
        let app_info_enabled = crate::bundle_manager::get_distributed_enable_in_application_info(&valid_bundle);
        if !app_info_enabled {
            return Ok(false);
        }
        if !self.ready.load(Ordering::Acquire) {
            return Err(crate::ERR_ANS_INVALID_PARAM);
        }
        let user_id = crate::os_account_helper::get_current_active_user_id().unwrap_or(100);
        self.preferences.get_default_distributed_enabled(user_id, &valid_bundle)
    }

    pub fn set_distributed_bundle_enable(&self, bundle: &crate::NotificationBundleOption, enabled: bool) -> Result<(), crate::ErrCode> {
        #[cfg(not(feature = "distributed_notification_supported"))]
        return Err(crate::ERR_INVALID_OPERATION);
        self.check_distributed_permission()?;
        let valid_bundle = crate::bundle_manager::generate_valid_bundle_option(bundle)
            .ok_or(crate::ERR_ANS_INVALID_BUNDLE)?;
        let user_id = crate::os_account_helper::get_current_active_user_id().unwrap_or(100);
        self.preferences.set_default_distributed_enabled(user_id, &valid_bundle, enabled)
    }

    pub fn batch_set_distributed_bundle_options(&self, bundles: &mut Vec<crate::DistributedBundleOption>, device_type: &str) -> Result<(), crate::ErrCode> {
        if bundles.is_empty() || device_type.is_empty() {
            return Err(crate::ERR_ANS_INVALID_PARAM);
        }
        self.check_distributed_permission()?;
        // Resolve calling user ID for scoping.
        let user_id = crate::os_account_helper::get_current_calling_user_id()
            .unwrap_or(100);
        let mut valid_bundles: Vec<(crate::NotificationBundleOption, bool)> = Vec::new();
        for item in bundles.iter_mut() {
            if let Some(valid) = crate::bundle_manager::generate_valid_bundle_option(&item.bundle) {
                // Write back resolved UID into the input object.
                item.bundle.uid = valid.uid;
                valid_bundles.push((item.bundle.clone(), item.enabled));
            }
        }
        if valid_bundles.is_empty() {
            return Err(crate::ERR_ANS_DISTRIBUTED_OPERATION_FAILED);
        }
        // Convert to the format expected by preferences, using the method-level device_type.
        let bundles_with_device: Vec<(crate::NotificationBundleOption, String, bool)> = valid_bundles
            .into_iter()
            .map(|(bo, en)| (bo, device_type.to_string(), en))
            .collect();
        self.preferences.set_distributed_bundle_options(&bundles_with_device, user_id)
    }

    fn check_distributed_permission(&self) -> Result<(), crate::ErrCode> {
        if !crate::access_token_helper::verify_native_token() && !crate::access_token_helper::is_system_app() {
            return Err(crate::ERR_ANS_NON_SYSTEM_APP);
        }
        crate::access_token_helper::check_notification_controller_permission()
    }

    pub fn is_enabled(&self) -> bool {
        self.is_distributed_enabled().unwrap_or(false)
    }

    pub fn delete(&self, _record: &crate::NotificationRecord) -> Result<(), crate::ErrCode> {
        Ok(())
    }

    
    pub fn check_per_bundle(&self, record: &crate::NotificationRecord) -> Result<bool, crate::ErrCode> {
        #[cfg(not(feature = "distributed_notification_supported"))]
        return Err(crate::ERR_INVALID_OPERATION);
        if !self.is_distributed_enabled()? {
            return Ok(false);
        }
        let device_type = if record.target_device_type.is_empty() {
            "default"
        } else {
            &record.target_device_type
        };
        self.get_distributed_enabled_by_bundle(&record.bundle_option, device_type)
    }

    pub fn do_distributed_delete(&self, _record: &crate::NotificationRecord) -> Result<(), crate::ErrCode> {
        Ok(())
    }

}

pub trait DistributedControllerTrait: Send + Sync {
    fn is_global_enabled(&self) -> Result<bool, crate::ErrCode>;
    fn is_dnd_active(&self) -> Result<bool, crate::ErrCode>;
    fn is_device_type_supported(&self, device_type: &str) -> Result<bool, crate::ErrCode>;
    fn send_message(&self, payload: &[u8]) -> Result<(), crate::ErrCode>;
}

impl DistributedControllerTrait for DistributedController {
    fn is_global_enabled(&self) -> Result<bool, crate::ErrCode> {
        self.is_distributed_enabled()
    }
    fn is_dnd_active(&self) -> Result<bool, crate::ErrCode> {
        Ok(false)
    }
    fn is_device_type_supported(&self, _device_type: &str) -> Result<bool, crate::ErrCode> {
        Ok(false)
    }
    fn send_message(&self, _payload: &[u8]) -> Result<(), crate::ErrCode> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distributed_bundle_option_type_works() {
        let mut bundle = crate::DistributedBundleOption {
            bundle: crate::NotificationBundleOption {
                bundle_name: "test.bundle".to_string(),
                uid: 0,
                instance_key: String::new(),
            },
            enabled: true,
        };
        assert_eq!(bundle.bundle.uid, 0);
        assert!(bundle.enabled);
        bundle.enabled = false;
        assert!(!bundle.enabled);
    }
}
