use crate::error::{AnsError, AnsResult};
use crate::types::{
    BadgeNumberCallbackData, BundleOption, DoNotDisturbDate, EnabledNotificationCallbackData,
    Notification, NotificationOperationInfo, NotificationRequest,
    NotificationSortingMap, NotificationSubscribeInfo,
};
use std::collections::HashMap;
use std::sync::Arc;

/// Trait for ANS subscribers - must be implemented by the IPC layer
pub trait AnsSubscriber: Send + Sync {
    fn on_consumed(
        &self,
        notifications: &[Notification],
        sorting_map: &NotificationSortingMap,
    );
    fn on_canceled(
        &self,
        notifications: &[Notification],
        sorting_map: &NotificationSortingMap,
        delete_reason: i32,
    );
    fn on_updated(&self, sorting_map: &NotificationSortingMap);
    fn on_do_not_disturb_date_changed(
        &self,
        user_id: i32,
        date: &DoNotDisturbDate,
        bundle: &str,
    );
    fn on_enabled_notification_changed(&self, callback_data: &EnabledNotificationCallbackData);
    fn on_badge_enabled_changed(&self, callback_data: &EnabledNotificationCallbackData);
    fn on_distribute_operation(
        &self,
        operation_info: &NotificationOperationInfo,
        request: &NotificationRequest,
    ) -> AnsResult<()>;
}

/// Subscriber record for tracking subscriber state
/// Matching OHOS Notification::NotificationSubscriberManager::SubscriberRecord
#[derive(Clone)]
pub struct SubscriberRecord {
    pub subscriber: Arc<dyn AnsSubscriber>,
    pub subscribe_info: Option<NotificationSubscribeInfo>,
    pub pid: i32,
    pub uid: i32,
    pub bundle_name: String,
    pub device_type: String,
    pub is_native: bool,
}

impl SubscriberRecord {
    pub fn new(subscriber: Arc<dyn AnsSubscriber>) -> Self {
        SubscriberRecord {
            subscriber,
            subscribe_info: None,
            pid: 0,
            uid: 0,
            bundle_name: String::new(),
            device_type: String::new(),
            is_native: false,
        }
    }
}

/// Notification subscriber manager
/// Matching OHOS Notification::NotificationSubscriberManager
pub struct NotificationSubscriberManager {
    subscriber_records: parking_lot::RwLock<Vec<Arc<SubscriberRecord>>>,
    on_subscriber_add_callback: parking_lot::RwLock<Option<Box<dyn Fn(&SubscriberRecord) + Send + Sync>>>,
    batch_notify_threshold: usize,
}

impl NotificationSubscriberManager {
    pub fn new() -> Self {
        NotificationSubscriberManager {
            subscriber_records: parking_lot::RwLock::new(Vec::new()),
            on_subscriber_add_callback: parking_lot::RwLock::new(None),
            batch_notify_threshold: 10,
        }
    }

