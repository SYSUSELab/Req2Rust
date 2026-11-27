// Dialog state machine for notification enable dialog.
// Tracks per-bundle dialog popping state with callbacks and persistent flag.
// Matches the C++ NotificationDialogManager state machine.

use std::sync::{Arc, Mutex};
use crate::{ErrCode, NotificationBundleOption, ERR_ANS_NOT_ALLOWED, ERR_ANS_DIALOG_IS_POPPING, ERROR_INTERNAL_ERROR};

/// Preference operations required by DialogManager for the "has popped" flag.
pub trait DialogPreferences: Send + Sync {
    fn get_has_popped_dialog(&self, bundle: &NotificationBundleOption) -> Result<bool, ErrCode>;
    fn set_has_popped_dialog(&self, bundle: &NotificationBundleOption, popped: bool) -> Result<(), ErrCode>;
}

/// Status reported to the callback when a dialog is closed.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DialogStatus {
    AllowClicked,
    DenyClicked,
    DlgCrashed,
    DlgServiceDestroyed,
}

/// Callback type invoked when a dialog transitions out of the popping state.
pub type DialogCallback = Box<dyn FnOnce(DialogStatus) + Send>;

struct DialogInfo {
    bundle_name: String,
    uid: i32,
    callback: Option<DialogCallback>,
}

/// Manages per-bundle dialog state to enforce at-most-once pop per bundle
/// lifetime, support user interaction callbacks, and cleanup on crashes or
/// service destruction.
pub struct DialogManager {
    prefs: Arc<dyn DialogPreferences>,
    dialogs: Mutex<Vec<DialogInfo>>,
}

impl DialogManager {
    pub fn new(prefs: Arc<dyn DialogPreferences>) -> Self {
        DialogManager {
            prefs,
            dialogs: Mutex::new(Vec::new()),
        }
    }

    /// Check whether a dialog can be popped for the given bundle.
    /// Returns an error if the persistent flag indicates the dialog was already
    /// popped, if the preferences read fails, or if there is already an active
    /// pop entry in memory.
    pub fn can_pop_dialog(&self, bundle: &NotificationBundleOption) -> Result<(), ErrCode> {
        match self.prefs.get_has_popped_dialog(bundle) {
            Ok(true) => return Err(ERR_ANS_NOT_ALLOWED),
            Err(_) => return Err(ERROR_INTERNAL_ERROR),
            _ => {}
        }
        let name = &bundle.bundle_name;
        let uid = bundle.uid;
        let dialogs = self.dialogs.lock().unwrap();
        if dialogs.iter().any(|d| d.bundle_name == *name && d.uid == uid) {
            return Err(ERR_ANS_DIALOG_IS_POPPING);
        }
        Ok(())
    }

    /// Request to show the notification enable dialog.
    /// If the persistent flag is set, the preferences read fails, or a dialog
    /// is already active for this bundle, returns the corresponding error code.
    /// Performs atomic check-and-insert: checks persistent flag first (no lock needed),
    /// then locks the dialogs mutex, scans for existing entry, and if not found,
    /// pushes a new entry. Returns `Ok(())` on success.
    /// The caller is responsible for starting the UI; if the UI fails to start,
    /// the caller should call `remove_dialog` to clean up.
    pub fn request_dialog(
        &self,
        bundle: &NotificationBundleOption,
        callback: Option<DialogCallback>,
    ) -> Result<(), ErrCode> {
        // Persistent flag check before lock — the flag only transitions false->true.
        match self.prefs.get_has_popped_dialog(bundle) {
            Ok(true) => return Err(ERR_ANS_NOT_ALLOWED),
            Err(_) => return Err(ERROR_INTERNAL_ERROR),
            Ok(false) => {}
        }

        let mut dialogs = self.dialogs.lock().unwrap();
        // Under lock, check if an entry already exists for this bundle.
        if dialogs
            .iter()
            .any(|d| d.bundle_name == bundle.bundle_name && d.uid == bundle.uid)
        {
            return Err(ERR_ANS_DIALOG_IS_POPPING);
        }
        dialogs.push(DialogInfo {
            bundle_name: bundle.bundle_name.clone(),
            uid: bundle.uid,
            callback,
        });
        Ok(())
    }

    /// Called when the user clicks Allow or Deny in the dialog.
    /// Sets the persistent flag (best‑effort), removes the in‑memory entry,
    /// and invokes the callback with the corresponding status.
    pub fn on_dialog_button_clicked(
        &self,
        bundle_name: &str,
        uid: i32,
        enabled: bool,
    ) -> Result<(), ErrCode> {
        let status = if enabled {
            DialogStatus::AllowClicked
        } else {
            DialogStatus::DenyClicked
        };
        let mut dialogs = self.dialogs.lock().unwrap();
        if let Some(idx) = dialogs
            .iter()
            .position(|d| d.bundle_name == bundle_name && d.uid == uid)
        {
            let info = dialogs.remove(idx);
            // Set the persistent flag; ignore errors to match C++ behaviour.
            let bundle = NotificationBundleOption {
                bundle_name: bundle_name.to_string(),
                uid,
                instance_key: String::new(),
            };
            let _ = self.prefs.set_has_popped_dialog(&bundle, true);
            if let Some(cb) = info.callback {
                cb(status);
            }
        }
        Ok(())
    }

    /// Called when the dialog process crashes while popping for a bundle.
    /// Removes the in‑memory entry and invokes the callback with `DlgCrashed`.
    /// Does **not** set the persistent flag.
    pub fn on_dialog_crashed(&self, bundle_name: &str, uid: i32) -> Result<(), ErrCode> {
        let mut dialogs = self.dialogs.lock().unwrap();
        if let Some(idx) = dialogs
            .iter()
            .position(|d| d.bundle_name == bundle_name && d.uid == uid)
        {
            let info = dialogs.remove(idx);
            if let Some(cb) = info.callback {
                cb(DialogStatus::DlgCrashed);
            }
        }
        Ok(())
    }

    /// Called when the dialog service is destroyed.
    /// Removes all in‑memory entries and invokes every callback with
    /// `DlgServiceDestroyed`.
    pub fn on_dialog_service_destroyed(&self) -> Result<(), ErrCode> {
        let mut dialogs = self.dialogs.lock().unwrap();
        let all: Vec<DialogInfo> = std::mem::take(&mut *dialogs);
        for info in all {
            if let Some(cb) = info.callback {
                cb(DialogStatus::DlgServiceDestroyed);
            }
        }
        Ok(())
    }

    /// Called when a bundle is removed. Silently removes the entry without
    /// invoking the callback and without modifying the persistent flag.
    pub fn on_remove_bundle(&self, bundle_name: &str, uid: i32) {
        let mut dialogs = self.dialogs.lock().unwrap();
        dialogs.retain(|d| !(d.bundle_name == bundle_name && d.uid == uid));
    }

    /// Public cleanup method that silently removes the entry for a bundle
    /// without invoking the callback. Used for recovery after failed UI starts,
    /// UI disconnections, or external cancellation.
    pub fn remove_dialog(&self, bundle_name: &str, uid: i32) {
        let mut dialogs = self.dialogs.lock().unwrap();
        dialogs.retain(|d| !(d.bundle_name == bundle_name && d.uid == uid));
    }
}
