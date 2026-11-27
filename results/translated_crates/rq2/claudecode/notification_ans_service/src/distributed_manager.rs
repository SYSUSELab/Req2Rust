use crate::types::{Notification, NotificationRequest};
use std::collections::HashMap;
use parking_lot::RwLock;

#[cfg(feature = "distributed_notification_supported")]
mod distributed_impl {
    use super::*;

    /// Distributed notification manager
    /// Matching OHOS Notification distributed manager functionality
    pub struct DistributedNotificationManager {
        distributed_notifications: RwLock<HashMap<String, Notification>>,
        sync_enabled: RwLock<HashMap<i32, bool>>,
    }

    impl DistributedNotificationManager {
        pub fn new() -> Self {
            DistributedNotificationManager {
                distributed_notifications: RwLock::new(HashMap::new()),
                sync_enabled: RwLock::new(HashMap::new()),
            }
        }

        pub fn get_instance() -> &'static DistributedNotificationManager {
            use once_cell::sync::Lazy;
            static INSTANCE: Lazy<DistributedNotificationManager> =
                Lazy::new(|| DistributedNotificationManager::new());
            &INSTANCE
        }

        /// Handle distributed publish from another device
        pub fn on_distributed_publish(
            &self,
            device_id: &str,
            bundle_name: &str,
            request: &NotificationRequest,
        ) {
            log::info!(
                "Distributed publish: device={}, bundle={}, id={}",
                device_id,
                bundle_name,
                request.notification_id
            );

            let notification = Notification::new(request.notification_id, request.clone());
            let mut dist = self.distributed_notifications.write();
            dist.insert(notification.key.clone(), notification);
        }

        /// Handle distributed update from another device
        pub fn on_distributed_update(
            &self,
            device_id: &str,
            bundle_name: &str,
            request: &NotificationRequest,
        ) {
            log::info!(
                "Distributed update: device={}, bundle={}, id={}",
                device_id,
                bundle_name,
                request.notification_id
            );

            let key = request.generate_hash_code();
            let mut dist = self.distributed_notifications.write();
            if let Some(existing) = dist.get_mut(&key) {
                existing.request = Some(request.clone());
            }
        }

        /// Handle distributed delete from another device
        pub fn on_distributed_delete(
            &self,
            device_id: &str,
            bundle_name: &str,
            label: &str,
            id: i32,
        ) {
            log::info!(
                "Distributed delete: device={}, bundle={}, label={}, id={}",
                device_id,
                bundle_name,
                label,
                id
            );

            let mut dist = self.distributed_notifications.write();
            dist.retain(|_, n| {
                !(n.bundle_name == bundle_name && n.id == id && n.label == label)
            });
        }

        /// Do distributed publish to other devices
        pub fn do_distributed_publish(
            &self,
            bundle_name: &str,
            request: &NotificationRequest,
        ) {
            log::info!(
                "Publishing to distributed devices: bundle={}, id={}",
                bundle_name,
                request.notification_id
            );
        }

        /// Do distributed delete to other devices
        pub fn do_distributed_delete(
            &self,
            device_id: &str,
            request: &NotificationRequest,
        ) {
            log::info!(
                "Deleting from distributed devices: device={}, id={}",
                device_id,
                request.notification_id
            );
        }

        /// Set sync enabled without app
        pub fn set_sync_notification_enabled_without_app(
            &self,
            user_id: i32,
            enabled: bool,
        ) {
            let mut sync = self.sync_enabled.write();
            sync.insert(user_id, enabled);
            log::info!(
                "Sync without app set: userId={}, enabled={}",
                user_id,
                enabled
            );
        }

        /// Get sync enabled without app
        pub fn get_sync_notification_enabled_without_app(
            &self,
            user_id: i32,
        ) -> bool {
            let sync = self.sync_enabled.read();
            sync.get(&user_id).copied().unwrap_or(false)
        }

        /// Get remind type for distributed notifications
        pub fn get_remind_type(&self) -> i32 {
            0 // Default: all types
        }

        /// Check distributed notification type
        pub fn check_distributed_notification_type(
            &self,
            request: &NotificationRequest,
        ) -> bool {
            // Check if notification should be distributed
            !request.device_id.is_empty()
        }
    }

    impl Default for DistributedNotificationManager {
        fn default() -> Self {
            Self::new()
        }
    }
}

#[cfg(feature = "distributed_notification_supported")]
pub use distributed_impl::DistributedNotificationManager;

#[cfg(not(feature = "distributed_notification_supported"))]
pub struct DistributedNotificationManager;

#[cfg(not(feature = "distributed_notification_supported"))]
impl DistributedNotificationManager {
    pub fn new() -> Self { DistributedNotificationManager }
    pub fn get_instance() -> &'static DistributedNotificationManager {
        use once_cell::sync::Lazy;
        static INSTANCE: Lazy<DistributedNotificationManager> =
            Lazy::new(|| DistributedNotificationManager::new());
        &INSTANCE
    }
}
