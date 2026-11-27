// Copyright (c) 2024-2025 Huawei Device Co., Ltd.
// Translated from: src/deviceprofilemanager/device_profile_manager.cpp
//
// DeviceProfileManager singleton. Manages device/service/characteristic profiles
// via a KV store (abstracted through KvStoreTrait).
// Lifecycle: init() / uninit() / reinit().
// Supports phase-1 init cache (is_first / put_temp_cache) and sync with remote devices.

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use log::{debug, error, info, warn};
use once_cell::sync::OnceCell;

use crate::common::errors::{DpError, DpResult};
use crate::distributed_device_profile::interfaces::*;

use super::static_profile_manager::StaticProfileManager;

// ---------------------------------------------------------------------------
// Constants (from the C++ anon namespace inside device_profile_manager.cpp)
// ---------------------------------------------------------------------------

const APP_ID: &str = "distributed_device_profile_service";
const STORE_ID: &str = "dp_kv_store";
const TAG: &str = "DeviceProfileManager";

/// Service names that must be cleaned when the peer is non-OHOS
static NON_OHBASE_NEED_CLEAR_SVR_NAMES: once_cell::sync::Lazy<HashSet<String>> =
    once_cell::sync::Lazy::new(|| {
        let mut s = HashSet::new();
        s.insert("collaborationFwk".to_string());
        s.insert("Nfc_Publish_Br_Mac_Address".to_string());
        s
    });

/// KV prefix and separator constants (brought from C++ dist profile utils)
const DEV_PREFIX: &str = "DEV_";
const SVR_PREFIX: &str = "SVR_";
const CHAR_PREFIX: &str = "CHAR_";
const SEPARATOR: &str = "#";
const OH_PROFILE_SUFFIX: &str = "_oh";
const NUM_3: usize = 3;
const NUM_2: usize = 2;

// ---------------------------------------------------------------------------
// KvStoreTrait — abstracts the OHOS DistributedKv API
// ---------------------------------------------------------------------------

/// Represents a single key-value entry in the KV store.
#[derive(Debug, Clone)]
pub struct KvEntry {
    pub key: String,
    pub value: String,
}

/// Trait that abstracts the OHOS DistributedKv / IKVAdapter API.
/// The C++ code uses IKVAdapter which has Put/Get/Delete/GetEntries/Subscribe/Sync etc.
pub trait KvStoreTrait: Send + Sync {
    fn init(&self) -> DpResult<()>;
    fn uninit(&self) -> DpResult<()>;
    fn put(&self, key: &str, value: &str) -> DpResult<()>;
    fn put_batch(&self, values: &HashMap<String, String>) -> DpResult<()>;
    fn delete(&self, key: &str) -> DpResult<()>;
    fn delete_batch(&self, keys: &[String]) -> DpResult<()>;
    fn delete_by_prefix(&self, key_prefix: &str) -> DpResult<()>;
    fn get(&self, key: &str, value: &mut String) -> DpResult<()>;
    fn get_by_prefix(
        &self,
        key_prefix: &str,
        values: &mut HashMap<String, String>,
    ) -> DpResult<()>;
    fn get_device_entries(
        &self,
        udid: &str,
        values: &mut HashMap<String, String>,
    ) -> DpResult<()>;
    fn sync(&self, device_list: &[String], sync_mode: SyncMode) -> DpResult<()>;
    fn remove_device_data(&self, uuid: &str) -> DpResult<()>;
    fn subscribe_kv_store(
        &self,
        observer: Arc<dyn KvStoreObserver>,
    ) -> DpResult<()>;
    fn unsubscribe_kv_store(
        &self,
        observer: Arc<dyn KvStoreObserver>,
    ) -> DpResult<()>;
    fn register_sync_callback(
        &self,
        callback: Arc<dyn KvStoreSyncCallback>,
    ) -> DpResult<()>;
    fn unregister_sync_callback(
        &self,
        callback: Arc<dyn KvStoreSyncCallback>,
    ) -> DpResult<()>;
    fn register_death_recipient(
        &self,
        recipient: Arc<dyn KvStoreDeathRecipient>,
    ) -> DpResult<()>;
    fn unregister_death_recipient(
        &self,
        recipient: Arc<dyn KvStoreDeathRecipient>,
    ) -> DpResult<()>;
}

/// Observer for KV store data change notifications.
pub trait KvStoreObserver: Send + Sync {
    fn on_change(
        &self,
        insert_records: &[KvEntry],
        update_records: &[KvEntry],
        delete_records: &[KvEntry],
        device_id: &str,
    );
}

/// Callback for KV store sync completion.
pub trait KvStoreSyncCallback: Send + Sync {
    fn sync_completed(&self, results: &HashMap<String, SyncStatus>);
}

/// Death recipient for KV store lifecycle.
pub trait KvStoreDeathRecipient: Send + Sync {
    fn on_remote_died(&self);
}

// ---------------------------------------------------------------------------
// Forward declarations of helpers that ProfileControlUtils would provide in C++
// ---------------------------------------------------------------------------

/// Replicates ProfileControlUtils static helper methods (translated).
/// In the C++ code these live in profile_control_utils.h/.cpp.
mod profile_control_utils {
    use std::collections::HashMap;

    use crate::common::errors::{DpError, DpResult};
    use crate::distributed_device_profile::interfaces::*;

    use super::KvStoreTrait;

    pub fn put_device_profile(
        _kv: &dyn KvStoreTrait,
        _profile: &DeviceProfile,
    ) -> DpResult<()> {
        // Stub: the real C++ implementation serialises the profile into KV entries
        // and calls kv.put_batch(). For Rust we mirror the call-path.
        Err(DpError::DbPutFail)
    }

    pub fn put_service_profile(
        _kv: &dyn KvStoreTrait,
        _profile: &ServiceProfile,
    ) -> DpResult<()> {
        Err(DpError::DbPutFail)
    }

    pub fn put_service_profile_batch(
        _kv: &dyn KvStoreTrait,
        _profiles: &[ServiceProfile],
    ) -> DpResult<()> {
        Err(DpError::DbPutFail)
    }

    pub fn put_characteristic_profile(
        _kv: &dyn KvStoreTrait,
        _profile: &CharacteristicProfile,
    ) -> DpResult<()> {
        Err(DpError::DbPutFail)
    }

    pub fn put_characteristic_profile_batch(
        _kv: &dyn KvStoreTrait,
        _profiles: &[CharacteristicProfile],
    ) -> DpResult<()> {
        Err(DpError::DbPutFail)
    }

    pub fn get_device_profile(
        _kv: &dyn KvStoreTrait,
        _device_id: &str,
        _device_profile: &mut DeviceProfile,
    ) -> DpResult<()> {
        Err(DpError::DbGetFail)
    }

    pub fn get_service_profile(
        _kv: &dyn KvStoreTrait,
        _device_id: &str,
        _service_name: &str,
        _service_profile: &mut ServiceProfile,
    ) -> DpResult<()> {
        Err(DpError::DbGetFail)
    }

    pub fn get_characteristic_profile(
        _kv: &dyn KvStoreTrait,
        _device_id: &str,
        _service_name: &str,
        _characteristic_key: &str,
        _char_profile: &mut CharacteristicProfile,
    ) -> DpResult<()> {
        Err(DpError::DbGetFail)
    }

    pub fn delete_service_profile(
        _kv: &dyn KvStoreTrait,
        _device_id: &str,
        _service_name: &str,
        _is_multi_user: bool,
        _user_id: i32,
    ) -> DpResult<()> {
        Err(DpError::DbDeleteFail)
    }

    pub fn delete_characteristic_profile(
        _kv: &dyn KvStoreTrait,
        _device_id: &str,
        _service_name: &str,
        _characteristic_key: &str,
        _is_multi_user: bool,
        _user_id: i32,
    ) -> DpResult<()> {
        Err(DpError::DbDeleteFail)
    }

    pub fn get_all_device_profile(
        _kv: &dyn KvStoreTrait,
        _device_profiles: &mut Vec<DeviceProfile>,
    ) -> DpResult<()> {
        Err(DpError::DbGetFail)
    }

    pub fn get_all_service_profile(
        _kv: &dyn KvStoreTrait,
        _service_profiles: &mut Vec<ServiceProfile>,
    ) -> DpResult<()> {
        Err(DpError::DbGetFail)
    }

    pub fn get_all_characteristic_profile(
        _kv: &dyn KvStoreTrait,
        _char_profiles: &mut Vec<CharacteristicProfile>,
    ) -> DpResult<()> {
        Err(DpError::DbGetFail)
    }

    pub fn put_switch_characteristic_profile(
        _app_id: &str,
        _profile: &CharacteristicProfile,
    ) -> DpResult<()> {
        Err(DpError::DbPutFail)
    }

    pub fn put_switch_characteristic_profile_batch(
        _app_id: &str,
        _profiles: &[CharacteristicProfile],
    ) -> DpResult<()> {
        Err(DpError::DbPutFail)
    }

    pub fn get_switch_characteristic_profile(
        _app_id: &str,
        _device_id: &str,
        _service_name: &str,
        _characteristic_key: &str,
        _char_profile: &mut CharacteristicProfile,
    ) -> DpResult<()> {
        Err(DpError::DbGetFail)
    }

    pub fn refresh_local_switch_profile(_app_id: &str) -> DpResult<()> {
        Err(DpError::DbGetFail)
    }
}

// ---------------------------------------------------------------------------
// ProfileUtils helpers (translated stubs matching C++ ProfileUtils)
// ---------------------------------------------------------------------------

mod profile_utils {
    use crate::common::errors::{DpError, DpResult};

