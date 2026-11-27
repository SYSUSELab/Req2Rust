use crate::error::AnsResult;
use crate::types::NotificationSubscribeInfo;
use std::collections::HashMap;
use parking_lot::RwLock;

/// Local live view subscriber manager
/// Matching OHOS Notification::NotificationLocalLiveViewSubscriberManager
pub struct LocalLiveViewSubscriberManager {
    subscribers: RwLock<HashMap<i32, Vec<NotificationSubscribeInfo>>>,
}

impl LocalLiveViewSubscriberManager {
    pub fn new() -> Self {
        LocalLiveViewSubscriberManager {
            subscribers: RwLock::new(HashMap::new()),
        }
    }

    pub fn get_instance() -> &'static LocalLiveViewSubscriberManager {
        use once_cell::sync::Lazy;
        static INSTANCE: Lazy<LocalLiveViewSubscriberManager> =
            Lazy::new(|| LocalLiveViewSubscriberManager::new());
        &INSTANCE
    }

    /// Add a local live view subscriber for a UID
    pub fn add_subscriber(&self, uid: i32, info: NotificationSubscribeInfo) {
        let mut subs = self.subscribers.write();
        subs.entry(uid).or_default().push(info);
        log::info!("Local live view subscriber added: uid={}", uid);
    }

    /// Check if a UID has subscribed to local live view
    pub fn has_subscriber(&self, uid: i32) -> bool {
        let subs = self.subscribers.read();
        subs.contains_key(&uid)
    }

    /// Remove a subscriber
    pub fn remove_subscriber(&self, uid: i32) {
        let mut subs = self.subscribers.write();
        subs.remove(&uid);
        log::info!("Local live view subscriber removed: uid={}", uid);
    }

    /// Get subscriber count
    pub fn get_subscriber_count(&self) -> usize {
        self.subscribers.read().len()
    }
}

impl Default for LocalLiveViewSubscriberManager {
    fn default() -> Self {
        Self::new()
    }
}