    pub fn get_instance() -> &'static NotificationSubscriberManager {
        use once_cell::sync::Lazy;
        static INSTANCE: Lazy<NotificationSubscriberManager> =
            Lazy::new(|| NotificationSubscriberManager::new());
        &INSTANCE
    }

    /// Add a subscriber
    pub fn add_subscriber(
        &self,
        subscriber: Arc<dyn AnsSubscriber>,
        subscribe_info: Option<NotificationSubscribeInfo>,
    ) -> AnsResult<i32> {
        let mut record = SubscriberRecord::new(subscriber);
        if let Some(ref info) = subscribe_info {
            record.subscribe_info = Some(info.clone());
        }

        let subscriber_id = {
            let mut records = self.subscriber_records.write();
            let id = records.len() as i32;
            records.push(Arc::new(record.clone()));
            id
        };

        // Notify callback if registered
        if let Some(ref callback) = *self.on_subscriber_add_callback.read() {
            callback(&record);
        }

        log::info!(
            "Subscriber added: id={}, bundle={}",
            subscriber_id,
            record.bundle_name
        );
        Ok(subscriber_id)
    }

    /// Remove a subscriber by its ID
    pub fn remove_subscriber(&self, subscriber_id: i32) -> AnsResult<()> {
        let mut records = self.subscriber_records.write();
        if (subscriber_id as usize) < records.len() {
            records.remove(subscriber_id as usize);
            log::info!("Subscriber removed: id={}", subscriber_id);
            Ok(())
        } else {
            Err(AnsError::SubscriberNotFound)
        }
    }

    /// Notify all subscribers on consumed
    pub fn notify_consumed(
        &self,
        notification: &Notification,
        sorting_map: &NotificationSortingMap,
    ) {
        let records = self.subscriber_records.read();
        for record in records.iter() {
            if self.should_notify(record, notification) {
                record.subscriber.on_consumed(
                    std::slice::from_ref(notification),
                    sorting_map,
                );
            }
        }
    }

    /// Batch notify consumed
    pub fn batch_notify_consumed(
        &self,
        notifications: &[Notification],
        sorting_map: &NotificationSortingMap,
    ) {
        let records = self.subscriber_records.read();
        for record in records.iter() {
            // For batch, notify all subscribers (filtering per notification is expensive)
            record
                .subscriber
                .on_consumed(notifications, sorting_map);
        }
    }

    /// Notify all subscribers on canceled
    pub fn notify_canceled(
        &self,
        notification: &Notification,
        sorting_map: &NotificationSortingMap,
        delete_reason: i32,
    ) {
        let records = self.subscriber_records.read();
        for record in records.iter() {
            if self.should_notify(record, notification) {
                record.subscriber.on_canceled(
                    std::slice::from_ref(notification),
                    sorting_map,
                    delete_reason,
                );
            }
        }
    }

    /// Batch notify canceled
    pub fn batch_notify_canceled(
        &self,
        notifications: &[Notification],
        sorting_map: &NotificationSortingMap,
        delete_reason: i32,
    ) {
        let records = self.subscriber_records.read();
        for record in records.iter() {
            record
                .subscriber
                .on_canceled(notifications, sorting_map, delete_reason);
        }
    }

    /// Notify all subscribers on updated
    pub fn notify_updated(&self, sorting_map: &NotificationSortingMap) {
        let records = self.subscriber_records.read();
        for record in records.iter() {
            record.subscriber.on_updated(sorting_map);
        }
    }

    /// Notify DND date changed
    pub fn notify_do_not_disturb_date_changed(
        &self,
        user_id: i32,
        date: &DoNotDisturbDate,
        bundle: &str,
    ) {
        let records = self.subscriber_records.read();
        for record in records.iter() {
            record
                .subscriber
                .on_do_not_disturb_date_changed(user_id, date, bundle);
        }
    }

    /// Notify enabled notification changed
    pub fn notify_enabled_notification_changed(&self, callback_data: &EnabledNotificationCallbackData) {
        let records = self.subscriber_records.read();
        for record in records.iter() {
            record
                .subscriber
                .on_enabled_notification_changed(callback_data);
        }
    }

    /// Notify badge enabled changed
    pub fn notify_badge_enabled_changed(&self, callback_data: &EnabledNotificationCallbackData) {
        let records = self.subscriber_records.read();
        for record in records.iter() {
            record.subscriber.on_badge_enabled_changed(callback_data);
        }
    }

    /// Set badge number
    pub fn set_badge_number(&self, badge_data: &BadgeNumberCallbackData) {
        log::info!(
            "Setting badge number: bundle={}, uid={}, num={}",
            badge_data.bundle_name,
            badge_data.uid,
            badge_data.badge_number
        );
        // In the full implementation, this would notify the badge subsystem
    }

    /// Distribute operation
    pub fn distribute_operation(
        &self,
        operation_info: &NotificationOperationInfo,
        request: &NotificationRequest,
    ) -> AnsResult<()> {
        let records = self.subscriber_records.read();
        for record in records.iter() {
            record
                .subscriber
                .on_distribute_operation(operation_info, request)?;
        }
        Ok(())
    }

    /// Register callback for subscriber add events
    pub fn register_on_subscriber_add_callback<F>(&self, callback: F)
    where
        F: Fn(&SubscriberRecord) + Send + Sync + 'static,
    {
        let mut cb = self.on_subscriber_add_callback.write();
        *cb = Some(Box::new(callback));
    }

    /// Unregister subscriber add callback
    pub fn unregister_on_subscriber_add_callback(&self) {
        let mut cb = self.on_subscriber_add_callback.write();
        *cb = None;
    }

    /// Get all subscriber records
    pub fn get_subscriber_records(&self) -> Vec<Arc<SubscriberRecord>> {
        self.subscriber_records.read().clone()
    }

    /// Check if a subscriber should be notified about a notification
    fn should_notify(
        &self,
        record: &SubscriberRecord,
        notification: &Notification,
    ) -> bool {
        // If no subscribe info, notify for all
        let info = match &record.subscribe_info {
            Some(info) => info,
            None => return true,
        };

        // Filter by bundle name if specified
        if !info.bundle_names.is_empty()
            && !info.bundle_names.contains(&notification.bundle_name)
        {
            return false;
        }

        // Filter by slot type if specified
        if !info.slot_types.is_empty()
            && !info.slot_types.contains(&notification.slot_type)
        {
            return false;
        }

        true
    }

    /// Check if subscriber is interested in a notification for batch operations
    fn consume_record_filter(
        &self,
        record: &SubscriberRecord,
        notification: &Notification,
    ) -> bool {
        self.should_notify(record, notification)
    }
}

impl Default for NotificationSubscriberManager {
    fn default() -> Self {
        Self::new()
    }
}