    pub fn is_dev_profile_valid(_profile: &super::DeviceProfile) -> bool {
        true
    }
    pub fn is_svr_profile_valid(_profile: &super::ServiceProfile) -> bool {
        true
    }
    pub fn is_char_profile_valid(_profile: &super::CharacteristicProfile) -> bool {
        true
    }
    pub fn is_key_valid(_key: &str) -> bool {
        !_key.is_empty() && _key.len() <= super::MAX_STRING_LEN
    }
    pub fn device_profile_to_entries(
        _profile: &super::DeviceProfile,
        _entries: &mut std::collections::HashMap<String, String>,
        _multi_user: bool,
    ) {
    }
    pub fn service_profile_to_entries(
        _profile: &super::ServiceProfile,
        _entries: &mut std::collections::HashMap<String, String>,
        _multi_user: bool,
    ) {
    }
    pub fn characteristic_profile_to_entries(
        _profile: &super::CharacteristicProfile,
        _entries: &mut std::collections::HashMap<String, String>,
        _multi_user: bool,
    ) {
    }
    pub fn get_anony_string(s: &str) -> String {
        if s.len() <= 4 {
            return "****".to_string();
        }
        format!("{}{}", &s[..2], "***")
    }
    pub fn get_db_key_anony_string(key: &str) -> String {
        get_anony_string(key)
    }
    pub fn generate_device_profile_key(_local_device_id: &str) -> String {
        format!("{}#{}", super::DEV_PREFIX, _local_device_id)
    }
    pub fn generate_char_profile_key(
        device_id: &str,
        service_name: &str,
        char_key: &str,
    ) -> String {
        format!(
            "{}#{}#{}#{}",
            super::CHAR_PREFIX, device_id, service_name, char_key
        )
    }
    pub fn get_user_id_from_db_key(_key: &str) -> i32 {
        super::DEFAULT_USER_ID
    }
    pub fn remove_user_id_from_db_key(key: &str) -> String {
        key.to_string()
    }
    pub fn split_string(
        s: &str,
        _separator: &str,
        result: &mut Vec<String>,
    ) -> DpResult<()> {
        for part in s.split('#') {
            result.push(part.to_string());
        }
        Ok(())
    }
    pub fn ends_with(s: &str, suffix: &str) -> bool {
        s.ends_with(suffix)
    }
    pub fn is_p2p(_auth_form: i32) -> bool {
        true
    }
}

// ---------------------------------------------------------------------------
// TrustProfileManager / ProfileCache / MultiUserManager stubs (reduced for
// compilation, real project has full implementations in their own modules)
// ---------------------------------------------------------------------------

mod trust_profile_manager_stub {
    use crate::common::errors::{DpError, DpResult};
    use crate::distributed_device_profile::interfaces::AccessControlProfile;
    use std::collections::HashMap;
    use std::sync::Mutex;
    use once_cell::sync::OnceCell;

    static INSTANCE: OnceCell<TrustProfileManagerInner> = OnceCell::new();

    struct TrustProfileManagerInner {
        profiles: Mutex<Vec<AccessControlProfile>>,
    }

    pub struct TrustProfileManager;

    impl TrustProfileManager {
        fn inner() -> &'static TrustProfileManagerInner {
            INSTANCE.get_or_init(|| TrustProfileManagerInner {
                profiles: Mutex::new(Vec::new()),
            })
        }

        pub fn get_instance() -> &'static TrustProfileManager {
            &TrustProfileManager
        }

        pub fn get_access_control_profile(
            &self,
            _params: &HashMap<String, String>,
            profiles: &mut Vec<AccessControlProfile>,
        ) -> DpResult<()> {
            let inner = Self::inner();
            let guard = inner.profiles.lock().map_err(|_| DpError::DbGetFail)?;
            *profiles = guard.clone();
            if profiles.is_empty() {
                return Err(DpError::DbNotFound);
            }
            Ok(())
        }
    }
}

mod profile_cache_stub {
    use std::collections::{HashMap, HashSet};
    use std::sync::Mutex;
    use once_cell::sync::OnceCell;

    use crate::common::errors::{DpError, DpResult};
    use crate::distributed_device_profile::interfaces::{
        CharacteristicProfile, DeviceProfile, ServiceProfile, TrustedDeviceInfo,
    };

    static INSTANCE: OnceCell<ProfileCacheInner> = OnceCell::new();

    struct ProfileCacheInner {
        local_udid: Mutex<String>,
        local_network_id: Mutex<String>,
        local_uuid: Mutex<String>,
        local_account_id: Mutex<String>,
        online_devices: Mutex<HashMap<String, TrustedDeviceInfo>>,
        device_profiles: Mutex<HashMap<String, DeviceProfile>>,
        service_profiles: Mutex<HashMap<String, ServiceProfile>>,
        char_profiles: Mutex<HashMap<String, CharacteristicProfile>>,
        static_char_profiles: Mutex<HashMap<String, CharacteristicProfile>>,
        sync_listeners: Mutex<HashMap<String, ()>>,
        cur_switch: Mutex<u32>,
    }

    pub struct ProfileCache;

    impl ProfileCache {
        fn inner() -> &'static ProfileCacheInner {
            INSTANCE.get_or_init(|| ProfileCacheInner {
                local_udid: Mutex::new(String::new()),
                local_network_id: Mutex::new(String::new()),
                local_uuid: Mutex::new(String::new()),
                local_account_id: Mutex::new(String::new()),
                online_devices: Mutex::new(HashMap::new()),
                device_profiles: Mutex::new(HashMap::new()),
                service_profiles: Mutex::new(HashMap::new()),
                char_profiles: Mutex::new(HashMap::new()),
                static_char_profiles: Mutex::new(HashMap::new()),
                sync_listeners: Mutex::new(HashMap::new()),
                cur_switch: Mutex::new(0),
            })
        }

        pub fn get_instance() -> &'static ProfileCache {
            &ProfileCache
        }

        pub fn get_local_udid(&self) -> String {
            Self::inner()
                .local_udid
                .lock()
                .ok()
                .map(|g| g.clone())
                .unwrap_or_default()
        }
        pub fn get_local_network_id(&self) -> String {
            Self::inner()
                .local_network_id
                .lock()
                .ok()
                .map(|g| g.clone())
                .unwrap_or_default()
        }
        pub fn get_local_uuid(&self) -> String {
            Self::inner()
                .local_uuid
                .lock()
                .ok()
                .map(|g| g.clone())
                .unwrap_or_default()
        }
        pub fn get_local_account_id(&self) -> String {
            Self::inner()
                .local_account_id
                .lock()
                .ok()
                .map(|g| g.clone())
                .unwrap_or_default()
        }
        pub fn filter_and_group_online_devices(
            &self,
            device_list: &[String],
            oh_based: &mut Vec<String>,
            not_oh_based: &mut Vec<String>,
        ) {
            let _guard = Self::inner().online_devices.lock().ok();
            // Stub: all devices go to oh_based
            for d in device_list {
                oh_based.push(d.clone());
            }
        }
        pub fn add_sync_listener(&self, _caller: &str, _callback: ()) {
            let mut guard = Self::inner().sync_listeners.lock().unwrap();
            guard.insert(_caller.to_string(), ());
        }
        pub fn get_sync_listeners(&self) -> Vec<(String, ())> {
            let guard = Self::inner().sync_listeners.lock().unwrap();
            guard.iter().map(|(k, v)| (k.clone(), *v)).collect()
        }
        pub fn remove_sync_listener(&self, _caller: &str) {
            let mut guard = Self::inner().sync_listeners.lock().unwrap();
            guard.remove(_caller);
        }
        pub fn get_static_characteristic_profile(
            &self,
            _device_id: &str,
            _service_name: &str,
            _char_key: &str,
            _char_profile: &mut CharacteristicProfile,
        ) -> DpResult<()> {
            Err(DpError::DbNotFound)
        }
        pub fn add_static_char_profile_batch(
            &self,
            _profiles: &HashMap<String, CharacteristicProfile>,
        ) {
        }
        pub fn get_device_profile(
            &self,
            _device_id: &str,
            _profile: &mut DeviceProfile,
        ) -> DpResult<()> {
            Err(DpError::DbNotFound)
        }
        pub fn add_device_profile(&self, _profile: &DeviceProfile) {}
        pub fn add_service_profile(&self, _profile: &ServiceProfile) {}
        pub fn add_char_profile(&self, _profile: &CharacteristicProfile) {}
        pub fn delete_device_profile(&self, _device_id: &str) {}
        pub fn delete_service_profile(&self, _device_id: &str, _svc: &str) {}
        pub fn delete_char_profile(
            &self,
            _device_id: &str,
            _svc: &str,
            _char_key: &str,
        ) {
        }
    }
}

mod multi_user_manager_stub {
    use once_cell::sync::OnceCell;

    static INSTANCE: OnceCell<MultiUserManagerInner> = OnceCell::new();
    struct MultiUserManagerInner;

    pub struct MultiUserManager;

    impl MultiUserManager {
        fn inner() -> &'static MultiUserManagerInner {
            INSTANCE.get_or_init(|| MultiUserManagerInner)
        }
        pub fn get_instance() -> &'static MultiUserManager {
            &MultiUserManager
        }
        pub fn get_current_foreground_user_id(&self) -> i32 {
            100
        }
    }
}

mod content_sensor_manager_utils_stub {
    use once_cell::sync::OnceCell;
    static INSTANCE: OnceCell<ContentSensorManagerUtils> = OnceCell::new();
    pub struct ContentSensorManagerUtils;
    impl ContentSensorManagerUtils {
        pub fn get_instance() -> &'static ContentSensorManagerUtils {
            INSTANCE.get_or_init(|| ContentSensorManagerUtils)
        }
        pub fn obtain_local_udid(&self) -> String {
            String::from("local_udid_stub")
        }
        pub fn is_device_e2e_sync(&self) -> bool {
            false
        }
    }
}

mod event_handler_factory_stub {
    use once_cell::sync::OnceCell;
    static INSTANCE: OnceCell<EventHandlerFactory> = OnceCell::new();
    pub struct EventHandlerFactory;
    impl EventHandlerFactory {
        pub fn get_instance() -> &'static EventHandlerFactory {
            INSTANCE.get_or_init(|| EventHandlerFactory)
        }
        pub fn get_event_handler(&self) -> Option<()> {
            None
        }
    }
}

// ---------------------------------------------------------------------------
// DeviceProfileManager singleton
// ---------------------------------------------------------------------------

static INSTANCE: OnceCell<DeviceProfileManager> = OnceCell::new();

