use crate::error::{AnsError, AnsResult};
use crate::types::BundleOption;
use std::sync::Arc;

/// Dialog status values
/// Matching OHOS Notification::DialogStatus
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DialogStatus {
    AllowClicked,
    DenyClicked,
    DialogCrashed,
    DialogServiceDestroyed,
    RemoveBundle,
}

/// Dialog info for tracking open dialogs
#[derive(Debug, Clone)]
pub struct DialogInfo {
    pub bundle_option: BundleOption,
    pub device_id: String,
}

/// Callback trait for dialog results
pub trait AnsDialogCallback: Send + Sync {
    fn on_status_changed(&self, status: DialogStatus, bundle_name: &str, uid: i32);
}

/// Notification dialog manager
/// Matching OHOS Notification::NotificationDialogManager
pub struct NotificationDialogManager {
    dialogs_opening: parking_lot::Mutex<Vec<DialogInfo>>,
    dialog_callbacks: parking_lot::Mutex<Vec<Box<dyn AnsDialogCallback>>>,
}

impl NotificationDialogManager {
    pub fn new() -> Self {
        NotificationDialogManager {
            dialogs_opening: parking_lot::Mutex::new(Vec::new()),
            dialog_callbacks: parking_lot::Mutex::new(Vec::new()),
        }
    }

    /// Initialize the dialog manager
    pub fn init(&self) -> bool {
        log::info!("NotificationDialogManager initialized");
        true
    }

    /// Request to show an enable notification dialog
    pub fn request_enable_notification_dialog(
        &self,
        bundle: &BundleOption,
        _callback: &dyn AnsDialogCallback,
        _caller_token: Option<&str>,
        _inner_lake: bool,
        _easy_abroad: bool,
    ) -> AnsResult<()> {
        // Check if dialog already exists for this bundle
        {
            let dialogs = self.dialogs_opening.lock();
            for dialog in dialogs.iter() {
                if dialog.bundle_option.bundle_name == bundle.bundle_name {
                    log::warn!(
                        "Dialog already popping for bundle: {}",
                        bundle.bundle_name
                    );
                    return Err(AnsError::DialogIsPopping);
                }
            }
        }

        // Add new dialog
        let dialog_info = DialogInfo {
            bundle_option: bundle.clone(),
            device_id: String::new(),
        };

        let mut dialogs = self.dialogs_opening.lock();
        dialogs.push(dialog_info);

        log::info!(
            "Requested enable notification dialog for bundle: {}",
            bundle.bundle_name
        );
        Ok(())
    }

    /// Handle dialog status change
    pub fn on_bundle_enabled_status_changed(
        &self,
        status: DialogStatus,
        bundle_name: &str,
        uid: i32,
    ) {
        log::info!(
            "Dialog status changed: {:?} for bundle: {} (uid={})",
            status,
            bundle_name,
            uid
        );

        // Remove the dialog from opening list
        {
            let mut dialogs = self.dialogs_opening.lock();
            dialogs.retain(|d| d.bundle_option.bundle_name != bundle_name);
        }

        // Notify callbacks about the status change
        let callbacks = self.dialog_callbacks.lock();
        for callback in callbacks.iter() {
            callback.on_status_changed(status, bundle_name, uid);
        }

        // Handle enable/disable
        match status {
            DialogStatus::AllowClicked => {
                // Enable notifications for this bundle (handled through service)
                log::info!("Notifications allowed for bundle: {}", bundle_name);
            }
            DialogStatus::DenyClicked | DialogStatus::DialogCrashed
            | DialogStatus::DialogServiceDestroyed => {
                // Keep notifications disabled
            }
            DialogStatus::RemoveBundle => {
                // Bundle was removed, clean up
            }
        }
    }

    /// Add dialog info
    pub fn add_dialog_info(
        &self,
        bundle: &BundleOption,
    ) -> AnsResult<()> {
        let mut dialogs = self.dialogs_opening.lock();
        // Check duplicate
        for dialog in dialogs.iter() {
            if dialog.bundle_option.bundle_name == bundle.bundle_name {
                return Err(AnsError::DialogIsPopping);
            }
        }
        dialogs.push(DialogInfo {
            bundle_option: bundle.clone(),
            device_id: String::new(),
        });
        Ok(())
    }

