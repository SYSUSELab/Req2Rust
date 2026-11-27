// Copyright (c) 2024-2025 Huawei Device Co., Ltd.
// Translated from: subscribe_profile_manager.h / subscribe_profile_manager.cpp
//
// SubscribeProfileManager singleton. Manages profile change subscriptions.
// Subscribers register via subscribe_device_profile() and receive
// notifications when matching device profiles change.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};

use log::{info, warn, error, debug};
use once_cell::sync::OnceCell;

use crate::common::errors::{DpError, DpResult};
use crate::distributed_device_profile::interfaces::{
    SubscribeInfo, ProfileChangeType, DeviceProfile, CharacteristicProfile,
    ServiceProfile,
};
use crate::distributed_device_profile::service::IProfileChangeListener;
use crate::utils::event_handler_factory::EventHandlerTrait;

/// Global singleton instance
static INSTANCE: OnceCell<SubscribeProfileManager> = OnceCell::new();

/// Maximum number of subscribers allowed.
const MAX_SUBSCRIBERS: usize = 500;

/// SubscribeProfileManager manages subscriptions to device profile changes.
///
/// Each subscriber is identified by a combination of `subscribe_key` and
/// a list of `ProfileChangeType` values they are interested in. When a profile
/// change occurs, all matching subscribers are notified via their registered
/// `IProfileChangeListener`.
pub struct SubscribeProfileManager {
    /// Initialization state flag
    is_inited: Mutex<bool>,

    /// Map from subscribe_key to SubscribeInfo for all registered subscriptions.
    /// Thread-safe access via Mutex.
    subscribe_map: Mutex<HashMap<String, SubscribeInfo>>,

    /// Map from sa_id to IProfileChangeListener callback.
    /// Each listener can handle notifications for multiple subscription keys.
    listener_map: Mutex<HashMap<i32, Arc<dyn IProfileChangeListener>>>,

    /// Map from ProfileChangeType to a set of subscribe_keys that are
    /// interested in that change type. This enables efficient lookup
    /// when dispatching change notifications.
    change_type_index: Mutex<HashMap<ProfileChangeType, HashSet<String>>>,
}

