use crate::error::AnsResult;
use crate::subscriber_manager::NotificationSubscriberManager;
use crate::types::NotificationSubscribeInfo;
use std::sync::Arc;

/// Subscriber service - manages notification subscribers
/// Matching OHOS Notification::AdvancedNotificationSubscriberService
pub struct SubscriberService;

impl SubscriberService {
    pub fn new() -> Self {
        SubscriberService
    }

    /// Add a subscriber
    pub fn add_subscriber(
        &self,
        subscriber: Arc<dyn crate::subscriber_manager::AnsSubscriber>,
        info: Option<NotificationSubscribeInfo>,
    ) -> AnsResult<i32> {
        NotificationSubscriberManager::get_instance().add_subscriber(subscriber, info)
    }

    /// Remove a subscriber
    pub fn remove_subscriber(&self, subscriber_id: i32) -> AnsResult<()> {
        NotificationSubscriberManager::get_instance().remove_subscriber(subscriber_id)
    }

    /// Get all subscribers
    pub fn get_subscribers(
        &self,
    ) -> Vec<Arc<crate::subscriber_manager::SubscriberRecord>> {
        NotificationSubscriberManager::get_instance().get_subscriber_records()
    }

    /// Get subscriber count
    pub fn get_subscriber_count(&self) -> usize {
        self.get_subscribers().len()
    }
}

impl Default for SubscriberService {
    fn default() -> Self {
        Self::new()
    }
}