pub struct DeviceProfileManager {
    /// Underlying KV store (wraps DistributedKv via KvStoreTrait).
    kv_store: Mutex<Option<Arc<dyn KvStoreTrait>>>,

    /// Whether the manager has been fully initialised.
    is_inited: AtomicBool,

    /// Phase-1 init flag — true while the first init is in progress.
    /// During this phase Put* calls accumulate entries in `put_temp_cache`
    /// instead of writing to the store directly.
    is_first: AtomicBool,

    /// Temp cache for Put* entries during phase-1 initialisation.
    put_temp_cache: Mutex<HashMap<String, String>>,

    /// Mutex serialising access to the dynamic store (replaces C++ dynamicStoreMutex_).
    dynamic_store_mutex: Mutex<()>,

    /// Mutex for the DP sync adapter (replaces C++ isAdapterLoadLock_).
    adapter_load_mutex: Mutex<()>,

    /// Whether the DP sync adapter shared library has been loaded.
    adapter_loaded: Mutex<bool>,

    /// The DP sync adapter (used for non-OHOS device sync).
    /// In C++ this is a dlopen'd shared_ptr<IDPSyncAdapter>.
    dp_sync_adapter: Mutex<Option<Arc<dyn DpSyncAdapterTrait>>>,
}

/// Trait for the DP sync adapter (loaded dynamically in C++).
pub trait DpSyncAdapterTrait: Send + Sync {
    fn initialize(&self) -> DpResult<()>;
    fn release(&self);
    fn detect_remote_dp_version(&self, device_id: &str) -> DpResult<()>;
    fn sync_profile(
        &self,
        device_list: &[String],
        sync_callback: (),
    ) -> DpResult<()>;
    fn not_oh_base_device_online(
        &self,
        udid: &str,
        network_id: &str,
        is_p2p: bool,
    ) -> DpResult<()>;
    fn fix_diff_profiles(&self, _profiles: &[String]) -> DpResult<()>;
}

/// Trait for sync completed callback (IRemoteObject in C++).
pub trait SyncCompletedCallback: Send + Sync {
    fn on_sync_completed(&self, results: &HashMap<String, SyncStatus>);
}

// ---------------------------------------------------------------------------
// DeviceProfileManager implementation
// ---------------------------------------------------------------------------

