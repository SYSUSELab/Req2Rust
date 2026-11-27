/// Notification extension services
#[cfg(feature = "all_scenario_collaboration")]
pub mod notification_extension {
    /// Distributed collaboration service
    pub mod distributed_collaboration_service {
        use parking_lot::RwLock;
        use std::collections::HashMap;

        pub struct DistributedCollaborationService {
            sessions: RwLock<HashMap<String, bool>>,
        }

        impl DistributedCollaborationService {
            pub fn new() -> Self {
                DistributedCollaborationService {
                    sessions: RwLock::new(HashMap::new()),
                }
            }

            pub fn get_instance() -> &'static DistributedCollaborationService {
                use once_cell::sync::Lazy;
                static INSTANCE: Lazy<DistributedCollaborationService> =
                    Lazy::new(|| DistributedCollaborationService::new());
                &INSTANCE
            }

            pub fn start_collaboration(&self, device_id: &str) -> bool {
                log::info!("Starting collaboration with: {}", device_id);
                true
            }

            pub fn stop_collaboration(&self, device_id: &str) -> bool {
                log::info!("Stopping collaboration with: {}", device_id);
                true
            }
        }

        impl Default for DistributedCollaborationService {
            fn default() -> Self { Self::new() }
        }
    }

    /// Distributed device data service
    pub mod distributed_device_data_service {
        use parking_lot::RwLock;
        use std::collections::HashMap;

        pub struct DistributedDeviceDataService {
            device_data: RwLock<HashMap<String, String>>,
        }

        impl DistributedDeviceDataService {
            pub fn new() -> Self {
                DistributedDeviceDataService {
                    device_data: RwLock::new(HashMap::new()),
                }
            }

            pub fn get_instance() -> &'static DistributedDeviceDataService {
                use once_cell::sync::Lazy;
                static INSTANCE: Lazy<DistributedDeviceDataService> =
                    Lazy::new(|| DistributedDeviceDataService::new());
                &INSTANCE
            }

            pub fn set_device_data(&self, key: &str, value: &str) {
                self.device_data.write().insert(key.to_string(), value.to_string());
            }

            pub fn get_device_data(&self, key: &str) -> Option<String> {
                self.device_data.read().get(key).cloned()
            }
        }

        impl Default for DistributedDeviceDataService {
            fn default() -> Self { Self::new() }
        }
    }

    /// Distributed device manager
    pub mod distributed_device_manager {
        use parking_lot::RwLock;
        use std::collections::HashSet;

        pub struct DistributedDeviceManager {
            online_devices: RwLock<HashSet<String>>,
        }

        impl DistributedDeviceManager {
            pub fn new() -> Self {
                DistributedDeviceManager {
                    online_devices: RwLock::new(HashSet::new()),
                }
            }

            pub fn get_instance() -> &'static DistributedDeviceManager {
                use once_cell::sync::Lazy;
                static INSTANCE: Lazy<DistributedDeviceManager> =
                    Lazy::new(|| DistributedDeviceManager::new());
                &INSTANCE
            }

            pub fn register_dms(&self, register: bool) {
                log::info!("DMS registered: {}", register);
            }

            pub fn get_online_devices(&self) -> Vec<String> {
                self.online_devices.read().iter().cloned().collect()
            }
        }

        impl Default for DistributedDeviceManager {
            fn default() -> Self { Self::new() }
        }
    }

    /// Distributed extension service
    pub mod distributed_extension_service {
        pub struct DistributedExtensionService;

        impl DistributedExtensionService {
            pub fn new() -> Self { DistributedExtensionService }

            pub fn get_instance() -> &'static DistributedExtensionService {
                use once_cell::sync::Lazy;
                static INSTANCE: Lazy<DistributedExtensionService> =
                    Lazy::new(|| DistributedExtensionService);
                &INSTANCE
            }

            pub fn on_all_connect_online(&self) {
                log::info!("All connect online");
            }
        }

        impl Default for DistributedExtensionService {
            fn default() -> Self { Self::new() }
        }
    }

    /// Notification operation service
    pub mod notification_operation_service {
        use crate::types::NotificationOperationInfo;
        use crate::error::AnsResult;

        pub struct NotificationOperationService;

        impl NotificationOperationService {
            pub fn new() -> Self { NotificationOperationService }

            pub fn process_operation(
                &self,
                operation_info: &NotificationOperationInfo,
            ) -> AnsResult<()> {
                log::info!(
                    "Processing operation: hash={}, type={}",
                    operation_info.hash_code,
                    operation_info.operation_type
                );
                Ok(())
            }
        }

        impl Default for NotificationOperationService {
            fn default() -> Self { Self::new() }
        }
    }
}
