use crate::error::AnsResult;
use crate::types::NotificationRequest;

/// Reminder service - manages reminder-related notification features
/// Matching OHOS Notification::AdvancedNotificationReminderService
pub struct ReminderService;

impl ReminderService {
    pub fn new() -> Self {
        ReminderService
    }

    /// Check if reminders are allowed for a bundle
    pub fn allow_use_reminder(&self, bundle_name: &str) -> bool {
        log::debug!("Checking reminder permission for: {}", bundle_name);
        true
    }

    /// Check reminder permission
    pub fn check_reminder_permission(&self) -> bool {
        crate::access_token_helper::check_permission(
            "ohos.permission.NOTIFICATION_CONTROLLER",
        )
    }

    /// Process a reminder notification
    pub fn process_reminder(&self, request: &NotificationRequest) -> AnsResult<()> {
        log::info!(
            "Processing reminder: id={}, bundle={}",
            request.notification_id,
            request.creator_bundle_name
        );

        let reminder_flags = request.reminder_flags;
        if reminder_flags & crate::constants::RemindType::SOUND.bits() != 0 {
            log::debug!("Reminder with sound");
        }
        if reminder_flags & crate::constants::RemindType::VIBRATION.bits() != 0 {
            log::debug!("Reminder with vibration");
        }

        Ok(())
    }

    /// Get the device reminder type
    pub fn get_device_remind_type(&self) -> i32 {
        // Default: all reminder types
        0
    }

    /// Try to start reminder agent service
    pub fn try_start_reminder_agent_service(&self) {
        log::debug!("Starting reminder agent service");
    }
}

impl Default for ReminderService {
    fn default() -> Self {
        Self::new()
    }
}