    /// Remove dialog info by bundle option
    pub fn remove_dialog_info_by_bundle_option(
        &self,
        bundle: &BundleOption,
    ) -> Option<DialogInfo> {
        let mut dialogs = self.dialogs_opening.lock();
        if let Some(pos) = dialogs.iter().position(|d| {
            d.bundle_option.bundle_name == bundle.bundle_name
                && d.bundle_option.uid == bundle.uid
        }) {
            Some(dialogs.remove(pos))
        } else {
            None
        }
    }

    /// Register a dialog callback
    pub fn register_callback(&self, callback: Box<dyn AnsDialogCallback>) {
        let mut callbacks = self.dialog_callbacks.lock();
        callbacks.push(callback);
    }

    /// Get bundle option by bundle name and uid
    pub fn get_bundle_option_by_bundle_name(
        &self,
        bundle_name: &str,
        uid: i32,
    ) -> Option<BundleOption> {
        let dialogs = self.dialogs_opening.lock();
        for dialog in dialogs.iter() {
            if dialog.bundle_option.bundle_name == bundle_name
                && dialog.bundle_option.uid == uid
            {
                return Some(dialog.bundle_option.clone());
            }
        }
        None
    }

    /// Set whether dialog has been popped for a bundle
    pub fn set_has_popped_dialog(
        bundle: &BundleOption,
        has_popped: bool,
    ) -> bool {
        log::debug!(
            "Set has_popped_dialog: bundle={}, value={}",
            bundle.bundle_name,
            has_popped
        );
        true
    }

    /// Handle dialog button clicked
    pub fn on_dialog_button_clicked(
        &self,
        bundle_name: &str,
        uid: i32,
        enabled: bool,
    ) -> bool {
        log::info!(
            "Dialog button clicked: bundle={}, uid={}, enabled={}",
            bundle_name,
            uid,
            enabled
        );
        let status = if enabled {
            DialogStatus::AllowClicked
        } else {
            DialogStatus::DenyClicked
        };
        self.on_bundle_enabled_status_changed(status, bundle_name, uid);
        true
    }

    /// Handle dialog crashed
    pub fn on_dialog_crashed(&self, bundle_name: &str, uid: i32) -> bool {
        log::warn!("Dialog crashed for bundle: {} (uid={})", bundle_name, uid);
        self.on_bundle_enabled_status_changed(
            DialogStatus::DialogCrashed,
            bundle_name,
            uid,
        );
        true
    }

    /// Handle dialog service destroyed
    pub fn on_dialog_service_destroyed(&self) -> bool {
        log::warn!("Dialog service destroyed");
        // Remove all dialogs
        let mut dialogs = self.dialogs_opening.lock();
        let count = dialogs.len();
        dialogs.clear();
        log::info!("Removed {} dialogs due to service destruction", count);
        true
    }

    /// Handle bundle removed
    pub fn on_remove_bundle(&self, bundle_name: &str, uid: i32) -> bool {
        log::info!("Bundle removed: {} (uid={})", bundle_name, uid);
        self.on_bundle_enabled_status_changed(
            DialogStatus::RemoveBundle,
            bundle_name,
            uid,
        );
        true
    }

    /// Handle one dialog closed
    pub fn handle_one_dialog_closed(
        &self,
        bundle_option: &BundleOption,
        _status: i32, // EnabledDialogStatus
    ) -> bool {
        log::info!(
            "Dialog closed for bundle: {} (uid={})",
            bundle_option.bundle_name,
            bundle_option.uid
        );
        let mut dialogs = self.dialogs_opening.lock();
        dialogs.retain(|d| {
            d.bundle_option.bundle_name != bundle_option.bundle_name
                || d.bundle_option.uid != bundle_option.uid
        });
        true
    }

    /// Handle all dialogs closed
    pub fn handle_all_dialogs_closed(&self) -> bool {
        let mut dialogs = self.dialogs_opening.lock();
        let count = dialogs.len();
        dialogs.clear();
        log::info!("All {} dialogs closed", count);
        true
    }
}

impl Default for NotificationDialogManager {
    fn default() -> Self {
        Self::new()
    }
}
