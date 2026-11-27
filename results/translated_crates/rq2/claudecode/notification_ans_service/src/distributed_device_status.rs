use parking_lot::RwLock;
use std::collections::HashMap;

/// Distributed device status tracker
/// Matching OHOS Notification::DistributedDeviceStatus
pub struct DistributedDeviceStatus {
    device_statuses: RwLock<HashMap<String, i32>>,
}

impl DistributedDeviceStatus {
    pub fn new() -> Self {
        DistributedDeviceStatus {
            device_statuses: RwLock::new(HashMap::new()),
        }
    }

    pub fn get_instance() -> &'static DistributedDeviceStatus {
        use once_cell::sync::Lazy;
        static INSTANCE: Lazy<DistributedDeviceStatus> =
            Lazy::new(|| DistributedDeviceStatus::new());
        &INSTANCE
    }

    /// Set device status
    pub fn set_device_status(&self, device_id: &str, status: i32) {
        let mut statuses = self.device_statuses.write();
        statuses.insert(device_id.to_string(), status);
        log::debug!("Device {} status set to {}", device_id, status);
    }

    /// Get device status
    pub fn get_device_status(&self, device_id: &str) -> i32 {
        let statuses = self.device_statuses.read();
        statuses.get(device_id).copied().unwrap_or(0)
    }

    /// Check if device is online
    pub fn is_device_online(&self, device_id: &str) -> bool {
        self.get_device_status(device_id) == 1
    }

    /// Get all online devices
    pub fn get_online_devices(&self) -> Vec<String> {
        let statuses = self.device_statuses.read();
        statuses
            .iter()
            .filter(|(_, &s)| s == 1)
            .map(|(id, _)| id.clone())
            .collect()
    }

    /// Remove device status
    pub fn remove_device(&self, device_id: &str) {
        let mut statuses = self.device_statuses.write();
        statuses.remove(device_id);
    }
}

impl Default for DistributedDeviceStatus {
    fn default() -> Self {
        Self::new()
    }
}
