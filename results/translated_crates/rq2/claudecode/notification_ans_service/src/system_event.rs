use std::collections::HashMap;

/// System event callback interface
/// Matching OHOS Notification::ISystemEvent
pub struct SystemEventCallbacks {
    pub on_bundle_removed: Option<Box<dyn Fn(&str, i32) + Send + Sync>>,
    pub on_screen_on: Option<Box<dyn Fn() + Send + Sync>>,
    pub on_screen_off: Option<Box<dyn Fn() + Send + Sync>>,
    pub on_resource_remove: Option<Box<dyn Fn(i32) + Send + Sync>>,
    pub on_user_stopped: Option<Box<dyn Fn(i32) + Send + Sync>>,
    pub on_bundle_data_cleared: Option<Box<dyn Fn(&str, i32) + Send + Sync>>,
    pub on_bundle_add: Option<Box<dyn Fn(&str, i32) + Send + Sync>>,
    pub on_bundle_update: Option<Box<dyn Fn(&str, i32) + Send + Sync>>,
    pub on_boot_system_completed: Option<Box<dyn Fn() + Send + Sync>>,
}

impl Default for SystemEventCallbacks {
    fn default() -> Self {
        SystemEventCallbacks {
            on_bundle_removed: None,
            on_screen_on: None,
            on_screen_off: None,
            on_resource_remove: None,
            on_user_stopped: None,
            on_bundle_data_cleared: None,
            on_bundle_add: None,
            on_bundle_update: None,
            on_boot_system_completed: None,
        }
    }
}

/// System event observer - listens for system events via CommonEvent
/// Matching OHOS Notification::SystemEventObserver
pub struct SystemEventObserver {
    callbacks: SystemEventCallbacks,
    is_subscribed: parking_lot::Mutex<bool>,
}

impl SystemEventObserver {
    pub fn new(callbacks: SystemEventCallbacks) -> Self {
        SystemEventObserver {
            callbacks,
            is_subscribed: parking_lot::Mutex::new(false),
        }
    }

    /// Receive and process a common event
    pub fn on_receive_event(&self, action: &str, bundle_name: &str, uid: i32, user_id: i32) {
        log::debug!(
            "SystemEvent received: action={}, bundle={}, uid={}, userId={}",
            action,
            bundle_name,
            uid,
            user_id
        );

        match action {
            "usual.event.PACKAGE_REMOVED" => {
                if let Some(ref cb) = self.callbacks.on_bundle_removed {
                    cb(bundle_name, uid);
                }
            }
            "usual.event.PACKAGE_ADDED" => {
                if let Some(ref cb) = self.callbacks.on_bundle_add {
                    cb(bundle_name, uid);
                }
            }
            "usual.event.PACKAGE_CHANGED" => {
                if let Some(ref cb) = self.callbacks.on_bundle_update {
                    cb(bundle_name, uid);
                }
            }
            "usual.event.PACKAGE_DATA_CLEARED" => {
                if let Some(ref cb) = self.callbacks.on_bundle_data_cleared {
                    cb(bundle_name, uid);
                }
            }
            "usual.event.BOOT_COMPLETED" => {
                if let Some(ref cb) = self.callbacks.on_boot_system_completed {
                    cb();
                }
            }
            "usual.event.USER_REMOVED" => {
                if let Some(ref cb) = self.callbacks.on_resource_remove {
                    cb(user_id);
                }
            }
            "usual.event.USER_STOPPED" => {
                if let Some(ref cb) = self.callbacks.on_user_stopped {
                    cb(user_id);
                }
            }
            "common.event.SCREEN_ON" => {
                if let Some(ref cb) = self.callbacks.on_screen_on {
                    cb();
                }
            }
            "common.event.SCREEN_OFF" => {
                if let Some(ref cb) = self.callbacks.on_screen_off {
                    cb();
                }
            }
            _ => {
                log::debug!("Unhandled system event: {}", action);
            }
        }
    }

    /// Start observing system events
    pub fn start(&self) {
        let mut subscribed = self.is_subscribed.lock();
        if *subscribed {
            return;
        }
        *subscribed = true;
        log::info!("SystemEventObserver started");
    }

    /// Stop observing system events
    pub fn stop(&self) {
        let mut subscribed = self.is_subscribed.lock();
        *subscribed = false;
        log::info!("SystemEventObserver stopped");
    }
}
