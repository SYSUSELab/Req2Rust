/// Notification dialog types and utilities
/// Matching OHOS Notification::NotificationDialog

use crate::types::BundleOption;

/// Dialog configuration
#[derive(Debug, Clone)]
pub struct NotificationDialogConfig {
    pub width: i32,
    pub height: i32,
    pub bundle_name: String,
    pub title: String,
    pub message: String,
}

impl Default for NotificationDialogConfig {
    fn default() -> Self {
        NotificationDialogConfig {
            width: 400,
            height: 240,
            bundle_name: String::new(),
            title: String::new(),
            message: String::new(),
        }
    }
}

/// Create a dialog configuration for enabling notifications
pub fn create_enable_dialog(bundle: &BundleOption) -> NotificationDialogConfig {
    NotificationDialogConfig {
        bundle_name: bundle.bundle_name.clone(),
        title: "Enable Notifications".to_string(),
        message: format!(
            "Allow {} to send you notifications?",
            bundle.bundle_name
        ),
        ..Default::default()
    }
}
