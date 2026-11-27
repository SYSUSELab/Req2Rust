use crate::types::Notification;

/// Advanced notification event service
/// Matching OHOS Notification::AdvancedNotificationEventService
pub struct EventService;

impl EventService {
    pub fn new() -> Self {
        EventService
    }

    /// Handle notification click event
    pub fn on_notification_clicked(&self, notification: &Notification) {
        log::info!(
            "Notification clicked: id={}, bundle={}",
            notification.id,
            notification.bundle_name
        );
    }

    /// Handle notification removed event
    pub fn on_notification_removed(
        &self,
        notification: &Notification,
        reason: i32,
    ) {
        log::info!(
            "Notification removed: id={}, bundle={}, reason={}",
            notification.id,
            notification.bundle_name,
            reason
        );
    }

    /// Handle notification displayed event
    pub fn on_notification_displayed(&self, notification: &Notification) {
        log::debug!(
            "Notification displayed: id={}, bundle={}",
            notification.id,
            notification.bundle_name
        );
    }
}

impl Default for EventService {
    fn default() -> Self {
        Self::new()
    }
}
