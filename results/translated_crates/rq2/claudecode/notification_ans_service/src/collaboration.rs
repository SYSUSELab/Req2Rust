/// Collaboration service for all-scenario collaboration
/// Matching OHOS collaboration extension service
#[cfg(feature = "all_scenario_collaboration")]
pub mod collaboration_impl {
    use parking_lot::RwLock;
    use std::collections::HashMap;

    pub struct CollaborationService {
        device_connections: RwLock<HashMap<String, bool>>,
    }

    impl CollaborationService {
        pub fn new() -> Self {
            CollaborationService {
                device_connections: RwLock::new(HashMap::new()),
            }
        }

        pub fn get_instance() -> &'static CollaborationService {
            use once_cell::sync::Lazy;
            static INSTANCE: Lazy<CollaborationService> =
                Lazy::new(|| CollaborationService::new());
            &INSTANCE
        }

        pub fn set_device_connected(&self, device_id: &str, connected: bool) {
            let mut conns = self.device_connections.write();
            conns.insert(device_id.to_string(), connected);
        }

        pub fn is_device_connected(&self, device_id: &str) -> bool {
            self.device_connections.read()
                .get(device_id)
                .copied()
                .unwrap_or(false)
        }

        pub fn on_all_connect_online(&self) {
            log::info!("All connect online");
        }
    }

    impl Default for CollaborationService {
        fn default() -> Self {
            Self::new()
        }
    }
}

#[cfg(feature = "all_scenario_collaboration")]
pub use collaboration_impl::CollaborationService;

#[cfg(not(feature = "all_scenario_collaboration"))]
pub struct CollaborationService;

#[cfg(not(feature = "all_scenario_collaboration"))]
impl CollaborationService {
    pub fn new() -> Self { CollaborationService }
}