impl DeviceProfileManager {
    /// Get the singleton instance (legacy name).
    pub fn get_instance() -> &'static DeviceProfileManager {
        INSTANCE.get_or_init(|| DeviceProfileManager {
            kv_store: Mutex::new(None),
            is_inited: AtomicBool::new(false),
            is_first: AtomicBool::new(true),
            put_temp_cache: Mutex::new(HashMap::new()),
            dynamic_store_mutex: Mutex::new(()),
            adapter_load_mutex: Mutex::new(()),
            adapter_loaded: Mutex::new(false),
            dp_sync_adapter: Mutex::new(None),
        })
    }

    /// Get the singleton instance.
    pub fn instance() -> &'static DeviceProfileManager {
        Self::get_instance()
    }

    // ------------------------------------------------------------------
    // Lifecycle: init / uninit / reinit
    // ------------------------------------------------------------------

    /// Initialise the device profile manager and its KV store.
    pub fn init(&self) -> DpResult<()> {
        info!("{}: init called", TAG);

        {
            let _lock = self.dynamic_store_mutex.lock().map_err(|e| {
                error!("{}: failed to acquire dynamic_store_mutex: {:?}", TAG, e);
                DpError::DeviceProfileManagerInitFail
            })?;

            // In C++ the constructor arguments are:
            //   KVAdapter(APP_ID, STORE_ID, dataChangeListener, syncListener, deathListener, TYPE_DYNAMICAL)
            // For the Rust translation we use a stub KvStoreTrait.
            // The actual KvStoreTrait implementation is injected by higher layers.
            // For now we check if a store was registered externally via set_kv_store.
            let store = self.kv_store.lock().map_err(|e| {
                error!("{}: failed to acquire kv_store lock: {:?}", TAG, e);
                DpError::DeviceProfileManagerInitFail
            })?;
            if store.is_none() {
                error!(
                    "{}: kv_store not registered before init; call set_kv_store() first",
                    TAG
                );
                return Err(DpError::KvStoreInitFail);
            }
            // Already initialised: the store was set externally and presumably
            // initialised.  In the real system the store would be created here.
        }

        // Determine is_first by checking whether there is any local profile data.
        {
            let local_device_id = content_sensor_manager_utils_stub::ContentSensorManagerUtils::get_instance()
                .obtain_local_udid();
            let db_key_prefix =
                profile_utils::generate_device_profile_key(&local_device_id);
            let mut values: HashMap<String, String> = HashMap::new();
            let _lock = self.dynamic_store_mutex.lock().map_err(|_| {
                DpError::DeviceProfileManagerInitFail
            })?;
            let kv = self.kv_store.lock().map_err(|_| {
                DpError::DeviceProfileManagerInitFail
            })?;
            if let Some(ref store) = *kv {
                let status = store.get_by_prefix(&db_key_prefix, &mut values);
                if status.is_ok() {
                    self.is_first.store(values.is_empty(), Ordering::SeqCst);
                }
            }
        }

        // Load DP sync adapter (stub: no dlopen on Rust side).
        self.load_dp_sync_adapter();

        self.is_inited.store(true, Ordering::SeqCst);
        info!("{}: init finished successfully", TAG);
        Ok(())
    }

    /// Uninitialise and release resources.
    pub fn uninit(&self) -> DpResult<()> {
        info!("{}: uninit called", TAG);

        {
            let _lock = self.dynamic_store_mutex.lock().map_err(|_| {
                DpError::DeviceProfileManagerUninitFail
            })?;
            let mut store = self.kv_store.lock().map_err(|_| {
                DpError::DeviceProfileManagerUninitFail
            })?;
            if let Some(ref kv) = *store {
                let _ = kv.uninit();
            }
            *store = None;
        }

        {
            let mut cache = self.put_temp_cache.lock().map_err(|_| {
                DpError::DeviceProfileManagerUninitFail
            })?;
            cache.clear();
        }

        self.unload_dp_sync_adapter();
        self.is_inited.store(false, Ordering::SeqCst);
        Ok(())
    }

    /// Re-initialise (uninit + init).
    pub fn reinit(&self) -> DpResult<()> {
        info!("{}: reinit called", TAG);
        self.uninit()?;
        self.init()
    }

    /// Set the KV store externally (before calling init).
    pub fn set_kv_store(&self, store: Arc<dyn KvStoreTrait>) {
        let mut guard = self.kv_store.lock().unwrap();
        *guard = Some(store);
    }

    // ------------------------------------------------------------------
    // PutDeviceProfile
    // ------------------------------------------------------------------

    pub fn put_device_profile(&self, device_profile: &DeviceProfile) -> DpResult<()> {
        debug!(
            "{}: put_device_profile deviceId={}",
            TAG,
            profile_utils::get_anony_string(&device_profile.device_id)
        );

        if !profile_utils::is_dev_profile_valid(device_profile) {
            error!("{}: device profile is invalid", TAG);
            return Err(DpError::InvalidParams);
        }

        let mut entries: HashMap<String, String> = HashMap::new();

        if device_profile.is_multi_user {
            profile_utils::device_profile_to_entries(device_profile, &mut entries, true);
            if multi_user_manager_stub::MultiUserManager::get_instance()
                .get_current_foreground_user_id()
                == device_profile.user_id
            {
                profile_utils::device_profile_to_entries(device_profile, &mut entries, false);
            } else {
                info!(
                    "{}: the profile does not belong to the current user.",
                    TAG
                );
            }
        } else {
            profile_utils::device_profile_to_entries(device_profile, &mut entries, false);
        }

        if self.is_first.load(Ordering::SeqCst) {
            self.add_to_put_temp_cache(&entries);
            return Ok(());
        }

        {
            let _lock = self.dynamic_store_mutex.lock().map_err(|_| {
                DpError::DeviceProfileManagerPutFail
            })?;
            let kv = self.kv_store.lock().map_err(|_| {
                DpError::DeviceProfileManagerPutFail
            })?;
            match *kv {
                Some(ref store) => {
                    store
                        .put_batch(&entries)
                        .map_err(|_| DpError::DbPutFail)?;
                }
                None => {
                    error!("{}: deviceProfileStore is nullptr!", TAG);
                    return Err(DpError::KvStoreGetFail);
                }
            }
        }

        debug!("{}: PutDeviceProfile success", TAG);
        Ok(())
    }

    // ------------------------------------------------------------------
    // PutServiceProfile
    // ------------------------------------------------------------------

    pub fn put_service_profile(
        &self,
        service_profile: &ServiceProfile,
    ) -> DpResult<()> {
        debug!(
            "{}: put_service_profile svc={}",
            TAG, service_profile.service_name
        );

        if !profile_utils::is_svr_profile_valid(service_profile) {
            error!("{}: service profile is invalid", TAG);
            return Err(DpError::InvalidParams);
        }

        let mut entries: HashMap<String, String> = HashMap::new();

        if service_profile.is_multi_user {
            profile_utils::service_profile_to_entries(service_profile, &mut entries, true);
            if multi_user_manager_stub::MultiUserManager::get_instance()
                .get_current_foreground_user_id()
                == service_profile.user_id
            {
                profile_utils::service_profile_to_entries(
                    service_profile,
                    &mut entries,
                    false,
                );
            } else {
                info!(
                    "{}: the profile does not belong to the current user.",
                    TAG
                );
            }
        } else {
            profile_utils::service_profile_to_entries(
                service_profile,
                &mut entries,
                false,
            );
        }

        if self.is_first.load(Ordering::SeqCst) {
            self.add_to_put_temp_cache(&entries);
            return Ok(());
        }

        {
            let _lock = self.dynamic_store_mutex.lock().map_err(|_| {
                DpError::DeviceProfileManagerPutFail
            })?;
            let kv = self.kv_store.lock().map_err(|_| {
                DpError::DeviceProfileManagerPutFail
            })?;
            match *kv {
                Some(ref store) => {
                    store
                        .put_batch(&entries)
                        .map_err(|_| DpError::DbPutFail)?;
                }
                None => {
                    error!("{}: deviceProfileStore is nullptr!", TAG);
                    return Err(DpError::KvStoreGetFail);
                }
            }
        }

        debug!("{}: PutServiceProfile success", TAG);
        Ok(())
    }

    // ------------------------------------------------------------------
    // PutServiceProfileBatch
    // ------------------------------------------------------------------

    pub fn put_service_profile_batch(
        &self,
        service_profiles: &[ServiceProfile],
    ) -> DpResult<()> {
        debug!("{}: put_service_profile_batch count={}", TAG, service_profiles.len());

        let mut entries: HashMap<String, String> = HashMap::new();
        for sp in service_profiles {
            if !profile_utils::is_svr_profile_valid(sp) {
                error!("{}: invalid service profile in batch", TAG);
                continue;
            }
            if sp.is_multi_user {
                profile_utils::service_profile_to_entries(sp, &mut entries, true);
                if multi_user_manager_stub::MultiUserManager::get_instance()
                    .get_current_foreground_user_id()
                    == sp.user_id
                {
                    profile_utils::service_profile_to_entries(sp, &mut entries, false);
                } else {
                    info!(
                        "{}: the profile does not belong to the current user.",
                        TAG
                    );
                }
            } else {
                profile_utils::service_profile_to_entries(sp, &mut entries, false);
            }
        }

        if self.is_first.load(Ordering::SeqCst) {
            self.add_to_put_temp_cache(&entries);
            return Ok(());
        }

        {
            let _lock = self.dynamic_store_mutex.lock().map_err(|_| {
                DpError::DeviceProfileManagerPutFail
            })?;
            let kv = self.kv_store.lock().map_err(|_| {
                DpError::DeviceProfileManagerPutFail
            })?;
            match *kv {
                Some(ref store) => {
                    store
                        .put_batch(&entries)
                        .map_err(|_| DpError::DbPutFail)?;
                }
                None => {
                    error!("{}: deviceProfileStore is nullptr!", TAG);
                    return Err(DpError::KvStoreGetFail);
                }
            }
        }

        debug!("{}: PutServiceProfileBatch success", TAG);
        Ok(())
    }

    // ------------------------------------------------------------------
    // PutCharacteristicProfile
    // ------------------------------------------------------------------

    pub fn put_characteristic_profile(
        &self,
        char_profile: &CharacteristicProfile,
    ) -> DpResult<()> {
        debug!(
            "{}: put_characteristic_profile key={}",
            TAG,
            char_profile.characteristic_key
        );

        if !profile_utils::is_char_profile_valid(char_profile) {
            error!("{}: characteristic profile is invalid", TAG);
            return Err(DpError::InvalidParams);
        }

        let mut entries: HashMap<String, String> = HashMap::new();

        if char_profile.is_multi_user {
            profile_utils::characteristic_profile_to_entries(
                char_profile,
                &mut entries,
                true,
            );
            if multi_user_manager_stub::MultiUserManager::get_instance()
                .get_current_foreground_user_id()
                == char_profile.user_id
            {
                profile_utils::characteristic_profile_to_entries(
                    char_profile,
                    &mut entries,
                    false,
                );
            } else {
                info!(
                    "{}: the profile does not belong to the current user.",
                    TAG
                );
            }
        } else {
            profile_utils::characteristic_profile_to_entries(
                char_profile,
                &mut entries,
                false,
            );
        }

        if self.is_first.load(Ordering::SeqCst) {
            self.add_to_put_temp_cache(&entries);
            return Ok(());
        }

        {
            let _lock = self.dynamic_store_mutex.lock().map_err(|_| {
                DpError::DeviceProfileManagerPutFail
            })?;
            let kv = self.kv_store.lock().map_err(|_| {
                DpError::DeviceProfileManagerPutFail
            })?;
            match *kv {
                Some(ref store) => {
                    store
                        .put_batch(&entries)
                        .map_err(|_| DpError::DbPutFail)?;
                }
                None => {
                    error!("{}: deviceProfileStore is nullptr!", TAG);
                    return Err(DpError::KvStoreGetFail);
                }
            }
        }

        debug!("{}: PutCharacteristicProfile success", TAG);
        Ok(())
    }

    // ------------------------------------------------------------------
    // PutCharacteristicProfileBatch
    // ------------------------------------------------------------------

    pub fn put_characteristic_profile_batch(
        &self,
        char_profiles: &[CharacteristicProfile],
    ) -> DpResult<()> {
        debug!(
            "{}: put_characteristic_profile_batch count={}",
            TAG,
            char_profiles.len()
        );

        let mut entries: HashMap<String, String> = HashMap::new();
        for cp in char_profiles {
            if !profile_utils::is_char_profile_valid(cp) {
                error!("{}: invalid char profile in batch", TAG);
                continue;
            }
            if cp.is_multi_user {
                profile_utils::characteristic_profile_to_entries(
                    cp,
                    &mut entries,
                    true,
                );
                if multi_user_manager_stub::MultiUserManager::get_instance()
                    .get_current_foreground_user_id()
                    == cp.user_id
                {
                    profile_utils::characteristic_profile_to_entries(
                        cp,
                        &mut entries,
                        false,
                    );
                } else {
                    info!(
                        "{}: the profile does not belong to the current user.",
                        TAG
                    );
                }
            } else {
                profile_utils::characteristic_profile_to_entries(
                    cp,
                    &mut entries,
                    false,
                );
            }
        }

        if self.is_first.load(Ordering::SeqCst) {
            self.add_to_put_temp_cache(&entries);
            return Ok(());
        }

        {
            let _lock = self.dynamic_store_mutex.lock().map_err(|_| {
                DpError::DeviceProfileManagerPutFail
            })?;
            let kv = self.kv_store.lock().map_err(|_| {
                DpError::DeviceProfileManagerPutFail
            })?;
            match *kv {
                Some(ref store) => {
                    store
                        .put_batch(&entries)
                        .map_err(|_| DpError::DbPutFail)?;
                }
                None => {
                    error!("{}: deviceProfileStore is nullptr!", TAG);
                    return Err(DpError::KvStoreGetFail);
                }
            }
        }

        debug!("{}: PutCharacteristicProfileBatch success", TAG);
        Ok(())
    }

    // ------------------------------------------------------------------
    // GetDeviceProfile
    // ------------------------------------------------------------------

    pub fn get_device_profile(
        &self,
        device_id: &str,
        device_profile: &mut DeviceProfile,
    ) -> DpResult<()> {
        device_profile.device_id = device_id.to_string();
        let res = self.is_multi_user_valid_device_profile(device_profile);
        if res.is_err() {
            error!(
                "{}: GetDeviceProfile IsMultiUserValid failed, err={:?}",
                TAG, res
            );
            return res;
        }

        {
            let _lock = self
                .dynamic_store_mutex
                .lock()
                .map_err(|_| DpError::DeviceProfileManagerGetFail)?;
            let kv = self.kv_store.lock().map_err(|_| {
                DpError::DeviceProfileManagerGetFail
            })?;
            if let Some(ref store) = *kv {
                profile_control_utils::get_device_profile(
                    store.as_ref(),
                    device_id,
                    device_profile,
                )?;
            } else {
                error!("{}: deviceProfileStore is nullptr!", TAG);
                return Err(DpError::KvStoreGetFail);
            }
        }

        debug!("{}: GetDeviceProfile success", TAG);
        Ok(())
    }

    // ------------------------------------------------------------------
    // GetServiceProfile
    // ------------------------------------------------------------------

    pub fn get_service_profile(
        &self,
        device_id: &str,
        service_name: &str,
        service_profile: &mut ServiceProfile,
    ) -> DpResult<()> {
        service_profile.device_id = device_id.to_string();
        let res = self.is_multi_user_valid_service_profile(service_profile);
        if res.is_err() {
            error!(
                "{}: GetServiceProfile IsMultiUserValid failed, err={:?}",
                TAG, res
            );
            return res;
        }

        {
            let _lock = self
                .dynamic_store_mutex
                .lock()
                .map_err(|_| DpError::DeviceProfileManagerGetFail)?;
            let kv = self.kv_store.lock().map_err(|_| {
                DpError::DeviceProfileManagerGetFail
            })?;
            if let Some(ref store) = *kv {
                profile_control_utils::get_service_profile(
                    store.as_ref(),
                    device_id,
                    service_name,
                    service_profile,
                )?;
            } else {
                error!("{}: deviceProfileStore is nullptr!", TAG);
                return Err(DpError::KvStoreGetFail);
            }
        }

        debug!("{}: GetServiceProfile success", TAG);
        Ok(())
    }

    // ------------------------------------------------------------------
    // GetCharacteristicProfile
    // ------------------------------------------------------------------

    pub fn get_characteristic_profile(
        &self,
        device_id: &str,
        service_name: &str,
        characteristic_key: &str,
        char_profile: &mut CharacteristicProfile,
    ) -> DpResult<()> {
        char_profile.device_id = device_id.to_string();
        let res = self.is_multi_user_valid_char_profile(char_profile);
        if res.is_err() {
            error!(
                "{}: GetCharacteristicProfile IsMultiUserValid failed, err={:?}, devId={}, svr={}, charKey={}",
                TAG,
                res,
                profile_utils::get_anony_string(device_id),
                service_name,
                characteristic_key
            );
            return res;
        }

        {
            let _lock = self
                .dynamic_store_mutex
                .lock()
                .map_err(|_| DpError::DeviceProfileManagerGetFail)?;
            let kv = self.kv_store.lock().map_err(|_| {
                DpError::DeviceProfileManagerGetFail
            })?;
            if let Some(ref store) = *kv {
                profile_control_utils::get_characteristic_profile(
                    store.as_ref(),
                    device_id,
                    service_name,
                    characteristic_key,
                    char_profile,
                )?;
            } else {
                error!("{}: deviceProfileStore is nullptr!", TAG);
                return Err(DpError::KvStoreGetFail);
            }
        }

        debug!("{}: GetCharacteristicProfile success", TAG);
        Ok(())
    }

    // ------------------------------------------------------------------
    // DeleteServiceProfile
    // ------------------------------------------------------------------

    pub fn delete_service_profile(
        &self,
        device_id: &str,
        service_name: &str,
        is_multi_user: bool,
        user_id: i32,
    ) -> DpResult<()> {
        debug!("{}: delete_service_profile", TAG);
        {
            let _lock = self.dynamic_store_mutex.lock().map_err(|_| {
                DpError::DeviceProfileManagerPutFail
            })?;
            let kv = self.kv_store.lock().map_err(|_| {
                DpError::DeviceProfileManagerPutFail
            })?;
            if let Some(ref store) = *kv {
                profile_control_utils::delete_service_profile(
                    store.as_ref(),
                    device_id,
                    service_name,
                    is_multi_user,
                    user_id,
                )?;
            } else {
                error!("{}: deviceProfileStore is nullptr!", TAG);
                return Err(DpError::KvStoreGetFail);
            }
        }
        debug!("{}: DeleteServiceProfile success", TAG);
        Ok(())
    }

    // ------------------------------------------------------------------
    // DeleteCharacteristicProfile
    // ------------------------------------------------------------------

    pub fn delete_characteristic_profile(
        &self,
        device_id: &str,
        service_name: &str,
        characteristic_key: &str,
        is_multi_user: bool,
        user_id: i32,
    ) -> DpResult<()> {
        debug!("{}: delete_characteristic_profile", TAG);
        {
            let _lock = self.dynamic_store_mutex.lock().map_err(|_| {
                DpError::DeviceProfileManagerPutFail
            })?;
            let kv = self.kv_store.lock().map_err(|_| {
                DpError::DeviceProfileManagerPutFail
            })?;
            if let Some(ref store) = *kv {
                profile_control_utils::delete_characteristic_profile(
                    store.as_ref(),
                    device_id,
                    service_name,
                    characteristic_key,
                    is_multi_user,
                    user_id,
                )?;
            } else {
                error!("{}: deviceProfileStore is nullptr!", TAG);
                return Err(DpError::KvStoreGetFail);
            }
        }
        debug!("{}: DeleteCharacteristicProfile success", TAG);
        Ok(())
    }

    // ------------------------------------------------------------------
    // DeleteRemovedUserData
    // ------------------------------------------------------------------

    pub fn delete_removed_user_data(&self, user_id: i32) -> DpResult<()> {
        const MIN_USER_ID: i32 = 0;
        const MAX_USER_ID: i32 = 1000;

        if user_id < MIN_USER_ID || user_id > MAX_USER_ID {
            error!("{}: Invalid userId: {}", TAG, user_id);
            return Err(DpError::InvalidParam);
        }

        let mut all_local_entries: HashMap<String, String> = HashMap::new();
        let mut keys_to_delete: Vec<String> = Vec::new();
        let local_device_id = profile_cache_stub::ProfileCache::get_instance()
            .get_local_udid();
        if local_device_id.is_empty() {
            error!("{}: GetLocalUdid fail", TAG);
            return Err(DpError::DbNotFound);
        }

        let get_ret =
            self.get_profiles_by_key_prefix(&local_device_id, &mut all_local_entries);
        if get_ret.is_err() {
            error!(
                "{}: GetLocalProfile fail, deviceId={}, err={:?}",
                TAG,
                profile_utils::get_anony_string(&local_device_id),
                get_ret
            );
            return get_ret;
        }

        for (key, _) in &all_local_entries {
            if user_id == profile_utils::get_user_id_from_db_key(key) {
                keys_to_delete.push(key.clone());
            }
        }

        if keys_to_delete.is_empty() {
            info!(
                "{}: userId {} has no multi-user data.",
                TAG, user_id
            );
            return Ok(());
        }

        {
            let _lock = self
                .dynamic_store_mutex
                .lock()
                .map_err(|_| DpError::DbDeleteFail)?;
            let kv = self.kv_store.lock().map_err(|_| DpError::DbDeleteFail)?;
            match *kv {
                Some(ref store) => {
                    store
                        .delete_batch(&keys_to_delete)
                        .map_err(|_| DpError::DbDeleteFail)?;
                }
                None => {
                    error!(
                        "{}: dynamicProfileStore is nullptr!",
                        TAG
                    );
                    return Err(DpError::KvStoreGetFail);
                }
            }
        }

        Ok(())
    }

    // ------------------------------------------------------------------
    // GetAllDeviceProfile / GetAllServiceProfile / GetAllCharacteristicProfile
    // ------------------------------------------------------------------

    pub fn get_all_device_profile(
        &self,
        device_profiles: &mut Vec<DeviceProfile>,
    ) -> DpResult<()> {
        debug!("{}: get_all_device_profile", TAG);
        {
            let _lock = self.dynamic_store_mutex.lock().map_err(|_| {
                DpError::DeviceProfileManagerGetFail
            })?;
            let kv = self.kv_store.lock().map_err(|_| {
                DpError::DeviceProfileManagerGetFail
            })?;
            if let Some(ref store) = *kv {
                profile_control_utils::get_all_device_profile(
                    store.as_ref(),
                    device_profiles,
                )?;
            } else {
                error!("{}: deviceProfileStore is nullptr!", TAG);
                return Err(DpError::KvStoreGetFail);
            }
        }
        debug!("{}: GetAllDeviceProfile success", TAG);
        Ok(())
    }

    pub fn get_all_service_profile(
        &self,
        service_profiles: &mut Vec<ServiceProfile>,
    ) -> DpResult<()> {
        debug!("{}: get_all_service_profile", TAG);
        {
            let _lock = self.dynamic_store_mutex.lock().map_err(|_| {
                DpError::DeviceProfileManagerGetFail
            })?;
            let kv = self.kv_store.lock().map_err(|_| {
                DpError::DeviceProfileManagerGetFail
            })?;
            if let Some(ref store) = *kv {
                profile_control_utils::get_all_service_profile(
                    store.as_ref(),
                    service_profiles,
                )?;
            } else {
                error!("{}: deviceProfileStore is nullptr!", TAG);
                return Err(DpError::KvStoreGetFail);
            }
        }
        debug!("{}: GetAllServiceProfile success", TAG);
        Ok(())
    }

    pub fn get_all_characteristic_profile(
        &self,
        char_profiles: &mut Vec<CharacteristicProfile>,
    ) -> DpResult<()> {
        debug!("{}: get_all_characteristic_profile", TAG);
        {
            let _lock = self.dynamic_store_mutex.lock().map_err(|_| {
                DpError::DeviceProfileManagerGetFail
            })?;
            let kv = self.kv_store.lock().map_err(|_| {
                DpError::DeviceProfileManagerGetFail
            })?;
            if let Some(ref store) = *kv {
                profile_control_utils::get_all_characteristic_profile(
                    store.as_ref(),
                    char_profiles,
                )?;
            } else {
                error!("{}: deviceProfileStore is nullptr!", TAG);
                return Err(DpError::KvStoreGetFail);
            }
        }
        debug!("{}: GetAllCharacteristicProfile success", TAG);
        Ok(())
    }

    // ------------------------------------------------------------------
    // SyncDeviceProfile
    // ------------------------------------------------------------------

    /// Sync device profiles with remote devices.
    /// `sync_options` specifies the device list and sync mode.
    /// `sync_completed_callback` receives the results.
    pub fn sync_device_profile(
        &self,
        sync_options: &DpSyncOptions,
        sync_completed_callback: Option<Arc<dyn SyncCompletedCallback>>,
    ) -> DpResult<()> {
        info!("{}: sync_device_profile called", TAG);

        if sync_completed_callback.is_none() {
            error!("{}: syncCompletedCallback is null", TAG);
            return Err(DpError::InvalidParams);
        }

        let mut oh_based_devices: Vec<String> = Vec::new();
        let mut not_oh_based_devices: Vec<String> = Vec::new();
        profile_cache_stub::ProfileCache::get_instance()
            .filter_and_group_online_devices(
                &sync_options.sync_device_ids,
                &mut oh_based_devices,
                &mut not_oh_based_devices,
            );

        if oh_based_devices.is_empty() && not_oh_based_devices.is_empty() {
            error!("{}: no valid devices to sync", TAG);
            return Err(DpError::InvalidParams);
        }

        if !oh_based_devices.is_empty() {
            profile_cache_stub::ProfileCache::get_instance()
                .add_sync_listener("caller", ());
            {
                let _lock = self
                    .dynamic_store_mutex
                    .lock()
                    .map_err(|_| DpError::SyncFail)?;
                let kv = self.kv_store.lock().map_err(|_| DpError::SyncFail)?;
                match *kv {
                    Some(ref store) => {
                        store
                            .sync(&oh_based_devices, sync_options.sync_mode)
                            .map_err(|_| DpError::SyncFail)?;
                    }
                    None => {
                        error!("{}: deviceProfileStore is nullptr", TAG);
                        return Err(DpError::SyncFail);
                    }
                }
            }
        }

        if !not_oh_based_devices.is_empty() {
            // In C++ this is posted to a detached thread; we run it sequentially.
            let _ = self.sync_with_not_oh_based_device(
                &not_oh_based_devices,
                "caller",
                sync_completed_callback.clone(),
            );
        }

        info!("{}: SyncDeviceProfile success", TAG);
        Ok(())
    }

    // ------------------------------------------------------------------
    // GetEntriesByKeys
    // ------------------------------------------------------------------

    pub fn get_entries_by_keys(&self, keys: &[String]) -> Vec<KvEntry> {
        debug!("{}: get_entries_by_keys count={}", TAG, keys.len());
        let mut entries: Vec<KvEntry> = Vec::new();

        if keys.is_empty() {
            warn!("{}: keys empty", TAG);
            return entries;
        }

        {
            let _lock = match self.dynamic_store_mutex.lock() {
                Ok(l) => l,
                Err(_) => return entries,
            };
            let kv = match self.kv_store.lock() {
                Ok(k) => k,
                Err(_) => return entries,
            };
            let store = match *kv {
                Some(ref s) => s,
                None => {
                    error!("{}: dynamicProfileStore is nullptr!", TAG);
                    return entries;
                }
            };

            for key in keys {
                let mut value = String::new();
                if store.get(key, &mut value).is_ok() {
                    entries.push(KvEntry {
                        key: key.clone(),
                        value,
                    });
                }
            }
        }

        entries
    }

    // ------------------------------------------------------------------
    // Phase-1 init cache helpers
    // ------------------------------------------------------------------

    /// Save accumulated put_temp_cache entries into the real KV store.
    pub fn save_put_temp_cache(
        &self,
        entries: &mut HashMap<String, String>,
    ) -> DpResult<()> {
        info!(
            "{}: save_put_temp_cache business entries.size={}",
            TAG,
            entries.len()
        );

        {
            let mut cache = self.put_temp_cache.lock().map_err(|_| {
                DpError::DbPutFail
            })?;
            if !cache.is_empty() {
                for (key, value) in cache.iter() {
                    entries.insert(key.clone(), value.clone());
                }
            }
        }

        if entries.is_empty() {
            warn!("{}: all entries empty!", TAG);
            self.is_first.store(false, Ordering::SeqCst);
            if let Ok(mut cache) = self.put_temp_cache.lock() {
                cache.clear();
            }
            return Ok(());
        }

        info!("{}: all entries.size={}", TAG, entries.len());

        {
            let _lock = self.dynamic_store_mutex.lock().map_err(|_| {
                DpError::DbPutFail
            })?;
            let kv = self.kv_store.lock().map_err(|_| DpError::DbPutFail)?;
            match *kv {
                Some(ref store) => {
                    store.put_batch(entries).map_err(|e| {
                        error!("{}: PutBatch fail! err={:?}", TAG, e);
                        DpError::DbPutFail
                    })?;
                }
                None => {
                    error!("{}: deviceProfileStore is nullptr!", TAG);
                    return Err(DpError::KvStoreGetFail);
                }
            }
        }

        self.is_first.store(false, Ordering::SeqCst);
        if let Ok(mut cache) = self.put_temp_cache.lock() {
            cache.clear();
        }

        info!("{}: put all entries success", TAG);
        Ok(())
    }

    /// Check whether we are still in the first DB init phase.
    pub fn is_first_init_db(&self) -> bool {
        self.is_first.load(Ordering::SeqCst)
    }

    /// Reset the first-init flag (e.g. after a user switch).
    pub fn reset_first(&self) {
        self.is_first.store(false, Ordering::SeqCst);
    }

    // ------------------------------------------------------------------
    // OnDeviceOnline
    // ------------------------------------------------------------------

    pub fn on_device_online(&self, device_info: &TrustedDeviceInfo) {
        info!(
            "{}: on_device_online deviceInfo={:?}",
            TAG, device_info
        );
        self.fix_data_on_device_online(device_info);
        self.notify_not_oh_base_online(device_info);

        if content_sensor_manager_utils_stub::ContentSensorManagerUtils::get_instance()
            .is_device_e2e_sync()
        {
            info!(
                "{}: need E2ESync, deviceInfo={:?}",
                TAG, device_info
            );
            self.e2e_sync_dynamic_profile(device_info);
            StaticProfileManager::get_instance()
                .e2e_sync_static_profile(device_info);
        }
    }

    // ------------------------------------------------------------------
    // OnUserChange
    // ------------------------------------------------------------------

    pub fn on_user_change(
        &self,
        last_user_id: i32,
        cur_user_id: i32,
    ) {
        info!(
            "{}: on_user_change lastUserId={}, curUserId={}",
            TAG, last_user_id, cur_user_id
        );

        if last_user_id == cur_user_id {
            warn!("{}: user not change", TAG);
            return;
        }

        let local_udid =
            profile_cache_stub::ProfileCache::get_instance().get_local_udid();
        if local_udid.is_empty() {
            error!("{}: GetLocalUdid fail", TAG);
            return;
        }

        let mut profile_map: HashMap<String, String> = HashMap::new();
        if self
            .get_profiles_by_key_prefix(&local_udid, &mut profile_map)
            .is_err()
            || profile_map.is_empty()
        {
            error!("{}: Get All Local Profiles fail", TAG);
            return;
        }

        let mut last_user_db_keys_without_uid: HashSet<String> = HashSet::new();
        let mut cur_user_profiles: HashMap<String, String> = HashMap::new();

        for (key, value) in &profile_map {
            let user_id = profile_utils::get_user_id_from_db_key(key);
            if user_id != DEFAULT_USER_ID && user_id == last_user_id {
                let db_key_without_uid =
                    profile_utils::remove_user_id_from_db_key(key);
                if !db_key_without_uid.is_empty() {
                    last_user_db_keys_without_uid.insert(db_key_without_uid);
                }
            }
            if user_id != DEFAULT_USER_ID && user_id == cur_user_id {
                cur_user_profiles.insert(key.clone(), value.clone());
            }
        }

        let mut cur_user_profiles_without_uid: HashMap<String, String> =
            HashMap::new();
        for (key, value) in &cur_user_profiles {
            let db_key_without_uid =
                profile_utils::remove_user_id_from_db_key(key);
            if !db_key_without_uid.is_empty() {
                last_user_db_keys_without_uid.remove(&db_key_without_uid);
                cur_user_profiles_without_uid
                    .insert(db_key_without_uid, value.clone());
            }
        }

        if let Err(e) =
            self.save_batch_by_keys(&cur_user_profiles_without_uid)
        {
            error!("{}: SaveBatchByKeys fail err={:?}", TAG, e);
            return;
        }

        let del_keys: Vec<String> =
            last_user_db_keys_without_uid.into_iter().collect();
        if let Err(e) = self.delete_batch_by_keys(&del_keys) {
            error!("{}: DeleteBatchByKeys fail err={:?}", TAG, e);
        }
    }

    // ------------------------------------------------------------------
    // IsSameAccount / HasTrustP2PRelation
    // ------------------------------------------------------------------

    pub fn is_same_account(
        &self,
        device_id: &str,
        _user_id: i32,
    ) -> bool {
        if device_id.is_empty() {
            error!("{}: is_same_account param invalid", TAG);
            return false;
        }

        let mut params: HashMap<String, String> = HashMap::new();
        params.insert("bundleName".to_string(), String::new());
        params.insert(
            "bindType".to_string(),
            (BindType::SameAccount as u32).to_string(),
        );
        params.insert(
            "status".to_string(),
            (Status::Active as i32).to_string(),
        );

        let mut profiles: Vec<AccessControlProfile> = Vec::new();
        let res = trust_profile_manager_stub::TrustProfileManager::get_instance()
            .get_access_control_profile(&params, &mut profiles);
        if res.is_err() || profiles.is_empty() {
            error!(
                "{}: GetAccessControlProfile failed, res={:?}",
                TAG, res
            );
            return false;
        }

        for item in &profiles {
            if item.trust_device_id == device_id {
                info!("{}: profile has the same account", TAG);
                return true;
            }
        }
        false
    }

    pub fn has_trust_p2p_relation(
        &self,
        device_id: &str,
        _user_id: i32,
    ) -> bool {
        if device_id.is_empty() {
            error!("{}: has_trust_p2p_relation param invalid", TAG);
            return false;
        }

        let mut params: HashMap<String, String> = HashMap::new();
        params.insert("bundleName".to_string(), String::new());
        params.insert(
            "bindType".to_string(),
            (BindType::PointToPoint as u32).to_string(),
        );
        params.insert(
            "status".to_string(),
            (Status::Active as i32).to_string(),
        );

        let mut profiles: Vec<AccessControlProfile> = Vec::new();
        let res = trust_profile_manager_stub::TrustProfileManager::get_instance()
            .get_access_control_profile(&params, &mut profiles);
        if res.is_err() || profiles.is_empty() {
            error!(
                "{}: GetAccessControlProfile failed, res={:?}",
                TAG, res
            );
            return false;
        }

        for item in &profiles {
            if item.trust_device_id == device_id {
                info!("{}: profile has the trust p2p relationship", TAG);
                return true;
            }
        }
        false
    }

    // ------------------------------------------------------------------
    // Private helper methods
    // ------------------------------------------------------------------

    fn add_to_put_temp_cache(
        &self,
        values: &HashMap<String, String>,
    ) {
        if values.is_empty() {
            warn!("{}: values empty!", TAG);
            return;
        }
        info!("{}: values.size={}", TAG, values.len());
        if let Ok(mut cache) = self.put_temp_cache.lock() {
            for (key, value) in values {
                cache.insert(key.clone(), value.clone());
            }
        }
    }

    fn fix_data_on_device_online(
        &self,
        device_info: &TrustedDeviceInfo,
    ) {
        info!("{}: fix_data_on_device_online", TAG);

        if device_info.network_id.is_empty() {
            error!("{}: networkId is empty!", TAG);
            return;
        }

        let local_udid =
            profile_cache_stub::ProfileCache::get_instance().get_local_udid();
        let local_uuid =
            profile_cache_stub::ProfileCache::get_instance().get_local_uuid();
        if local_udid.is_empty() || local_uuid.is_empty() {
            error!("{}: Get local udid/uuid fail.", TAG);
            return;
        }

        let mut local_data_by_owner: HashMap<String, String> = HashMap::new();
        if self
            .get_profiles_by_owner(&local_uuid, &mut local_data_by_owner)
            .is_err()
        {
            error!(
                "{}: GetProfilesByOwner fail, localUuid={}",
                TAG,
                profile_utils::get_anony_string(&local_uuid)
            );
            return;
        }

        self.fix_local_data(&local_udid, &local_data_by_owner);

        if device_info.udid.is_empty() {
            error!(
                "{}: remoteUdid empty. remoteNetworkId={}",
                TAG,
                profile_utils::get_anony_string(&device_info.network_id)
            );
            return;
        }

        // In C++: if (deviceInfo.GetOsType() != OHOS_TYPE)
        // We use os_type == 0 as unknown/non-OH
        if device_info.device_type != "OHOS" {
            self.fix_remote_data_when_peer_is_non_oh(&device_info.udid);
            return;
        }

        self.fix_remote_data_when_peer_is_oh_base(
            &device_info.udid,
            &local_data_by_owner,
        );
    }

    fn notify_not_oh_base_online(
        &self,
        device_info: &TrustedDeviceInfo,
    ) {
        info!("{}: notify_not_oh_base_online", TAG);

        if device_info.network_id.is_empty() {
            error!("{}: networkId is empty!", TAG);
            return;
        }

        if device_info.device_type == "OHOS" {
            debug!(
                "{}: device is ohbase. networkId={}",
                TAG,
                profile_utils::get_anony_string(&device_info.network_id)
            );
            return;
        }

        if !profile_utils::is_p2p(0) {
            debug!(
                "{}: is not point 2 point. remoteNetworkId={}",
                TAG,
                profile_utils::get_anony_string(&device_info.network_id)
            );
            return;
        }

        if device_info.udid.is_empty() {
            error!(
                "{}: remoteUdid empty",
                TAG
            );
            return;
        }

        let _lock = self.adapter_load_mutex.lock();
        let adapter = self.dp_sync_adapter.lock();
        if let (Ok(_lock), Ok(adapter_guard)) = (_lock, adapter) {
            if let Some(ref sync_adapter) = *adapter_guard {
                let _ = sync_adapter.not_oh_base_device_online(
                    &device_info.udid,
                    &device_info.network_id,
                    profile_utils::is_p2p(0),
                );
            }
        }
    }

    fn e2e_sync_dynamic_profile(
        &self,
        device_info: &TrustedDeviceInfo,
    ) {
        info!("{}: e2e_sync_dynamic_profile", TAG);

        if device_info.network_id.is_empty() {
            error!("{}: networkId is empty!", TAG);
            return;
        }

        if device_info.device_type != "OHOS" {
            info!(
                "{}: device is not ohbase. remoteNetworkId={}",
                TAG,
                profile_utils::get_anony_string(&device_info.network_id)
            );
            return;
        }

        {
            let _lock = self.dynamic_store_mutex.lock();
            let kv = self.kv_store.lock();
            if let (Ok(_lock), Ok(kv_guard)) = (_lock, kv) {
                if let Some(ref store) = *kv_guard {
                    let sync_result = store.sync(
                        &[device_info.network_id.clone()],
                        SyncMode::PushPull,
                    );
                    if sync_result.is_err() {
                        error!(
                            "{}: E2ESyncDynamicProfile fail, err={:?}",
                            TAG, sync_result
                        );
                    } else {
                        info!(
                            "{}: E2ESyncDynamicProfile success!",
                            TAG
                        );
                    }
                }
            }
        }
    }

    fn fix_local_data(
        &self,
        local_udid: &str,
        local_data_by_owner: &HashMap<String, String>,
    ) {
        debug!(
            "{}: fix_local_data localUdid={}, localDataByOwner.size={}",
            TAG,
            profile_utils::get_anony_string(local_udid),
            local_data_by_owner.len()
        );

        if local_data_by_owner.is_empty() {
            return;
        }

        let mut local_data_by_key_prefix: HashMap<String, String> =
            HashMap::new();
        if self
            .get_profiles_by_key_prefix(
                local_udid,
                &mut local_data_by_key_prefix,
            )
            .is_err()
        {
            error!(
                "{}: GetProfilesByKeyPrefix fail, localUdid={}",
                TAG,
                profile_utils::get_anony_string(local_udid)
            );
            return;
        }

        debug!(
            "{}: localDataByKeyPrefix.size={}",
            TAG,
            local_data_by_key_prefix.len()
        );
        if local_data_by_key_prefix.is_empty() {
            return;
        }

        let mut del_keys: Vec<String> = Vec::new();
        for key in local_data_by_key_prefix.keys() {
            if !local_data_by_owner.contains_key(key) {
                info!(
                    "{}: delKey: {}",
                    TAG,
                    profile_utils::get_db_key_anony_string(key)
                );
                del_keys.push(key.clone());
            }
        }

        debug!("{}: delKeys.size={}", TAG, del_keys.len());
        if !del_keys.is_empty() {
            if self.delete_batch_by_keys(&del_keys).is_err() {
                error!(
                    "{}: DeleteBatchByKeys fail, localUdid={}",
                    TAG,
                    profile_utils::get_anony_string(local_udid)
                );
            }
        }
    }

    fn fix_remote_data_when_peer_is_non_oh(
        &self,
        remote_udid: &str,
    ) {
        debug!(
            "{}: fix_remote_data_when_peer_is_non_oh remoteUdid={}",
            TAG,
            profile_utils::get_anony_string(remote_udid)
        );

        let mut remote_data_by_key_prefix: HashMap<String, String> =
            HashMap::new();
        if self
            .get_profiles_by_key_prefix(
                remote_udid,
                &mut remote_data_by_key_prefix,
            )
            .is_err()
        {
            error!(
                "{}: GetProfilesByKeyPrefix fail, remoteUdid={}",
                TAG,
                profile_utils::get_anony_string(remote_udid)
            );
            return;
        }

        let mut del_keys: Vec<String> = Vec::new();
        for key in remote_data_by_key_prefix.keys() {
            let mut res: Vec<String> = Vec::new();
            if profile_utils::split_string(key, SEPARATOR, &mut res).is_err()
                || res.len() < NUM_3
            {
                warn!(
                    "{}: SplitString fail, key: {}",
                    TAG,
                    profile_utils::get_db_key_anony_string(key)
                );
                continue;
            }
            if profile_utils::ends_with(&res[NUM_2], OH_PROFILE_SUFFIX) {
                info!(
                    "{}: delKey: {}",
                    TAG,
                    profile_utils::get_db_key_anony_string(key)
                );
                del_keys.push(key.clone());
                continue;
            }
            if (res[0] == SVR_PREFIX || res[0] == CHAR_PREFIX)
                && NON_OHBASE_NEED_CLEAR_SVR_NAMES.contains(&res[NUM_2])
            {
                info!(
                    "{}: delKey: {}",
                    TAG,
                    profile_utils::get_db_key_anony_string(key)
                );
                del_keys.push(key.clone());
                continue;
            }
        }

        debug!("{}: delKeys.size={}", TAG, del_keys.len());
        if !del_keys.is_empty() {
            if self.delete_batch_by_keys(&del_keys).is_err() {
                error!(
                    "{}: DeleteBatchByKeys fail, remoteUdid={}",
                    TAG,
                    profile_utils::get_anony_string(remote_udid)
                );
            }
        }
    }

    fn fix_remote_data_when_peer_is_oh_base(
        &self,
        remote_udid: &str,
        local_data_by_owner: &HashMap<String, String>,
    ) {
        debug!(
            "{}: fix_remote_data_when_peer_is_oh_base remoteUdid={}",
            TAG,
            profile_utils::get_anony_string(remote_udid)
        );

        let mut del_keys: Vec<String> = Vec::new();
        for key in local_data_by_owner.keys() {
            if key.contains(remote_udid) {
                info!(
                    "{}: delKey: {}",
                    TAG,
                    profile_utils::get_db_key_anony_string(key)
                );
                del_keys.push(key.clone());
            }
        }

        debug!("{}: delKeys.size={}", TAG, del_keys.len());
        if !del_keys.is_empty() {
            let kv = self.kv_store.lock();
            if let Ok(kv_guard) = kv {
                if let Some(ref store) = *kv_guard {
                    if store.delete_batch(&del_keys).is_err() {
                        error!(
                            "{}: DeleteBatch failed, remoteUdid={}",
                            TAG,
                            profile_utils::get_anony_string(remote_udid)
                        );
                    }
                }
            }
        }
    }

    fn fix_diff_profiles(&self) {
        info!("{}: fix_diff_profiles called", TAG);
        let _lock = self.adapter_load_mutex.lock();
        let adapter = self.dp_sync_adapter.lock();
        if let (Ok(_l), Ok(adapter_guard)) = (_lock, adapter) {
            if let Some(ref sync_adapter) = *adapter_guard {
                let _ = sync_adapter.fix_diff_profiles(&[]);
            }
        }
    }

    fn delete_batch_by_keys(&self, del_keys: &[String]) -> DpResult<()> {
        debug!("{}: delete_batch_by_keys size={}", TAG, del_keys.len());
        if del_keys.is_empty() {
            warn!("{}: delKeys is empty", TAG);
            return Ok(());
        }

        let _lock = self
            .dynamic_store_mutex
            .lock()
            .map_err(|_| DpError::DbDeleteFail)?;
        let kv = self.kv_store.lock().map_err(|_| DpError::DbDeleteFail)?;
        match *kv {
            Some(ref store) => {
                store
                    .delete_batch(del_keys)
                    .map_err(|_| DpError::DbDeleteFail)?;
            }
            None => {
                error!(
                    "{}: dynamicProfileStore is nullptr!",
                    TAG
                );
                return Err(DpError::KvStoreGetFail);
            }
        }
        Ok(())
    }

    fn get_profiles_by_owner(
        &self,
        uuid: &str,
        values: &mut HashMap<String, String>,
    ) -> DpResult<()> {
        debug!(
            "{}: get_profiles_by_owner uuid={}",
            TAG,
            profile_utils::get_anony_string(uuid)
        );
        if uuid.is_empty() {
            warn!("{}: uuid is empty", TAG);
            return Err(DpError::InvalidParam);
        }

        let _lock = self
            .dynamic_store_mutex
            .lock()
            .map_err(|_| DpError::DbGetFail)?;
        let kv = self.kv_store.lock().map_err(|_| DpError::DbGetFail)?;
        match *kv {
            Some(ref store) => {
                store
                    .get_device_entries(uuid, values)
                    .map_err(|_| DpError::DbGetFail)?;
            }
            None => {
                error!(
                    "{}: dynamicProfileStore is nullptr!",
                    TAG
                );
                return Err(DpError::KvStoreGetFail);
            }
        }
        Ok(())
    }

    fn get_profiles_by_key_prefix(
        &self,
        udid: &str,
        values: &mut HashMap<String, String>,
    ) -> DpResult<()> {
        debug!(
            "{}: get_profiles_by_key_prefix udid={}",
            TAG,
            profile_utils::get_anony_string(udid)
        );
        if udid.is_empty() {
            warn!("{}: udid is empty", TAG);
            return Err(DpError::InvalidParam);
        }

        let _lock = self
            .dynamic_store_mutex
            .lock()
            .map_err(|_| DpError::DbGetFail)?;
        let kv = self.kv_store.lock().map_err(|_| DpError::DbGetFail)?;
        let store = match *kv {
            Some(ref s) => s,
            None => {
                error!(
                    "{}: dynamicProfileStore is nullptr!",
                    TAG
                );
                return Err(DpError::KvStoreGetFail);
            }
        };

        let dev_prefix = format!("{}{}{}", DEV_PREFIX, SEPARATOR, udid);
        store
            .get_by_prefix(&dev_prefix, values)
            .map_err(|_| DpError::DbGetFail)?;

        let svr_prefix = format!("{}{}{}", SVR_PREFIX, SEPARATOR, udid);
        store
            .get_by_prefix(&svr_prefix, values)
            .map_err(|_| DpError::DbGetFail)?;

        let char_prefix = format!("{}{}{}", CHAR_PREFIX, SEPARATOR, udid);
        store
            .get_by_prefix(&char_prefix, values)
            .map_err(|_| DpError::DbGetFail)?;

        Ok(())
    }

    fn save_batch_by_keys(
        &self,
        entries: &HashMap<String, String>,
    ) -> DpResult<()> {
        debug!("{}: save_batch_by_keys size={}", TAG, entries.len());
        if entries.is_empty() {
            warn!("{}: entries is empty", TAG);
            return Ok(());
        }

        let _lock = self
            .dynamic_store_mutex
            .lock()
            .map_err(|_| DpError::DbPutFail)?;
        let kv = self.kv_store.lock().map_err(|_| DpError::DbPutFail)?;
        match *kv {
            Some(ref store) => {
                store.put_batch(entries).map_err(|e| {
                    error!("{}: PutBatch fail! err={:?}", TAG, e);
                    DpError::DbPutFail
                })?;
            }
            None => {
                error!(
                    "{}: deviceProfileStore is nullptr!",
                    TAG
                );
                return Err(DpError::KvStoreGetFail);
            }
        }
        Ok(())
    }

    // ------------------------------------------------------------------
    // DP sync adapter helpers
    // ------------------------------------------------------------------

    fn load_dp_sync_adapter(&self) -> bool {
        info!("{}: load_dp_sync_adapter start.", TAG);
        let _lock = match self.adapter_load_mutex.lock() {
            Ok(l) => l,
            Err(_) => return false,
        };

        let adapter_loaded = self.adapter_loaded.lock().unwrap();
        if *adapter_loaded && self.dp_sync_adapter.lock().unwrap().is_some() {
            return true;
        }
        drop(adapter_loaded);

        // In C++ the code dlopen's libdeviceprofileadapter.z.so.
        // In Rust we stub out the dynamic loading; the adapter must be
        // injected via set_dp_sync_adapter() before init().
        let adapter = self.dp_sync_adapter.lock().unwrap();
        if adapter.is_some() {
            if let Some(ref a) = *adapter {
                if a.initialize().is_err() {
                    return false;
                }
            }
            drop(adapter);
            *self.adapter_loaded.lock().unwrap() = true;
            info!("{}: load_dp_sync_adapter success.", TAG);
            true
        } else {
            warn!(
                "{}: no dp_sync_adapter set; non-OHOS sync disabled",
                TAG
            );
            false
        }
    }

    fn unload_dp_sync_adapter(&self) {
        debug!("{}: unload_dp_sync_adapter start.", TAG);
        let _lock = self.adapter_load_mutex.lock();
        if let Ok(mut adapter) = self.dp_sync_adapter.lock() {
            if let Some(ref a) = *adapter {
                a.release();
            }
            *adapter = None;
        }
        if let Ok(mut loaded) = self.adapter_loaded.lock() {
            *loaded = false;
        }
    }

    fn sync_with_not_oh_based_device(
        &self,
        not_oh_based_devices: &[String],
        _caller_descriptor: &str,
        sync_completed_callback: Option<Arc<dyn SyncCompletedCallback>>,
    ) -> DpResult<()> {
        if !self.load_dp_sync_adapter() {
            error!(
                "{}: dp service adapter load failed.",
                TAG
            );
            self.sync_with_not_oh_based_device_failed(
                not_oh_based_devices,
                sync_completed_callback.as_deref(),
            );
            return Err(DpError::SyncFail);
        }

        for device_id in not_oh_based_devices {
            if self.run_loaded_function(device_id, ()).is_err() {
                error!(
                    "{}: Sync With NotOHBasedDevice Failed. deviceId={}",
                    TAG,
                    profile_utils::get_anony_string(device_id)
                );
                self.sync_with_not_oh_based_device_failed(
                    &[device_id.clone()],
                    sync_completed_callback.as_deref(),
                );
            }
        }
        Ok(())
    }

    fn sync_with_not_oh_based_device_failed(
        &self,
        not_oh_based_devices: &[String],
        sync_completed_callback: Option<&dyn SyncCompletedCallback>,
    ) {
        let mut sync_results: HashMap<String, SyncStatus> = HashMap::new();
        for device_id in not_oh_based_devices {
            sync_results.insert(device_id.clone(), SyncStatus::Failed);
        }
        if let Some(cb) = sync_completed_callback {
            cb.on_sync_completed(&sync_results);
        }
    }

    fn run_loaded_function(
        &self,
        device_id: &str,
        _sync_callback: (),
    ) -> DpResult<()> {
        let _lock = self
            .adapter_load_mutex
            .lock()
            .map_err(|_| DpError::SyncFail)?;
        let adapter = self
            .dp_sync_adapter
            .lock()
            .map_err(|_| DpError::SyncFail)?;

        let sync_adapter = match *adapter {
            Some(ref a) => a,
            None => {
                error!("{}: dpSyncAdapter is nullptr.", TAG);
                return Err(DpError::SyncFail);
            }
        };

        sync_adapter
            .detect_remote_dp_version(device_id)
            .map_err(|_| DpError::SyncFail)?;

        let device_list = vec![device_id.to_string()];
        sync_adapter
            .sync_profile(&device_list, ())
            .map_err(|_| DpError::SyncFail)?;

        debug!("{}: dp service adapter sync profile success.", TAG);
        Ok(())
    }

    // ------------------------------------------------------------------
    // IsMultiUserValid helpers (template-like)
    // ------------------------------------------------------------------

    fn is_multi_user_valid_device_profile(
        &self,
        profile: &DeviceProfile,
    ) -> DpResult<()> {
        if profile.device_id.is_empty()
            || (profile.is_multi_user && profile.user_id <= 0)
            || (!profile.is_multi_user && profile.user_id != DEFAULT_USER_ID)
        {
            error!(
                "{}: multi-user params invalid, isMultiUser={}, userId={}",
                TAG, profile.is_multi_user, profile.user_id
            );
            return Err(DpError::InvalidParams);
        }
        if profile.is_multi_user
            && profile.device_id
                == profile_cache_stub::ProfileCache::get_instance()
                    .get_local_udid()
            && profile.user_id
                != multi_user_manager_stub::MultiUserManager::get_instance()
                    .get_current_foreground_user_id()
        {
            error!(
                "{}: this userId is not foreground, userId={}, fgId={}",
                TAG,
                profile.user_id,
                multi_user_manager_stub::MultiUserManager::get_instance()
                    .get_current_foreground_user_id()
            );
            return Err(DpError::InvalidParams);
        }
        Ok(())
    }

    fn is_multi_user_valid_service_profile(
        &self,
        profile: &ServiceProfile,
    ) -> DpResult<()> {
        if profile.device_id.is_empty()
            || (profile.is_multi_user && profile.user_id <= 0)
            || (!profile.is_multi_user && profile.user_id != DEFAULT_USER_ID)
        {
            error!(
                "{}: multi-user params invalid, isMultiUser={}, userId={}",
                TAG, profile.is_multi_user, profile.user_id
            );
            return Err(DpError::InvalidParams);
        }
        if profile.is_multi_user
            && profile.device_id
                == profile_cache_stub::ProfileCache::get_instance()
                    .get_local_udid()
            && profile.user_id
                != multi_user_manager_stub::MultiUserManager::get_instance()
                    .get_current_foreground_user_id()
        {
            error!(
                "{}: this userId is not foreground, userId={}, fgId={}",
                TAG,
                profile.user_id,
                multi_user_manager_stub::MultiUserManager::get_instance()
                    .get_current_foreground_user_id()
            );
            return Err(DpError::InvalidParams);
        }
        Ok(())
    }

    fn is_multi_user_valid_char_profile(
        &self,
        profile: &CharacteristicProfile,
    ) -> DpResult<()> {
        if profile.device_id.is_empty()
            || (profile.is_multi_user && profile.user_id <= 0)
            || (!profile.is_multi_user && profile.user_id != DEFAULT_USER_ID)
        {
            error!(
                "{}: multi-user params invalid, isMultiUser={}, userId={}",
                TAG, profile.is_multi_user, profile.user_id
            );
            return Err(DpError::InvalidParams);
        }
        if profile.is_multi_user
            && profile.device_id
                == profile_cache_stub::ProfileCache::get_instance()
                    .get_local_udid()
            && profile.user_id
                != multi_user_manager_stub::MultiUserManager::get_instance()
                    .get_current_foreground_user_id()
        {
            error!(
                "{}: this userId is not foreground, userId={}, fgId={}",
                TAG,
                profile.user_id,
                multi_user_manager_stub::MultiUserManager::get_instance()
                    .get_current_foreground_user_id()
            );
            return Err(DpError::InvalidParams);
        }
        Ok(())
    }

    /// Set the DP sync adapter (in lieu of dlopen in C++).
    pub fn set_dp_sync_adapter(&self, adapter: Arc<dyn DpSyncAdapterTrait>) {
        if let Ok(mut guard) = self.dp_sync_adapter.lock() {
            *guard = Some(adapter);
        }
    }
}

// ---------------------------------------------------------------------------
// Trait definitions for SyncStatus usage
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyncStatus {
    Success = 0,
    Failed = 1,
    Timeout = 2,
    InvalidParam = 3,
}
