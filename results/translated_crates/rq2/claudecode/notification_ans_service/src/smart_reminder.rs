use crate::types::NotificationRequest;

/// Smart reminder center - manages intelligent reminders
/// Matching OHOS Notification::SmartReminderCenter
#[cfg(feature = "notification_smart_reminder_supported")]
pub mod smart_reminder_impl {
    use super::*;
    use parking_lot::RwLock;
    use std::collections::HashMap;

    pub struct SmartReminderCenter {
        swing_callbacks: RwLock<HashMap<i32, Box<dyn SwingCallback>>>,
    }

    pub trait SwingCallback: Send + Sync {
        fn on_swing_update(&self, device_type: &str, status: i32);
    }

    impl SmartReminderCenter {
        pub fn new() -> Self {
            SmartReminderCenter {
                swing_callbacks: RwLock::new(HashMap::new()),
            }
        }

        pub fn get_instance() -> &'static SmartReminderCenter {
            use once_cell::sync::Lazy;
            static INSTANCE: Lazy<SmartReminderCenter> =
                Lazy::new(|| SmartReminderCenter::new());
            &INSTANCE
        }

        pub fn register_swing_callback(
            &self,
            id: i32,
            callback: Box<dyn SwingCallback>,
        ) {
            let mut callbacks = self.swing_callbacks.write();
            callbacks.insert(id, callback);
            log::info!("Swing callback registered: id={}", id);
        }

        pub fn unregister_swing_callback(&self, id: i32) {
            let mut callbacks = self.swing_callbacks.write();
            callbacks.remove(&id);
        }

        pub fn is_smart_reminder_enabled(&self, device_type: &str) -> bool {
            // Check against preferences
            crate::preferences::NotificationPreferences::get_instance()
                .is_smart_reminder_enabled(device_type)
                .unwrap_or(false)
        }
    }

    impl Default for SmartReminderCenter {
        fn default() -> Self {
            Self::new()
        }
    }
}

#[cfg(feature = "notification_smart_reminder_supported")]
pub use smart_reminder_impl::*;

#[cfg(not(feature = "notification_smart_reminder_supported"))]
pub struct SmartReminderCenter;

#[cfg(not(feature = "notification_smart_reminder_supported"))]
impl SmartReminderCenter {
    pub fn new() -> Self { SmartReminderCenter }
    pub fn get_instance() -> &'static SmartReminderCenter {
        use once_cell::sync::Lazy;
        static INSTANCE: Lazy<SmartReminderCenter> =
            Lazy::new(|| SmartReminderCenter);
        &INSTANCE
    }
}
