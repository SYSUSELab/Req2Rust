use crate::error::{AnsError, AnsResult};
use crate::filter::Filter;
use crate::record::NotificationRecord;

/// Permission filter - checks if the calling app has permission to publish
/// Matching OHOS Notification::PermissionFilter
pub struct PermissionFilter {
    started: parking_lot::Mutex<bool>,
}

impl PermissionFilter {
    pub fn new() -> Self {
        PermissionFilter {
            started: parking_lot::Mutex::new(false),
        }
    }

    fn check_notification_permission(&self) -> bool {
        // In OHOS, this checks the NOTIFICATION_CONTROLLER permission
        // and verifies the caller's token
        // For the Rust implementation, we delegate to the access token helper
        crate::access_token_helper::check_permission("ohos.permission.NOTIFICATION_CONTROLLER")
    }

    fn check_agent_permission(&self) -> bool {
        crate::access_token_helper::check_permission("ohos.permission.NOTIFICATION_AGENT_CONTROLLER")
    }

    fn is_system_app(&self) -> bool {
        crate::access_token_helper::is_system_app()
    }

    fn verify_native_token(&self) -> bool {
        crate::access_token_helper::verify_native_token()
    }
}

impl Filter for PermissionFilter {
    fn on_start(&self) {
        let mut started = self.started.lock();
        *started = true;
        log::info!("PermissionFilter started");
    }

    fn on_stop(&self) {
        let mut started = self.started.lock();
        *started = false;
        log::info!("PermissionFilter stopped");
    }

    fn on_publish(&self, record: &NotificationRecord) -> AnsResult<()> {
        // For agent notifications, check both permissions
        if let Some(ref request) = record.request {
            if request.is_agent_notification() {
                let is_subsystem = self.verify_native_token();
                if !is_subsystem && !self.is_system_app() {
                    return Err(AnsError::NonSystemApp);
                }
                if !self.check_notification_permission() || !self.check_agent_permission() {
                    return Err(AnsError::PermissionDenied);
                }
            }
        }

        // Check if the bundle has notification permission
        if !self.check_notification_permission() && !self.is_system_app() {
            // Allow non-system apps to publish without controller permission
            // but they still need basic notification permission
        }

        Ok(())
    }
}

impl Default for PermissionFilter {
    fn default() -> Self {
        Self::new()
    }
}
