use crate::ProfileError;
use std::sync::Mutex;
use std::collections::HashMap;

pub struct SettingsDataManager {
    // placeholder fields
}

impl SettingsDataManager {
    pub fn instance() -> &'static Mutex<SettingsDataManager> {
        static INSTANCE: std::sync::Mutex<SettingsDataManager> = Mutex::new(SettingsDataManager {});
        &INSTANCE
    }
    pub fn init(&self) -> Result<(), ProfileError> {
        Ok(())
    }
}