impl SubscribeProfileManager {
    /// Get the global singleton instance.
    pub fn instance() -> &'static SubscribeProfileManager {
        INSTANCE.get_or_init(|| SubscribeProfileManager::new())
    }

    /// Create a new SubscribeProfileManager.
    fn new() -> Self {
        Self {
            is_inited: Mutex::new(false),
            subscribe_map: Mutex::new(HashMap::new()),
            listener_map: Mutex::new(HashMap::new()),
            change_type_index: Mutex::new(HashMap::new()),
        }
    }

    // ------------------------------------------------------------------------
    // Lifecycle
    // ------------------------------------------------------------------------

    /// Initialize the subscribe profile manager.
    ///
    /// Prepares internal data structures and registers with any required
    /// system services for profile change event sources.
    pub fn init(&self) -> DpResult<()> {
        let mut is_inited = self.is_inited.lock().unwrap();
        if *is_inited {
            warn!("SubscribeProfileManager: already initialized");
            return Ok(());
        }

        info!("SubscribeProfileManager: init begin");

        // Clear any stale data
        {
            let mut map = self.subscribe_map.lock().unwrap();
            map.clear();
        }
        {
            let mut map = self.listener_map.lock().unwrap();
            map.clear();
        }
        {
            let mut idx = self.change_type_index.lock().unwrap();
            idx.clear();
        }

        *is_inited = true;
        info!("SubscribeProfileManager: init succeeded");
        Ok(())
    }

    /// Uninitialize the subscribe profile manager.
    ///
    /// Clears all subscriptions and listeners. Pending notifications
    /// are discarded.
    pub fn uninit(&self) -> DpResult<()> {
        let mut is_inited = self.is_inited.lock().unwrap();
        if !*is_inited {
            warn!("SubscribeProfileManager: not initialized");
            return Ok(());
        }

        info!("SubscribeProfileManager: uninit begin");

        // Clear all subscription state
        {
            let mut map = self.subscribe_map.lock().unwrap();
            map.clear();
        }
        {
            let mut map = self.listener_map.lock().unwrap();
            map.clear();
        }
        {
            let mut idx = self.change_type_index.lock().unwrap();
            idx.clear();
        }

        *is_inited = false;
        info!("SubscribeProfileManager: uninit succeeded");
        Ok(())
    }

    /// Check whether the manager is initialized.
    pub fn is_initialized(&self) -> bool {
        *self.is_inited.lock().unwrap()
    }

    // ------------------------------------------------------------------------
    // Subscription management
    // ------------------------------------------------------------------------

    /// Subscribe to device profile changes for a single SubscribeInfo.
    ///
    /// If a subscription with the same `subscribe_key` already exists,
    /// it is updated with the new change types. A listener must have been
    /// previously registered for the `sa_id` in the SubscribeInfo.
    pub fn subscribe_device_profile(&self, subscribe_info: &SubscribeInfo) -> DpResult<()> {
        if !self.is_initialized() {
            error!("SubscribeProfileManager: subscribe called before init");
            return Err(DpError::SubscribeProfileManagerInitFail);
        }

        // Validate the subscribe info
        self.validate_subscribe_info(subscribe_info)?;

        let sa_id = subscribe_info.sa_id;
        let subscribe_key = subscribe_info.subscribe_key.clone();

        info!(
            "SubscribeProfileManager: subscribing sa_id={}, key={}",
            sa_id, subscribe_key
        );

        // Check that a listener is registered for this sa_id
        {
            let listeners = self.listener_map.lock().unwrap();
            if !listeners.contains_key(&sa_id) {
                error!(
                    "SubscribeProfileManager: no listener registered for sa_id={}",
                    sa_id
                );
                return Err(DpError::InvalidSubscribeInfo);
            }
        }

        // Check subscriber count limit
        {
            let subscribe_map = self.subscribe_map.lock().unwrap();
            if subscribe_map.len() >= MAX_SUBSCRIBERS
                && !subscribe_map.contains_key(&subscribe_key)
            {
                error!(
                    "SubscribeProfileManager: max subscribers ({}) reached",
                    MAX_SUBSCRIBERS
                );
                return Err(DpError::ExceedMaxSize);
            }
        }

        // Register the subscription
        {
            let mut subscribe_map = self.subscribe_map.lock().unwrap();
            subscribe_map.insert(subscribe_key.clone(), subscribe_info.clone());
        }

        // Update the change type index for efficient dispatch
        {
            let mut change_type_index = self.change_type_index.lock().unwrap();
            for change_type in &subscribe_info.subscribe_change_types {
                change_type_index
                    .entry(*change_type)
                    .or_insert_with(HashSet::new)
                    .insert(subscribe_key.clone());
            }
        }

        info!(
            "SubscribeProfileManager: subscribed sa_id={}, key={}, change_types={:?}",
            sa_id, subscribe_key, subscribe_info.subscribe_change_types
        );
        Ok(())
    }

    /// Subscribe to device profile changes in batch.
    ///
    /// Each entry in the HashMap maps a subscribe_key to its SubscribeInfo.
    /// All subscriptions are validated and registered together.
    pub fn subscribe_device_profile_batch(
        &self,
        subscribe_infos: &HashMap<String, SubscribeInfo>,
    ) -> DpResult<()> {
        if !self.is_initialized() {
            error!("SubscribeProfileManager: batch subscribe called before init");
            return Err(DpError::SubscribeProfileManagerInitFail);
        }

        if subscribe_infos.is_empty() {
            error!("SubscribeProfileManager: subscribe infos is empty");
            return Err(DpError::InvalidParam);
        }

        info!(
            "SubscribeProfileManager: batch subscribing {} entries",
            subscribe_infos.len()
        );

        let mut last_error: Option<DpError> = None;

        for (subscribe_key, subscribe_info) in subscribe_infos.iter() {
            match self.subscribe_device_profile(subscribe_info) {
                Ok(()) => {
                    debug!(
                        "SubscribeProfileManager: batch subscribe success for key={}",
                        subscribe_key
                    );
                }
                Err(e) => {
                    error!(
                        "SubscribeProfileManager: batch subscribe failed for key={}: {:?}",
                        subscribe_key, e
                    );
                    last_error = Some(e);
                }
            }
        }

        match last_error {
            Some(e) => Err(e),
            None => {
                info!("SubscribeProfileManager: batch subscribe complete");
                Ok(())
            }
        }
    }

    /// Unsubscribe from device profile changes.
    ///
    /// Removes the subscription identified by the `subscribe_key` in the
    /// provided SubscribeInfo. Also cleans up the change type index.
    pub fn unsubscribe_device_profile(&self, subscribe_info: &SubscribeInfo) -> DpResult<()> {
        if !self.is_initialized() {
            error!("SubscribeProfileManager: unsubscribe called before init");
            return Err(DpError::SubscribeProfileManagerInitFail);
        }

        let subscribe_key = &subscribe_info.subscribe_key;
        if subscribe_key.is_empty() {
            error!("SubscribeProfileManager: subscribe key is empty");
            return Err(DpError::InvalidSubscribeInfo);
        }

        info!("SubscribeProfileManager: unsubscribing key={}", subscribe_key);

        // Check if subscription exists and retrieve it for cleanup
        let removed_info: Option<SubscribeInfo>;
        {
            let mut subscribe_map = self.subscribe_map.lock().unwrap();
            removed_info = subscribe_map.remove(subscribe_key);
        }

        match removed_info {
            Some(info) => {
                // Clean up the change type index
                let mut change_type_index = self.change_type_index.lock().unwrap();
                for change_type in &info.subscribe_change_types {
                    if let Some(keys) = change_type_index.get_mut(change_type) {
                        keys.remove(subscribe_key);
                        if keys.is_empty() {
                            change_type_index.remove(change_type);
                        }
                    }
                }
                info!(
                    "SubscribeProfileManager: unsubscribed key={}",
                    subscribe_key
                );
                Ok(())
            }
            None => {
                warn!(
                    "SubscribeProfileManager: no subscription found for key={}",
                    subscribe_key
                );
                Ok(())
            }
        }
    }

    /// Register a profile change listener for a given SA ID.
    ///
    /// Listeners must be registered before subscriptions for their SA ID
    /// can be created. A listener can handle multiple subscriptions.
    pub fn register_listener(
        &self,
        sa_id: i32,
        listener: Arc<dyn IProfileChangeListener>,
    ) -> DpResult<()> {
        if !self.is_initialized() {
            error!("SubscribeProfileManager: register_listener called before init");
            return Err(DpError::SubscribeProfileManagerInitFail);
        }

        info!("SubscribeProfileManager: registering listener for sa_id={}", sa_id);

        let mut listeners = self.listener_map.lock().unwrap();
        if listeners.contains_key(&sa_id) {
            warn!(
                "SubscribeProfileManager: listener already exists for sa_id={}, replacing",
                sa_id
            );
        }
        listeners.insert(sa_id, listener);

        info!(
            "SubscribeProfileManager: listener registered for sa_id={}",
            sa_id
        );
        Ok(())
    }

    /// Unregister a profile change listener for a given SA ID.
    pub fn unregister_listener(&self, sa_id: i32) -> DpResult<()> {
        if !self.is_initialized() {
            error!("SubscribeProfileManager: unregister_listener called before init");
            return Err(DpError::SubscribeProfileManagerInitFail);
        }

        info!(
            "SubscribeProfileManager: unregistering listener for sa_id={}",
            sa_id
        );

        let mut listeners = self.listener_map.lock().unwrap();
        match listeners.remove(&sa_id) {
            Some(_) => {
                info!(
                    "SubscribeProfileManager: listener unregistered for sa_id={}",
                    sa_id
                );
                Ok(())
            }
            None => {
                warn!(
                    "SubscribeProfileManager: no listener found for sa_id={}",
                    sa_id
                );
                Ok(())
            }
        }
    }

    // ------------------------------------------------------------------------
    // Notification dispatch
    // ------------------------------------------------------------------------

    /// Notify all matching subscribers about a device profile change.
    ///
    /// Finds all subscriptions that match the given `ProfileChangeType` and
    /// dispatches the notification through their registered listeners.
    /// The `profile_data` is a serialized representation of the changed profile.
    pub fn notify_profile_change(
        &self,
        change_type: ProfileChangeType,
        profile_data: &str,
    ) -> DpResult<()> {
        if !self.is_initialized() {
            error!("SubscribeProfileManager: notify called before init");
            return Err(DpError::SubscribeProfileManagerInitFail);
        }

        if profile_data.is_empty() {
            error!("SubscribeProfileManager: profile_data is empty");
            return Err(DpError::InvalidParam);
        }

        info!(
            "SubscribeProfileManager: notify_profile_change change_type={:?}",
            change_type
        );

        // Find all subscribe_keys interested in this change type
        let interested_keys: Vec<String>;
        {
            let change_type_index = self.change_type_index.lock().unwrap();
            match change_type_index.get(&change_type) {
                Some(keys) => {
                    interested_keys = keys.iter().cloned().collect();
                }
                None => {
                    debug!(
                        "SubscribeProfileManager: no subscribers for change_type={:?}",
                        change_type
                    );
                    return Ok(());
                }
            }
        }

        if interested_keys.is_empty() {
            return Ok(());
        }

        // Collect unique SA IDs that need to be notified
        let mut sa_ids_to_notify: HashSet<i32> = HashSet::new();
        {
            let subscribe_map = self.subscribe_map.lock().unwrap();
            for key in &interested_keys {
                if let Some(info) = subscribe_map.get(key) {
                    if info.subscribe_change_types.contains(&change_type) {
                        sa_ids_to_notify.insert(info.sa_id);
                    }
                }
            }
        }

        if sa_ids_to_notify.is_empty() {
            return Ok(());
        }

        info!(
            "SubscribeProfileManager: notifying {} SA(s) for change_type={:?}",
            sa_ids_to_notify.len(),
            change_type
        );

        // Dispatch notifications to each listener
        let listeners = self.listener_map.lock().unwrap();
        let profile_data_owned = profile_data.to_string();

        for sa_id in sa_ids_to_notify {
            if let Some(listener) = listeners.get(&sa_id) {
                let listener_clone = Arc::clone(listener);
                let change_type_copy = change_type;
                let profile_data_copy = profile_data_owned.clone();

                // Dispatch the notification. In the original C++ this is posted
                // to an event handler for async delivery.
                // For simplicity, we call synchronously here; async dispatch
                // can be added via the EventHandlerFactory when available.
                self.dispatch_notification(
                    listener_clone,
                    change_type_copy,
                    &profile_data_copy,
                );
            }
        }

        info!(
            "SubscribeProfileManager: notification dispatch complete for change_type={:?}",
            change_type
        );
        Ok(())
    }

    /// Notify subscribers about a device profile change (convenience wrapper).
    ///
    /// Serializes the DeviceProfile to JSON and dispatches the notification.
    pub fn notify_device_profile_change(
        &self,
        change_type: ProfileChangeType,
        profile: &DeviceProfile,
    ) -> DpResult<()> {
        let profile_data = serde_json::to_string(profile).unwrap_or_default();
        self.notify_profile_change(change_type, &profile_data)
    }

    /// Notify subscribers about a service profile change.
    pub fn notify_service_profile_change(
        &self,
        change_type: ProfileChangeType,
        profile: &ServiceProfile,
    ) -> DpResult<()> {
        let profile_data = serde_json::to_string(profile).unwrap_or_default();
        self.notify_profile_change(change_type, &profile_data)
    }

    /// Notify subscribers about a characteristic profile change.
    pub fn notify_characteristic_profile_change(
        &self,
        change_type: ProfileChangeType,
        profile: &CharacteristicProfile,
    ) -> DpResult<()> {
        let profile_data = serde_json::to_string(profile).unwrap_or_default();
        self.notify_profile_change(change_type, &profile_data)
    }

    /// Dispatch a notification to a specific listener.
    ///
    /// This calls `on_profile_change` on the listener trait object.
    /// In the full implementation this would be posted to an event loop
    /// for asynchronous delivery.
    fn dispatch_notification(
        &self,
        listener: Arc<dyn IProfileChangeListener>,
        change_type: ProfileChangeType,
        profile_data: &str,
    ) {
        debug!(
            "SubscribeProfileManager: dispatching notification type={:?}",
            change_type
        );

        // In the original C++, this is posted to the event handler:
        //   auto task = [listener, changeType, profileData]() {
        //       listener->OnProfileChange(changeType, profileData);
        //   };
        //   EventHandlerFactory::instance().post_task(task);
        //
        // We call synchronously here; async dispatch can be enabled
        // when the EventHandlerFactory is fully wired up.

        listener.on_profile_change(change_type, profile_data);
    }

    // ------------------------------------------------------------------------
    // Query methods
    // ------------------------------------------------------------------------

    /// Get the number of active subscriptions.
    pub fn subscription_count(&self) -> usize {
        self.subscribe_map.lock().unwrap().len()
    }

    /// Get the number of registered listeners.
    pub fn listener_count(&self) -> usize {
        self.listener_map.lock().unwrap().len()
    }

    /// Check if a subscription exists for the given key.
    pub fn has_subscription(&self, subscribe_key: &str) -> bool {
        self.subscribe_map.lock().unwrap().contains_key(subscribe_key)
    }

    /// Get all subscription keys interested in a specific change type.
    pub fn get_subscribers_for_change_type(
        &self,
        change_type: ProfileChangeType,
    ) -> Vec<String> {
        let index = self.change_type_index.lock().unwrap();
        match index.get(&change_type) {
            Some(keys) => keys.iter().cloned().collect(),
            None => Vec::new(),
        }
    }

    // ------------------------------------------------------------------------
    // Validation helpers
    // ------------------------------------------------------------------------

    /// Validate a SubscribeInfo before registration.
    fn validate_subscribe_info(&self, info: &SubscribeInfo) -> DpResult<()> {
        if info.sa_id <= 0 {
            error!("SubscribeProfileManager: invalid sa_id={}", info.sa_id);
            return Err(DpError::InvalidSubscribeInfo);
        }

        if info.subscribe_key.is_empty() {
            error!("SubscribeProfileManager: subscribe_key is empty");
            return Err(DpError::InvalidSubscribeInfo);
        }

        if info.subscribe_change_types.is_empty() {
            error!("SubscribeProfileManager: subscribe_change_types is empty");
            return Err(DpError::InvalidSubscribeInfo);
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::distributed_device_profile::service::IRemoteObject;
    use std::any::Any;
    use std::sync::Mutex as StdMutex;

    /// Mock listener for testing
    struct MockListener {
        received_changes: StdMutex<Vec<(ProfileChangeType, String)>>,
    }

    impl MockListener {
        fn new() -> Self {
            Self {
                received_changes: StdMutex::new(Vec::new()),
            }
        }
    }

    impl IRemoteObject for MockListener {
        fn as_any(&self) -> &dyn Any {
            self
        }
    }

    impl IProfileChangeListener for MockListener {
        fn on_profile_change(&self, change_type: ProfileChangeType, profile_data: &str) {
            let mut changes = self.received_changes.lock().unwrap();
            changes.push((change_type, profile_data.to_string()));
        }
    }

    fn setup_manager() -> &'static SubscribeProfileManager {
        let mgr = SubscribeProfileManager::instance();
        // Ensure clean state
        let _ = mgr.uninit();
        mgr.init().unwrap();
        mgr
    }

    #[test]
    fn test_init_uninit() {
        let mgr = SubscribeProfileManager::instance();
        let _ = mgr.uninit();

        assert!(!mgr.is_initialized());
        assert!(mgr.init().is_ok());
        assert!(mgr.is_initialized());

        // Double init is safe
        assert!(mgr.init().is_ok());

        assert!(mgr.uninit().is_ok());
        assert!(!mgr.is_initialized());
    }

    #[test]
    fn test_register_listener() {
        let mgr = setup_manager();
        let listener: Arc<dyn IProfileChangeListener> = Arc::new(MockListener::new());

        assert!(mgr.register_listener(1001, listener.clone()).is_ok());
        assert_eq!(mgr.listener_count(), 1);

        // Re-register with same sa_id (should replace)
        let listener2: Arc<dyn IProfileChangeListener> = Arc::new(MockListener::new());
        assert!(mgr.register_listener(1001, listener2).is_ok());
        assert_eq!(mgr.listener_count(), 1);
    }

    #[test]
    fn test_subscribe_and_notify() {
        let mgr = setup_manager();

        // Register a listener
        let listener = Arc::new(MockListener::new());
        mgr.register_listener(1001, listener.clone()).unwrap();

        // Subscribe
        let subscribe_info = SubscribeInfo {
            sa_id: 1001,
            subscribe_key: "test_device".to_string(),
            subscribe_change_types: vec![
                ProfileChangeType::DeviceProfileAdd,
                ProfileChangeType::DeviceProfileUpdate,
            ],
        };
        assert!(mgr.subscribe_device_profile(&subscribe_info).is_ok());
        assert_eq!(mgr.subscription_count(), 1);

        // Notify
        let profile = DeviceProfile {
            device_id: "test_device".to_string(),
            device_name: "Test Device".to_string(),
            ..Default::default()
        };
        let profile_data = serde_json::to_string(&profile).unwrap();
        assert!(mgr
            .notify_profile_change(ProfileChangeType::DeviceProfileAdd, &profile_data)
            .is_ok());

        // Verify the listener received the notification
        let changes = listener.received_changes.lock().unwrap();
        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].0, ProfileChangeType::DeviceProfileAdd);
        assert_eq!(changes[0].1, profile_data);
    }

    #[test]
    fn test_unsubscribe() {
        let mgr = setup_manager();

        let listener = Arc::new(MockListener::new());
        mgr.register_listener(1001, listener.clone()).unwrap();

        let subscribe_info = SubscribeInfo {
            sa_id: 1001,
            subscribe_key: "test_device".to_string(),
            subscribe_change_types: vec![ProfileChangeType::DeviceProfileAdd],
        };
        mgr.subscribe_device_profile(&subscribe_info).unwrap();
        assert_eq!(mgr.subscription_count(), 1);

        // Unsubscribe
        assert!(mgr.unsubscribe_device_profile(&subscribe_info).is_ok());
        assert_eq!(mgr.subscription_count(), 0);

        // Notify should find no subscribers
        let result =
            mgr.notify_profile_change(ProfileChangeType::DeviceProfileAdd, "{}");
        assert!(result.is_ok());
        let changes = listener.received_changes.lock().unwrap();
        assert_eq!(changes.len(), 0);
    }

    #[test]
    fn test_batch_subscribe() {
        let mgr = setup_manager();

        let listener = Arc::new(MockListener::new());
        mgr.register_listener(2001, listener.clone()).unwrap();

        let mut batch = HashMap::new();
        batch.insert(
            "key_a".to_string(),
            SubscribeInfo {
                sa_id: 2001,
                subscribe_key: "key_a".to_string(),
                subscribe_change_types: vec![ProfileChangeType::DeviceProfileAdd],
            },
        );
        batch.insert(
            "key_b".to_string(),
            SubscribeInfo {
                sa_id: 2001,
                subscribe_key: "key_b".to_string(),
                subscribe_change_types: vec![ProfileChangeType::DeviceProfileDelete],
            },
        );

        assert!(mgr.subscribe_device_profile_batch(&batch).is_ok());
        assert_eq!(mgr.subscription_count(), 2);
    }

    #[test]
    fn test_subscribe_without_listener_fails() {
        let mgr = setup_manager();

        let subscribe_info = SubscribeInfo {
            sa_id: 9999, // No listener registered
            subscribe_key: "no_listener".to_string(),
            subscribe_change_types: vec![ProfileChangeType::DeviceProfileAdd],
        };

        let result = mgr.subscribe_device_profile(&subscribe_info);
        assert!(result.is_err());
    }

    #[test]
    fn test_invalid_subscribe_info() {
        let mgr = setup_manager();

        // Empty subscribe_key
        let info = SubscribeInfo {
            sa_id: 1001,
            subscribe_key: "".to_string(),
            subscribe_change_types: vec![ProfileChangeType::DeviceProfileAdd],
        };
        assert!(mgr.subscribe_device_profile(&info).is_err());

        // Empty change types
        let info = SubscribeInfo {
            sa_id: 1001,
            subscribe_key: "test".to_string(),
            subscribe_change_types: vec![],
        };
        assert!(mgr.subscribe_device_profile(&info).is_err());

        // Invalid sa_id
        let info = SubscribeInfo {
            sa_id: 0,
            subscribe_key: "test".to_string(),
            subscribe_change_types: vec![ProfileChangeType::DeviceProfileAdd],
        };
        assert!(mgr.subscribe_device_profile(&info).is_err());
    }

    #[test]
    fn test_notify_multiple_subscribers() {
        let mgr = setup_manager();

        let listener1 = Arc::new(MockListener::new());
        let listener2 = Arc::new(MockListener::new());
        mgr.register_listener(1001, listener1.clone()).unwrap();
        mgr.register_listener(1002, listener2.clone()).unwrap();

        mgr.subscribe_device_profile(&SubscribeInfo {
            sa_id: 1001,
            subscribe_key: "device_A".to_string(),
            subscribe_change_types: vec![ProfileChangeType::DeviceProfileAdd],
        })
        .unwrap();

        mgr.subscribe_device_profile(&SubscribeInfo {
            sa_id: 1002,
            subscribe_key: "device_B".to_string(),
            subscribe_change_types: vec![ProfileChangeType::DeviceProfileAdd],
        })
        .unwrap();

        assert!(mgr
            .notify_profile_change(ProfileChangeType::DeviceProfileAdd, r#"{"device":"test"}"#)
            .is_ok());

        assert_eq!(listener1.received_changes.lock().unwrap().len(), 1);
        assert_eq!(listener2.received_changes.lock().unwrap().len(), 1);
    }

    #[test]
    fn test_get_subscribers_for_change_type() {
        let mgr = setup_manager();

        let listener = Arc::new(MockListener::new());
        mgr.register_listener(1001, listener).unwrap();

        mgr.subscribe_device_profile(&SubscribeInfo {
            sa_id: 1001,
            subscribe_key: "device_A".to_string(),
            subscribe_change_types: vec![ProfileChangeType::DeviceProfileAdd],
        })
        .unwrap();

        let subscribers =
            mgr.get_subscribers_for_change_type(ProfileChangeType::DeviceProfileAdd);
        assert_eq!(subscribers.len(), 1);
        assert!(subscribers.contains(&"device_A".to_string()));

        let none =
            mgr.get_subscribers_for_change_type(ProfileChangeType::DeviceProfileDelete);
        assert!(none.is_empty());
    }

    #[test]
    fn test_unregister_listener() {
        let mgr = setup_manager();

        let listener: Arc<dyn IProfileChangeListener> = Arc::new(MockListener::new());
        mgr.register_listener(1001, listener).unwrap();
        assert_eq!(mgr.listener_count(), 1);

        assert!(mgr.unregister_listener(1001).is_ok());
        assert_eq!(mgr.listener_count(), 0);

        // Unregister non-existent listener should not error
        assert!(mgr.unregister_listener(9999).is_ok());
    }

    #[test]
    fn test_has_subscription() {
        let mgr = setup_manager();

        let listener = Arc::new(MockListener::new());
        mgr.register_listener(1001, listener).unwrap();

        mgr.subscribe_device_profile(&SubscribeInfo {
            sa_id: 1001,
            subscribe_key: "my_device".to_string(),
            subscribe_change_types: vec![ProfileChangeType::DeviceProfileAdd],
        })
        .unwrap();

        assert!(mgr.has_subscription("my_device"));
        assert!(!mgr.has_subscription("nonexistent"));
    }
}
