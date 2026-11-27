/// Telephony extension wrapper
/// Matching OHOS Notification::TelephonyExtensionWrapper
pub struct TelephonyExtensionWrapper {
    initialized: parking_lot::Mutex<bool>,
}

impl TelephonyExtensionWrapper {
    pub fn new() -> Self {
        TelephonyExtensionWrapper {
            initialized: parking_lot::Mutex::new(false),
        }
    }

    pub fn get_instance() -> &'static TelephonyExtensionWrapper {
        use once_cell::sync::Lazy;
        static INSTANCE: Lazy<TelephonyExtensionWrapper> =
            Lazy::new(|| TelephonyExtensionWrapper::new());
        &INSTANCE
    }

    /// Initialize telephony extension wrapper
    pub fn init_tel_extension_wrapper(&self) {
        let mut init = self.initialized.lock();
        if *init {
            return;
        }
        *init = true;
        log::info!("Telephony extension wrapper initialized");
    }

    /// Check if telephony extension is active
    pub fn is_active(&self) -> bool {
        *self.initialized.lock()
    }
}

impl Default for TelephonyExtensionWrapper {
    fn default() -> Self {
        Self::new()
    }
}
