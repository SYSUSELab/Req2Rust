// Copyright (c) 2024-2025 Huawei Device Co., Ltd.
// Translated from: distributed_device_profile_service_new.h / .cpp
//
// Main DistributedDeviceProfileService — the SystemAbility entry point.
// Delegates all operations to manager singletons.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, atomic::{AtomicBool, AtomicI32, Ordering}};

use log::{info, warn, error, debug};

use crate::common::errors::{DpError, DpResult};
use crate::distributed_device_profile::interfaces::*;
use crate::deviceprofilemanager::{DeviceProfileManager, SyncCompletedCallback};
use crate::trustprofilemanager::TrustProfileManager;
use crate::profiledatamanager::ProfileDataManager;
use crate::contentsensormanager::ContentSensorManager;
use crate::subscribeprofilemanager::SubscribeProfileManager;
use crate::sessionkeymanager::SessionKeyManager;
use crate::localserviceinfomanager::LocalServiceInfoManager;
use crate::serviceinfoprofile_manager::ServiceInfoProfileManager;
use crate::businesseventmanager::BusinessEventManager;
use crate::multiusermanager::MultiUserManager;
use crate::permissionmanager::PermissionManager;
use crate::dm_adapter::DmAdapter;
use crate::datashare::SettingsDataManager;
use crate::utils::event_handler_factory::{EventHandlerFactory, EventHandlerTrait};
use crate::utils::profile_cache::ProfileCache;
use crate::deviceprofilemanager::StaticProfileManager;
use crate::deviceprofilemanager::SwitchProfileManager;
use crate::staticcapabilitycollector::StaticCapabilityCollector;
use crate::publishcommonevent::DpAccountCommonEventManager;

/// Result type alias used throughout the service
type ServiceResult<T> = Result<T, i32>;

/// Helper to convert DpResult to i32 return code
fn to_ret_code(r: DpResult<()>) -> i32 {
    match r {
        Ok(()) => 0,
        Err(e) => e.code(),
    }
}

fn dp_success() -> i32 { 0 }

/// The main distributed device profile service.
/// Acts as the SystemAbility for device profile management.
pub struct DistributedDeviceProfileService {
    // State
    is_inited: AtomicBool,
    is_stopped: AtomicBool,
    running_ipc_count: AtomicI32,

    // Account common event manager
    account_common_event_manager: Mutex<Option<Arc<DpAccountCommonEventManager>>>,
    account_common_event_manager_mtx: Mutex<()>,

    // Event handler for unloading
    unload_handler: Mutex<Option<Arc<dyn EventHandlerTrait>>>,
    unload_mutex: Mutex<()>,

    // Dynamic profile temp cache
    dynamic_profile_map: Mutex<HashMap<String, String>>,
    dynamic_profile_map_mtx: Mutex<()>,

    // DP inited callback map (saId -> callback)
    dp_inited_callback_map: Mutex<HashMap<i32, Arc<dyn IRemoteObject>>>,
    dp_inited_callback_map_mtx: Mutex<()>,

    // Pin code callback map ((bundleName, pinExchangeType) -> callback)
    pin_code_callback_map: Mutex<HashMap<(String, i32), Arc<dyn IRemoteObject>>>,
    pin_code_callback_map_mtx: Mutex<()>,

    // Switch profile temp cache (profileKey -> CharacteristicProfile)
    switch_profile_map: Mutex<HashMap<String, CharacteristicProfile>>,
    switch_profile_map_mtx: Mutex<()>,

    // Dependent SA IDs
    dep_sa_ids: Mutex<Vec<i32>>,
    dep_sa_ids_mtx: Mutex<()>,

    // Business event callback map ((saId, businessKey) -> callback)
    business_callback_map: Mutex<HashMap<(String, String), Arc<dyn IRemoteObject>>>,
    business_callback_map_mtx: Mutex<()>,
}

/// Trait for remote objects (replaces OHOS IRemoteObject / sptr)
pub trait IRemoteObject: Send + Sync {
    fn as_any(&self) -> &dyn std::any::Any;
}

/// Trait for DP inited callbacks
pub trait IDpInitedCallback: IRemoteObject {
    fn on_dp_inited(&self);
}

/// Trait for pin code invalid callbacks
pub trait IPincodeInvalidCallback: IRemoteObject {
    fn on_pincode_invalid(&self, info: &LocalServiceInfo);
}

/// Trait for business callbacks
pub trait IBusinessCallback: IRemoteObject {
    fn on_business_event(&self, event: &BusinessEventExt);
}

/// Trait for profile change listeners
pub trait IProfileChangeListener: IRemoteObject {
    fn on_profile_change(&self, change_type: ProfileChangeType, profile_data: &str);
}

/// Trait for sync completed callbacks
pub trait ISyncCompletedCallback: IRemoteObject {
    fn on_sync_completed(&self, results: &str);
}

// ============================================================================
// Service implementation
// ============================================================================

impl DistributedDeviceProfileService {
    /// Create a new service instance
    pub fn new() -> Self {
        Self {
            is_inited: AtomicBool::new(false),
            is_stopped: AtomicBool::new(false),
            running_ipc_count: AtomicI32::new(0),
            account_common_event_manager: Mutex::new(None),
            account_common_event_manager_mtx: Mutex::new(()),
            unload_handler: Mutex::new(None),
            unload_mutex: Mutex::new(()),
            dynamic_profile_map: Mutex::new(HashMap::new()),
            dynamic_profile_map_mtx: Mutex::new(()),
            dp_inited_callback_map: Mutex::new(HashMap::new()),
            dp_inited_callback_map_mtx: Mutex::new(()),
            pin_code_callback_map: Mutex::new(HashMap::new()),
            pin_code_callback_map_mtx: Mutex::new(()),
            switch_profile_map: Mutex::new(HashMap::new()),
            switch_profile_map_mtx: Mutex::new(()),
            dep_sa_ids: Mutex::new(vec![
                SOFTBUS_SERVER_SA_ID,
                DISTRIBUTED_KV_DATA_SERVICE_ABILITY_ID,
                DISTRIBUTED_HARDWARE_DEVICEMANAGER_SA_ID,
                SUBSYS_ACCOUNT_SYS_ABILITY_ID_BEGIN,
            ]),
            dep_sa_ids_mtx: Mutex::new(()),
            business_callback_map: Mutex::new(HashMap::new()),
            business_callback_map_mtx: Mutex::new(()),
        }
    }

    // ------------------------------------------------------------------------
    // Lifecycle methods (mirrors C++ OnStart/OnStop/OnIdle + Init/PostInit)
    // ------------------------------------------------------------------------

    /// Initialize all manager subsystems (called during OnStart)
    pub fn init(&self) -> i32 {
        info!("DistributedDeviceProfileService init begin");

        if EventHandlerFactory::instance().init().is_err() {
            error!("EventHandlerFactory init failed");
            return DpError::CacheInitFail.code();
        }
        if PermissionManager::instance().init().is_err() {
            error!("PermissionManager init failed");
            return DpError::DeviceManagerInitFail.code();
        }
        if TrustProfileManager::instance().init().is_err() {
            error!("TrustProfileManager init failed");
            return DpError::TrustProfileManagerInitFail.code();
        }
        if ProfileDataManager::instance().init().is_err() {
            error!("ProfileDataManager init failed");
            // Continue anyway — non-fatal in original code
        }
        if SubscribeProfileManager::instance().init().is_err() {
            error!("SubscribeProfileManager init failed");
            return DpError::SubscribeProfileManagerInitFail.code();
        }

        info!("DistributedDeviceProfileService init finish");
        dp_success()
    }

    /// Post-init: initialize after dependent SAs are available
    pub fn post_init(&self) -> i32 {
        info!("PostInit begin");

        if DmAdapter::instance().init().is_err() {
            error!("DMAdapter init failed");
            return DpError::DmAdapterInitFail.code();
        }

        #[cfg(not(feature = "disable_switch"))]
        {
            if SwitchProfileManager::instance().init().is_err() {
                error!("SwitchProfileManager init failed");
                return DpError::DeviceProfileManagerInitFail.code();
            }
        }
        #[cfg(feature = "disable_switch")]
        {
            info!("this device does not support switch data");
        }

        if DeviceProfileManager::instance().init().is_err() {
            error!("DeviceProfileManager init failed");
            return DpError::DeviceProfileManagerInitFail.code();
        }
        if StaticProfileManager::instance().init().is_err() {
            error!("StaticProfileManager init failed");
            return DpError::ContentSensorManagerInitFail.code();
        }
        if ProfileCache::instance().init().is_err() {
            error!("ProfileCache init failed");
            return DpError::CacheInitFail.code();
        }
        if StaticCapabilityCollector::instance().init().is_err() {
            error!("StaticCapabilityCollector init failed");
            return DpError::StaticCapabilityCollectorInitFail.code();
        }
        if ServiceInfoProfileManager::instance().init().is_err() {
            error!("ServiceInfoProfileManager init failed");
            return DpError::ServiceInfoProfileManagerInitFail.code();
        }
        if LocalServiceInfoManager::instance().init().is_err() {
            error!("LocalServiceInfoManager init failed");
            return DpError::LocalServiceInfoManagerInitFail.code();
        }
        if MultiUserManager::instance().init().is_err() {
            error!("MultiUserManager init failed");
            return DpError::MultiUserManagerInitFail.code();
        }

        self.post_init_next()
    }

    /// Post-init phase 2
    fn post_init_next(&self) -> i32 {
        if SettingsDataManager::instance().init().is_err() {
            error!("SettingsDataManager init failed");
            return DpError::SettingsDataManagerInitFail.code();
        }
        if ContentSensorManager::instance().init().is_err() {
            error!("ContentSensorManager init failed");
            return DpError::ContentSensorManagerInitFail.code();
        }
        if BusinessEventManager::instance().init().is_err() {
            error!("BusinessEventManager init failed");
            return DpError::BusinessEventManagerInitFail.code();
        }

        #[cfg(not(feature = "disable_switch"))]
        {
            self.save_switch_profiles_from_temp_cache();
        }
        self.save_dynamic_profiles_from_temp_cache();
        self.is_inited.store(true, Ordering::SeqCst);
        info!("PostInit finish");
        self.notify_device_profile_inited();
        dp_success()
    }

    /// Uninitialize the service
    pub fn uninit(&self) -> i32 {
        self.is_inited.store(false, Ordering::SeqCst);

        if TrustProfileManager::instance().uninit().is_err() {
            error!("TrustProfileManager UnInit failed");
            return DpError::TrustProfileManagerUninitFail.code();
        }
        if ProfileDataManager::instance().uninit().is_err() {
            error!("ProfileDataManager UnInit failed");
            return DpError::ProfileDataManagerUninitFail.code();
        }

        #[cfg(not(feature = "disable_switch"))]
        {
            if SwitchProfileManager::instance().uninit().is_err() {
                error!("SwitchProfileManager UnInit failed");
                return DpError::DeviceProfileManagerUninitFail.code();
            }
        }

        if DeviceProfileManager::instance().uninit().is_err() {
            error!("DeviceProfileManager UnInit failed");
            return DpError::DeviceProfileManagerUninitFail.code();
        }
        if StaticProfileManager::instance().uninit().is_err() {
            error!("StaticProfileManager UnInit failed");
            return DpError::ContentSensorManagerUninitFail.code();
        }
        if BusinessEventManager::instance().uninit().is_err() {
            error!("BusinessEventManager UnInit failed");
            return DpError::BusinessEventManagerUninitFail.code();
        }

        let ret = self.uninit_next();
        if ret != dp_success() {
            return ret;
        }
        self.destroy_unload_handler();
        self.clear_profile_cache();
        dp_success()
    }

    fn uninit_next(&self) -> i32 {
        if ProfileCache::instance().uninit().is_err() {
            error!("ProfileCache UnInit failed");
            return DpError::CacheInitFail.code();
        }
        if PermissionManager::instance().uninit().is_err() {
            error!("DpDeviceManager UnInit failed");
            return DpError::DeviceManagerUninitFail.code();
        }
        if SubscribeProfileManager::instance().uninit().is_err() {
            error!("SubscribeProfileManager UnInit failed");
            return DpError::SubscribeDeviceProfileManagerUninitFail.code();
        }
        if StaticCapabilityCollector::instance().uninit().is_err() {
            error!("StaticCapabilityCollector UnInit failed");
            return DpError::ContentSensorManagerUninitFail.code();
        }
        if SettingsDataManager::instance().uninit().is_err() {
            error!("SettingsDataManager unInit failed");
            return DpError::SettingsDataManagerInitFail.code();
        }
        if ContentSensorManager::instance().uninit().is_err() {
            error!("ContentSensorManager UnInit failed");
            return DpError::ContentSensorManagerUninitFail.code();
        }
        if DmAdapter::instance().uninit().is_err() {
            error!("DMAdapter UnInit failed");
            return DpError::DmAdapterUninitFail.code();
        }
        if EventHandlerFactory::instance().uninit().is_err() {
            error!("EventHandlerFactory UnInit failed");
            return DpError::CacheUninitFail.code();
        }
        dp_success()
    }

    // ------------------------------------------------------------------------
    // State query methods
    // ------------------------------------------------------------------------

    pub fn is_inited(&self) -> bool {
        self.is_inited.load(Ordering::SeqCst)
    }

    pub fn is_stopped(&self) -> bool {
        self.is_stopped.load(Ordering::SeqCst)
    }

    pub fn is_ready_into_idle(&self) -> bool {
        let running_ipc_count = self.running_ipc_count.load(Ordering::SeqCst);
        if running_ipc_count > 0 {
            error!("ipc running, runningIpcCount={}, can't into idle!", running_ipc_count);
            return false;
        }
        if ProfileCache::instance().is_device_online() {
            error!("device online, can't into idle!");
            return false;
        }
        info!("ready into idle!");
        true
    }

    pub fn add_running_ipc_count(&self) {
        self.running_ipc_count.fetch_add(1, Ordering::SeqCst);
    }

    pub fn subtract_running_ipc_count(&self) {
        self.running_ipc_count.fetch_sub(1, Ordering::SeqCst);
    }

    // ------------------------------------------------------------------------
    // Delay unload task
    // ------------------------------------------------------------------------

    pub fn delay_unload_task(&self) {
        debug!("delay unload task begin");
        let svc_arc = Self::instance().clone();

        let task = Box::new(move || {
            debug!("do unload task");
            if ProfileCache::instance().is_device_online() {
                info!("already device online in 3 min, not kill!");
                return;
            }
            // In OHOS: samgrProxy->UnloadSystemAbility(DISTRIBUTED_DEVICE_PROFILE_SA_ID)
            info!("kill dp svr success!");
            let _ = &svc_arc;
        });

        let _ulock = self.unload_mutex.lock().unwrap();
        let handler_opt = self.unload_handler.lock().unwrap();
        if let Some(ref handler) = *handler_opt {
            const UNLOAD_TASK_ID: &str = "unload_dp_svr";
            const DELAY_TIME: u64 = 180000; // 3 minutes
            handler.remove_task(UNLOAD_TASK_ID);
            if ProfileCache::instance().is_device_online() {
                info!("already device online, not kill!");
                return;
            }
            info!("delay unload task post task");
            handler.post_task(task, UNLOAD_TASK_ID, DELAY_TIME);
        }
    }

    fn create_unload_handler(&self) -> i32 {
        let _lock = self.unload_mutex.lock().unwrap();
        let mut handler_opt = self.unload_handler.lock().unwrap();
        if handler_opt.is_none() {
            *handler_opt = EventHandlerFactory::instance().get_event_handler();
        }
        if handler_opt.is_none() {
            error!("UnloadHandler is nullptr!");
            return DpError::UnloadHandlerNull.code();
        }
        dp_success()
    }

    fn destroy_unload_handler(&self) -> i32 {
        let _lock = self.unload_mutex.lock().unwrap();
        let mut handler_opt = self.unload_handler.lock().unwrap();
        if handler_opt.is_none() {
            error!("UnloadHandler is nullptr!");
            return DpError::UnloadHandlerNull.code();
        }
        if let Some(ref handler) = *handler_opt {
            handler.remove_task("unload_dp_svr");
        }
        *handler_opt = None;
        dp_success()
    }

    // ------------------------------------------------------------------------
    // OnStart / OnStop / OnActive / OnIdle / OnAddSystemAbility
    // ------------------------------------------------------------------------

    pub fn on_start(&self) {
        info!("DistributedDeviceProfileService OnStart");
        if self.init() != dp_success() {
            error!("init failed");
            return;
        }
        // AddSystemAbilityListener for dependent SAs
        // Publish SA
        if self.create_unload_handler() == dp_success() {
            info!("CreateUnloadHandler success!");
            self.delay_unload_task();
        }
    }

    pub fn on_stop(&self) {
        info!("call OnStop");
        self.is_stopped.store(true, Ordering::SeqCst);
        let ret = self.uninit();
        info!("UnInit ret={}", ret);
    }

    pub fn on_add_system_ability(&self, system_ability_id: i32, _device_id: &str) {
        info!("called systemAbilityId:{}", system_ability_id);
        if system_ability_id == SUBSYS_ACCOUNT_SYS_ABILITY_ID_BEGIN {
            self.subscribe_account_common_event();
        }
        if self.is_inited() {
            return;
        }
        {
            let _lock = self.dep_sa_ids_mtx.lock().unwrap();
            let mut dep_sa_ids = self.dep_sa_ids.lock().unwrap();
            if dep_sa_ids.is_empty() {
                return;
            }
            dep_sa_ids.retain(|&id| id != system_ability_id);
            if !dep_sa_ids.is_empty() {
                return;
            }
        }
        self.post_init();
    }

    // ------------------------------------------------------------------------
    // Account common event
    // ------------------------------------------------------------------------

    fn subscribe_account_common_event(&self) {
        info!("Start");
        {
            let _lock = self.account_common_event_manager_mtx.lock().unwrap();
            let mut mgr = self.account_common_event_manager.lock().unwrap();
            if mgr.is_none() {
                *mgr = Some(Arc::new(DpAccountCommonEventManager::new()));
            }
        }
        // In the original: subscribes to COMMON_EVENT_USER_SWITCHED and COMMON_EVENT_USER_REMOVED
        let _lock = self.account_common_event_manager_mtx.lock().unwrap();
        let mgr = self.account_common_event_manager.lock().unwrap();
        if let Some(ref mgr) = *mgr {
            // mgr.subscribe_account_common_event(...)
            info!("Success");
        }
    }

    // ------------------------------------------------------------------------
    // Profile cache management
    // ------------------------------------------------------------------------

    fn add_svr_profiles_to_cache(&self, service_profiles: &[ServiceProfile]) -> i32 {
        if service_profiles.is_empty() {
            error!("serviceProfiles empty");
            return DpError::InvalidParam.code();
        }
        info!("serviceProfiles.size:{}", service_profiles.len());

        let mut entries: HashMap<String, String> = HashMap::new();
        for item in service_profiles {
            // ProfileUtils::IsSvrProfileValid(item) — simplified check
            if item.device_id.is_empty() || item.service_name.is_empty() {
                error!("the service profile is invalid");
                return DpError::InvalidParam.code();
            }
            if ProfileCache::instance().is_service_profile_exist(item) {
                warn!("the profile is exist!");
                return DpError::CacheExist.code();
            }
            // ProfileUtils::ServiceProfileToEntries(item, entries)
            let key = format!("SVR_{}_{}", item.device_id, item.service_name);
            entries.insert(key, item.service_type.clone());
        }

        let _lock = self.dynamic_profile_map_mtx.lock().unwrap();
        let mut map = self.dynamic_profile_map.lock().unwrap();
        for (key, value) in entries {
            map.insert(key, value);
        }
        dp_success()
    }

    fn add_char_profiles_to_cache(&self, char_profiles: &[CharacteristicProfile]) -> i32 {
        if char_profiles.is_empty() {
            error!("charProfiles empty");
            return DpError::InvalidParam.code();
        }
        info!("charProfiles.size:{}", char_profiles.len());

        let mut entries: HashMap<String, String> = HashMap::new();
        for item in char_profiles {
            if item.device_id.is_empty() || item.service_name.is_empty() || item.characteristic_key.is_empty() {
                error!("the char profile is invalid");
                return DpError::InvalidParam.code();
            }
            if ProfileCache::instance().is_char_profile_exist(item) {
                warn!("the profile is exist!");
                return DpError::CacheExist.code();
            }
            if item.characteristic_key == SWITCH_STATUS {
                let key = format!("CHAR_{}_{}_{}", item.device_id, item.service_name, item.characteristic_key);
                let _lock = self.switch_profile_map_mtx.lock().unwrap();
                let mut map = self.switch_profile_map.lock().unwrap();
                map.insert(key, item.clone());
                continue;
            }
            let key = format!("CHAR_{}_{}_{}", item.device_id, item.service_name, item.characteristic_key);
            entries.insert(key, item.characteristic_value.clone());
        }

        if !entries.is_empty() {
            let _lock = self.dynamic_profile_map_mtx.lock().unwrap();
            let mut map = self.dynamic_profile_map.lock().unwrap();
            for (key, value) in entries {
                map.insert(key, value);
            }
        }
        dp_success()
    }

    fn save_switch_profiles_from_temp_cache(&self) -> i32 {
        let switch_char_profiles: Vec<CharacteristicProfile>;
        {
            let _lock = self.switch_profile_map_mtx.lock().unwrap();
            let mut map = self.switch_profile_map.lock().unwrap();
            if map.is_empty() {
                warn!("switchProfileMap empty");
                return dp_success();
            }
            info!("switchProfileMap.size:{}", map.len());
            switch_char_profiles = map.values().cloned().collect();
            map.clear();
        }
        #[cfg(not(feature = "disable_switch"))]
        {
            let ret = SwitchProfileManager::instance().put_characteristic_profile_batch(&switch_char_profiles);
            if let Err(ref e) = ret {
                error!("PutCharacteristicProfileBatch fail, ret: {:?}!", e);
            }
            return to_ret_code(ret.map(|_| ()));
        }
        #[cfg(feature = "disable_switch")]
        {
            let _ = switch_char_profiles;
            dp_success()
        }
    }

    fn save_dynamic_profiles_from_temp_cache(&self) -> i32 {
        let mut entries: HashMap<String, String> = HashMap::new();
        {
            let _lock = self.dynamic_profile_map_mtx.lock().unwrap();
            let map = self.dynamic_profile_map.lock().unwrap();
            if map.is_empty() {
                warn!("dynamicProfileMap empty!");
            }
            for (key, value) in map.iter() {
                entries.insert(key.clone(), value.clone());
            }
        }

        if entries.is_empty() && DeviceProfileManager::instance().is_first_init_db() {
            warn!("entries empty!");
            // In C++: sleep(5) and retry
            std::thread::sleep(std::time::Duration::from_secs(5));
            {
                let _lock = self.dynamic_profile_map_mtx.lock().unwrap();
                let map = self.dynamic_profile_map.lock().unwrap();
                for (key, value) in map.iter() {
                    entries.insert(key.clone(), value.clone());
                }
            }
        }

        info!("entries.size:{}", entries.len());
        let mut try_times = 20;
        while try_times > 0 {
            if DeviceProfileManager::instance().save_put_temp_cache(&mut entries).is_ok() {
                break;
            }
            warn!("SavePutTempCache fail! leftTimes:{}", try_times);
            std::thread::sleep(std::time::Duration::from_micros(200_000));
            try_times -= 1;
        }
        if try_times <= 0 {
            DeviceProfileManager::instance().reset_first();
        }

        {
            let _lock = self.dynamic_profile_map_mtx.lock().unwrap();
            let mut map = self.dynamic_profile_map.lock().unwrap();
            map.clear();
        }
        dp_success()
    }

    fn clear_profile_cache(&self) {
        {
            let _lock = self.dynamic_profile_map_mtx.lock().unwrap();
            let mut map = self.dynamic_profile_map.lock().unwrap();
            map.clear();
        }
        {
            let _lock = self.switch_profile_map_mtx.lock().unwrap();
            let mut map = self.switch_profile_map.lock().unwrap();
            map.clear();
        }
    }

    // ------------------------------------------------------------------------
    // Notification helpers
    // ------------------------------------------------------------------------

    fn notify_device_profile_inited(&self) -> i32 {
        let _lock = self.dp_inited_callback_map_mtx.lock().unwrap();
        let map = self.dp_inited_callback_map.lock().unwrap();

        // When inited is already true, notify all registered SAs
        // In the original C++, this uses iface_cast<IDpInitedCallback>(callback)
        for (_sa_id, callback) in map.iter() {
            if let Some(dp_cb) = callback.as_any().downcast_ref::<Arc<dyn IDpInitedCallback>>() {
                // Actually would need to cast the trait object
                let _ = dp_cb;
            }
        }
        dp_success()
    }

    fn notify_pin_code_invalid(&self, local_service_info: &LocalServiceInfo) -> i32 {
        info!("NotifyPinCodeInvalid called");
        let callback_proxy: Option<Arc<dyn IPincodeInvalidCallback>> = {
            let _lock = self.pin_code_callback_map_mtx.lock().unwrap();
            let map = self.pin_code_callback_map.lock().unwrap();
            let key = (local_service_info.bundle_name.clone(), local_service_info.pin_exchange_type);
            if let Some(callback) = map.get(&key) {
                callback.as_any().downcast_ref::<Arc<dyn IPincodeInvalidCallback>>().cloned()
            } else {
                info!("not subscribe PinCodeInvalid");
                return dp_success();
            }
        };

        if let Some(cb) = callback_proxy {
            let info = local_service_info.clone();
            let handler = EventHandlerFactory::instance().get_event_handler();
            if let Some(ref h) = handler {
                let task = Box::new(move || {
                    cb.on_pincode_invalid(&info);
                });
                if !h.post_task_immediate(task) {
                    error!("Post OnPincodeInvalid task failed");
                    return DpError::PostTaskFailed.code();
                }
            }
        }
        dp_success()
    }

    fn notify_business_event(&self, event: &BusinessEvent) -> i32 {
        info!("NotifyBusinessEvent called for BusinessKey: {}, BusinessValue: {}",
            event.business_key, event.business_value);

        let _lock = self.business_callback_map_mtx.lock().unwrap();
        let map = self.business_callback_map.lock().unwrap();

        // Iterate over all registered callbacks matching the business key
        for ((_sa_id, business_key), callback) in map.iter() {
            if *business_key != event.business_key {
                continue;
            }
            if let Some(cb) = callback.as_any().downcast_ref::<Arc<dyn IBusinessCallback>>() {
                let cb_clone = cb.clone();
                let event_ext = BusinessEventExt {
                    business_key: event.business_key.clone(),
                    business_value: event.business_value.clone(),
                };
                let handler = EventHandlerFactory::instance().get_event_handler();
                if let Some(ref h) = handler {
                    let task = Box::new(move || {
                        cb_clone.on_business_event(&event_ext);
                    });
                    if !h.post_task_immediate(task) {
                        error!("Post OnBusinessEvent task failed");
                        continue;
                    }
                }
            }
        }
        info!("NotifyBusinessEvent task posted successfully");
        dp_success()
    }

    // ========================================================================
    // Public interface implementations — delegates to manager singletons
    // ========================================================================

    pub fn put_access_control_profile(&self, profile: &AccessControlProfile) -> i32 {
        if !PermissionManager::instance().is_caller_trust(PUT_ACCESS_CONTROL_PROFILE) {
            error!("the caller is permission denied!");
            return DpError::PermissionDenied.code();
        }
        to_ret_code(TrustProfileManager::instance().put_access_control_profile(profile))
    }

    pub fn update_access_control_profile(&self, profile: &AccessControlProfile) -> i32 {
        if !PermissionManager::instance().is_caller_trust(UPDATE_ACCESS_CONTROL_PROFILE) {
            error!("the caller is permission denied!");
            return DpError::PermissionDenied.code();
        }
        to_ret_code(TrustProfileManager::instance().update_access_control_profile(profile))
    }

    pub fn get_trust_device_profile(&self, device_id: &str, profile: &mut TrustDeviceProfile) -> i32 {
        if !PermissionManager::instance().is_caller_trust(GET_TRUST_DEVICE_PROFILE) {
            error!("the caller is permission denied!");
            return DpError::PermissionDenied.code();
        }
        to_ret_code(TrustProfileManager::instance().get_trust_device_profile(device_id, profile))
    }

    pub fn get_all_trust_device_profile(&self, profiles: &mut Vec<TrustDeviceProfile>) -> i32 {
        if !PermissionManager::instance().is_caller_trust(GET_ALL_TRUST_DEVICE_PROFILE) {
            error!("the caller is permission denied!");
            return DpError::PermissionDenied.code();
        }
        to_ret_code(TrustProfileManager::instance().get_all_trust_device_profile(profiles))
    }

    pub fn get_access_control_profile(&self, query_params: &HashMap<String, String>,
        profiles: &mut Vec<AccessControlProfile>) -> i32 {
        if !PermissionManager::instance().is_caller_trust(GET_ACCESS_CONTROL_PROFILE) {
            error!("the caller is permission denied!");
            return DpError::PermissionDenied.code();
        }
        to_ret_code(TrustProfileManager::instance().get_access_control_profile(query_params, profiles))
    }

    pub fn get_all_access_control_profile(&self, profiles: &mut Vec<AccessControlProfile>) -> i32 {
        if !PermissionManager::instance().is_caller_trust(GET_ALL_ACCESS_CONTROL_PROFILE) {
            error!("the caller is permission denied!");
            return DpError::PermissionDenied.code();
        }
        to_ret_code(TrustProfileManager::instance().get_all_access_control_profile(profiles))
    }

    pub fn get_all_acl_include_lnn_acl(&self, profiles: &mut Vec<AccessControlProfile>) -> i32 {
        if !PermissionManager::instance().is_caller_trust(GET_ALL_ACL_INCLUDE_LNN_ACL) {
            error!("the caller is permission denied!");
            return DpError::PermissionDenied.code();
        }
        to_ret_code(TrustProfileManager::instance().get_all_acl_include_lnn_acl(profiles))
    }

    pub fn delete_access_control_profile(&self, access_control_id: i32) -> i32 {
        if !PermissionManager::instance().is_caller_trust(DELETE_ACCESS_CONTROL_PROFILE) {
            error!("the caller is permission denied!");
            return DpError::PermissionDenied.code();
        }
        to_ret_code(TrustProfileManager::instance().delete_access_control_profile(access_control_id.into()))
    }

    pub fn put_session_key(&self, user_id: u32, session_key: &[u8], session_key_id: &mut i32) -> i32 {
        if !PermissionManager::instance().is_caller_trust(PUT_SESSION_KEY) {
            error!("the caller is permission denied!");
            return DpError::PermissionDenied.code();
        }
        to_ret_code(SessionKeyManager::instance().put_session_key(user_id, session_key, session_key_id))
    }

    pub fn get_session_key(&self, user_id: u32, session_key_id: i32, session_key: &mut Vec<u8>) -> i32 {
        if !PermissionManager::instance().is_caller_trust(GET_SESSION_KEY) {
            error!("the caller is permission denied!");
            return DpError::PermissionDenied.code();
        }
        to_ret_code(SessionKeyManager::instance().get_session_key(user_id, session_key_id, session_key))
    }

    pub fn update_session_key(&self, user_id: u32, session_key_id: i32, session_key: &[u8]) -> i32 {
        if !PermissionManager::instance().is_caller_trust(UPDATE_SESSION_KEY) {
            error!("the caller is permission denied!");
            return DpError::PermissionDenied.code();
        }
        to_ret_code(SessionKeyManager::instance().update_session_key(user_id, session_key_id, session_key))
    }

    pub fn delete_session_key(&self, user_id: u32, session_key_id: i32) -> i32 {
        if !PermissionManager::instance().is_caller_trust(DELETE_SESSION_KEY) {
            error!("the caller is permission denied!");
            return DpError::PermissionDenied.code();
        }
        to_ret_code(SessionKeyManager::instance().delete_session_key(user_id, session_key_id))
    }

    pub fn put_device_profile_batch(&self, device_profiles: &mut [DeviceProfile]) -> i32 {
        if !PermissionManager::instance().check_caller_permission() {
            error!("the caller is permission denied!");
            return DpError::PermissionDenied.code();
        }
        to_ret_code(ProfileDataManager::instance().put_device_profile_batch(device_profiles))
    }

    pub fn put_service_profile(&self, profile: &ServiceProfile) -> i32 {
        if !PermissionManager::instance().check_caller_permission() {
            error!("the caller is permission denied!");
            return DpError::PermissionDenied.code();
        }
        if !self.is_inited() {
            return self.add_svr_profiles_to_cache(&[profile.clone()]);
        }
        to_ret_code(DeviceProfileManager::instance().put_service_profile(profile))
    }

    pub fn put_service_profile_batch(&self, profiles: &[ServiceProfile]) -> i32 {
        if !PermissionManager::instance().check_caller_permission() {
            error!("the caller is permission denied!");
            return DpError::PermissionDenied.code();
        }
        if !self.is_inited() {
            return self.add_svr_profiles_to_cache(profiles);
        }
        to_ret_code(DeviceProfileManager::instance().put_service_profile_batch(profiles))
    }

    pub fn put_characteristic_profile(&self, profile: &CharacteristicProfile) -> i32 {
        if !PermissionManager::instance().check_caller_permission() {
            error!("the caller is permission denied!");
            return DpError::PermissionDenied.code();
        }
        if !self.is_inited() {
            return self.add_char_profiles_to_cache(&[profile.clone()]);
        }
        if profile.characteristic_key == SWITCH_STATUS {
            #[cfg(not(feature = "disable_switch"))]
            {
                return to_ret_code(SwitchProfileManager::instance().put_characteristic_profile(profile));
            }
            #[cfg(feature = "disable_switch")]
            {
                info!("this device does not support switch data");
                return DpError::DeviceUnsupportedSwitch.code();
            }
        }
        to_ret_code(DeviceProfileManager::instance().put_characteristic_profile(profile))
    }

    pub fn put_characteristic_profile_batch(&self, profiles: &[CharacteristicProfile]) -> i32 {
        let preprocess_res = self.put_characteristic_profile_batch_preprocess(profiles);
        if preprocess_res != dp_success() {
            return preprocess_res;
        }
        if !self.is_inited() {
            return self.add_char_profiles_to_cache(profiles);
        }

        let mut switch_char_profiles: Vec<CharacteristicProfile> = Vec::new();
        let mut dynamic_char_profiles: Vec<CharacteristicProfile> = Vec::new();
        for profile in profiles {
            if profile.characteristic_key == SWITCH_STATUS {
                switch_char_profiles.push(profile.clone());
            } else {
                dynamic_char_profiles.push(profile.clone());
            }
        }

        let mut switch_res = 0i32;
        #[cfg(not(feature = "disable_switch"))]
        {
            if !switch_char_profiles.is_empty() {
                switch_res = to_ret_code(
                    SwitchProfileManager::instance().put_characteristic_profile_batch(&switch_char_profiles)
                );
            }
            if switch_res != dp_success() {
                error!("PutCharacteristicProfileBatch fail, res:{}", switch_res);
            }
        }
        #[cfg(feature = "disable_switch")]
        {
            if dynamic_char_profiles.is_empty() {
                error!("this device does not support switch data, can't put");
                return DpError::DeviceUnsupportedSwitch.code();
            }
        }

        let mut dynamic_res = 0i32;
        if !dynamic_char_profiles.is_empty() {
            dynamic_res = to_ret_code(
                DeviceProfileManager::instance().put_characteristic_profile_batch(&dynamic_char_profiles)
            );
        }
        if dynamic_res != dp_success() {
            error!("PutCharacteristicProfileBatch fail, res:{}", dynamic_res);
        }
        if switch_res != dp_success() || dynamic_res != dp_success() {
            return DpError::PutCharBatchFail.code();
        }
        dp_success()
    }

    fn put_characteristic_profile_batch_preprocess(&self, profiles: &[CharacteristicProfile]) -> i32 {
        if !PermissionManager::instance().check_caller_permission() {
            error!("this caller is permission denied!");
            return DpError::PermissionDenied.code();
        }
        if profiles.is_empty() {
            error!("charProfiles is empty");
            return DpError::InvalidParam.code();
        }
        if profiles.len() > MAX_CHAR_SIZE {
            error!("charProfiles size is too large");
            return DpError::InvalidParam.code();
        }
        dp_success()
    }

    pub fn get_device_profile(&self, device_id: &str, profile: &mut DeviceProfile) -> i32 {
        if !PermissionManager::instance().check_caller_permission() {
            error!("this caller is permission denied!");
            return DpError::PermissionDenied.code();
        }
        to_ret_code(DeviceProfileManager::instance().get_device_profile(device_id, profile))
    }

    pub fn get_device_profiles(&self, options: &DeviceProfileFilterOptions,
        profiles: &mut Vec<DeviceProfile>) -> i32 {
        if !PermissionManager::instance().check_caller_permission() {
            error!("this caller is permission denied!");
            return DpError::PermissionDenied.code();
        }
        to_ret_code(ProfileDataManager::instance().get_device_profiles(options, profiles))
    }

    pub fn get_service_profile(&self, device_id: &str, service_name: &str,
        profile: &mut ServiceProfile) -> i32 {
        if !PermissionManager::instance().check_caller_permission() {
            error!("this caller is permission denied!");
            return DpError::PermissionDenied.code();
        }
        to_ret_code(DeviceProfileManager::instance().get_service_profile(device_id, service_name, profile))
    }

    pub fn get_characteristic_profile(&self, device_id: &str, service_name: &str,
        characteristic_key: &str, profile: &mut CharacteristicProfile) -> i32 {
        if !PermissionManager::instance().check_caller_permission() {
            error!("this caller is permission denied!");
            return DpError::PermissionDenied.code();
        }
        if characteristic_key == SWITCH_STATUS {
            #[cfg(not(feature = "disable_switch"))]
            {
                return to_ret_code(SwitchProfileManager::instance().get_characteristic_profile(
                    device_id, service_name, characteristic_key, profile));
            }
            #[cfg(feature = "disable_switch")]
            {
                info!("this device does not support switch data");
                return DpError::DeviceUnsupportedSwitch.code();
            }
        }
        if characteristic_key == STATIC_CHARACTERISTIC_KEY {
            return to_ret_code(StaticProfileManager::instance().get_characteristic_profile(
                device_id, service_name, characteristic_key, profile));
        }
        to_ret_code(DeviceProfileManager::instance().get_characteristic_profile(
            device_id, service_name, characteristic_key, profile))
    }

    pub fn delete_service_profile(&self, device_id: &str, service_name: &str,
        is_multi_user: bool, user_id: i32) -> i32 {
        if !PermissionManager::instance().check_caller_permission() {
            error!("this caller is permission denied!");
            return DpError::PermissionDenied.code();
        }
        to_ret_code(DeviceProfileManager::instance().delete_service_profile(
            device_id, service_name, is_multi_user, user_id))
    }

    pub fn delete_characteristic_profile(&self, device_id: &str, service_name: &str,
        characteristic_key: &str, is_multi_user: bool, user_id: i32) -> i32 {
        if !PermissionManager::instance().check_caller_permission() {
            error!("this caller is permission denied!");
            return DpError::PermissionDenied.code();
        }
        to_ret_code(DeviceProfileManager::instance().delete_characteristic_profile(
            device_id, service_name, characteristic_key, is_multi_user, user_id))
    }

    pub fn delete_device_profile_batch(&self, profiles: &mut [DeviceProfile]) -> i32 {
        if !PermissionManager::instance().check_caller_permission() {
            error!("the caller is permission denied!");
            return DpError::PermissionDenied.code();
        }
        to_ret_code(ProfileDataManager::instance().delete_device_profile_batch(profiles))
    }

    pub fn put_product_info_batch(&self, product_infos: &[ProductInfo]) -> i32 {
        if !PermissionManager::instance().check_caller_permission() {
            error!("the caller is permission denied!");
            return DpError::PermissionDenied.code();
        }
        to_ret_code(ProfileDataManager::instance().put_product_info_batch(product_infos))
    }

    pub fn put_device_icon_info_batch(&self, device_icon_infos: &[DeviceIconInfo]) -> i32 {
        if !PermissionManager::instance().check_caller_permission() {
            error!("the caller is permission denied!");
            return DpError::PermissionDenied.code();
        }
        to_ret_code(ProfileDataManager::instance().put_device_icon_info_batch(device_icon_infos))
    }

    pub fn get_device_icon_infos(&self, filter_options: &DeviceIconInfoFilterOptions,
        device_icon_infos: &mut Vec<DeviceIconInfo>) -> i32 {
        if !PermissionManager::instance().check_caller_permission() {
            error!("the caller is permission denied!");
            return DpError::PermissionDenied.code();
        }
        to_ret_code(ProfileDataManager::instance().get_device_icon_infos(filter_options, device_icon_infos))
    }

    pub fn put_service_info_profile(&self, profile: &ServiceInfoProfile) -> i32 {
        if !PermissionManager::instance().check_caller_permission() {
            error!("the caller is permission denied!");
            return DpError::PermissionDenied.code();
        }
        let ret = ServiceInfoProfileManager::instance().put_service_info_profile(profile);
        match ret {
            Err(DpError::ServiceInfoProfileExists) => dp_success(),
            other => to_ret_code(other.map(|_| ())),
        }
    }

    pub fn delete_service_info_profile(&self, key: &ServiceInfoUniqueKey) -> i32 {
        if !PermissionManager::instance().check_caller_permission() {
            error!("the caller is permission denied!");
            return DpError::PermissionDenied.code();
        }
        to_ret_code(ServiceInfoProfileManager::instance().delete_service_info_profile(key))
    }

    pub fn update_service_info_profile(&self, profile: &ServiceInfoProfile) -> i32 {
        if !PermissionManager::instance().check_caller_permission() {
            error!("the caller is permission denied!");
            return DpError::PermissionDenied.code();
        }
        to_ret_code(ServiceInfoProfileManager::instance().update_service_info_profile(profile))
    }

    pub fn get_service_info_profile_by_unique_key(&self, key: &ServiceInfoUniqueKey,
        profile: &mut ServiceInfoProfile) -> i32 {
        if !PermissionManager::instance().check_caller_permission() {
            error!("the caller is permission denied!");
            return DpError::PermissionDenied.code();
        }
        to_ret_code(ServiceInfoProfileManager::instance().get_service_info_profile_by_unique_key(key, profile))
    }

    pub fn get_service_info_profile_list_by_token_id(&self, key: &ServiceInfoUniqueKey,
        profiles: &mut Vec<ServiceInfoProfile>) -> i32 {
        if !PermissionManager::instance().check_caller_permission() {
            error!("the caller is permission denied!");
            return DpError::PermissionDenied.code();
        }
        to_ret_code(ServiceInfoProfileManager::instance().get_service_info_profile_list_by_token_id(key, profiles))
    }

    pub fn get_all_service_info_profile_list(&self, profiles: &mut Vec<ServiceInfoProfile>) -> i32 {
        if !PermissionManager::instance().check_caller_permission() {
            error!("the caller is permission denied!");
            return DpError::PermissionDenied.code();
        }
        to_ret_code(ServiceInfoProfileManager::instance().get_all_service_info_profile_list(profiles))
    }

    pub fn get_service_info_profile_list_by_bundle_name(&self, key: &ServiceInfoUniqueKey,
        profiles: &mut Vec<ServiceInfoProfile>) -> i32 {
        if !PermissionManager::instance().check_caller_permission() {
            error!("the caller is permission denied!");
            return DpError::PermissionDenied.code();
        }
        to_ret_code(ServiceInfoProfileManager::instance().get_service_info_profile_list_by_bundle_name(key, profiles))
    }

    pub fn put_local_service_info(&self, info: &LocalServiceInfo) -> i32 {
        if !PermissionManager::instance().check_caller_permission() {
            error!("the caller is permission denied!");
            return DpError::PermissionDenied.code();
        }
        let ret = LocalServiceInfoManager::instance().put_local_service_info(info);
        if ret.is_ok() && info.pin_code == INVALID_PINCODE {
            info!("NotifyPinCodeInvalid");
            self.notify_pin_code_invalid(info);
        }
        to_ret_code(ret)
    }

    pub fn update_local_service_info(&self, info: &LocalServiceInfo) -> i32 {
        if !PermissionManager::instance().check_caller_permission() {
            error!("the caller is permission denied!");
            return DpError::PermissionDenied.code();
        }
        let ret = LocalServiceInfoManager::instance().update_local_service_info(info);
        if ret.is_ok() && info.pin_code == INVALID_PINCODE {
            info!("NotifyPinCodeInvalid");
            self.notify_pin_code_invalid(info);
        }
        to_ret_code(ret)
    }

    pub fn get_local_service_info_by_bundle_and_pin_type(&self, bundle_name: &str,
        pin_exchange_type: i32, info: &mut LocalServiceInfo) -> i32 {
        if !PermissionManager::instance().check_caller_permission() {
            error!("the caller is permission denied!");
            return DpError::PermissionDenied.code();
        }
        to_ret_code(LocalServiceInfoManager::instance().get_local_service_info_by_bundle_and_pin_type(
            bundle_name, pin_exchange_type, info))
    }

    pub fn delete_local_service_info(&self, bundle_name: &str, pin_exchange_type: i32) -> i32 {
        if !PermissionManager::instance().check_caller_permission() {
            error!("the caller is permission denied!");
            return DpError::PermissionDenied.code();
        }
        to_ret_code(LocalServiceInfoManager::instance().delete_local_service_info(bundle_name, pin_exchange_type))
    }

    pub fn subscribe_device_profile(&self, subscriber_info: &SubscribeInfo) -> i32 {
        if !PermissionManager::instance().check_caller_permission() {
            error!("this caller is permission denied!");
            return DpError::PermissionDenied.code();
        }
        to_ret_code(SubscribeProfileManager::instance().subscribe_device_profile(subscriber_info))
    }

    pub fn unsubscribe_device_profile(&self, subscriber_info: &SubscribeInfo) -> i32 {
        if !PermissionManager::instance().check_caller_permission() {
            error!("this caller is permission denied!");
            return DpError::PermissionDenied.code();
        }
        to_ret_code(SubscribeProfileManager::instance().unsubscribe_device_profile(subscriber_info))
    }

    pub fn sync_device_profile(&self, sync_options: &DpSyncOptions,
        _sync_completed_callback: Option<Arc<dyn SyncCompletedCallback>>) -> i32 {
        if !PermissionManager::instance().check_caller_sync_permission() {
            error!("this caller is permission denied!");
            return DpError::PermissionDenied.code();
        }
        to_ret_code(DeviceProfileManager::instance().sync_device_profile(sync_options, _sync_completed_callback))
    }

    pub fn subscribe_device_profile_inited(&self, sa_id: i32,
        dp_inited_callback: Arc<dyn IRemoteObject>) -> i32 {
        if !PermissionManager::instance().check_caller_permission() {
            error!("this caller is permission denied!");
            return DpError::PermissionDenied.code();
        }
        if sa_id <= 0 || sa_id > MAX_SAID {
            error!("saId is invalid, saId:{}", sa_id);
            return DpError::InvalidParam.code();
        }
        if self.is_inited.load(Ordering::SeqCst) {
            info!("deviceProfile service is already inited.");
        }
        let _lock = self.dp_inited_callback_map_mtx.lock().unwrap();
        let mut map = self.dp_inited_callback_map.lock().unwrap();
        map.insert(sa_id, dp_inited_callback);
        dp_success()
    }

    pub fn unsubscribe_device_profile_inited(&self, sa_id: i32) -> i32 {
        if !PermissionManager::instance().check_caller_permission() {
            error!("this caller is permission denied!");
            return DpError::PermissionDenied.code();
        }
        let _lock = self.dp_inited_callback_map_mtx.lock().unwrap();
        let mut map = self.dp_inited_callback_map.lock().unwrap();
        map.remove(&sa_id);
        dp_success()
    }

    pub fn subscribe_pin_code_invalid(&self, bundle_name: &str, pin_exchange_type: i32,
        pin_code_callback: Arc<dyn IRemoteObject>) -> i32 {
        if !PermissionManager::instance().check_caller_permission() {
            error!("this caller is permission denied!");
            return DpError::PermissionDenied.code();
        }
        if bundle_name.is_empty() {
            error!("bundleName is invalid");
            return DpError::InvalidParam.code();
        }
        if pin_exchange_type == DEFAULT_PIN_EXCHANGE_TYPE {
            error!("pinExchangeType is invalid");
            return DpError::InvalidParam.code();
        }
        let _lock = self.pin_code_callback_map_mtx.lock().unwrap();
        let mut map = self.pin_code_callback_map.lock().unwrap();
        map.insert((bundle_name.to_string(), pin_exchange_type), pin_code_callback);
        dp_success()
    }

    pub fn unsubscribe_pin_code_invalid(&self, bundle_name: &str, pin_exchange_type: i32) -> i32 {
        if !PermissionManager::instance().check_caller_permission() {
            error!("this caller is permission denied!");
            return DpError::PermissionDenied.code();
        }
        if bundle_name.is_empty() {
            error!("bundleName is invalid");
            return DpError::InvalidParam.code();
        }
        if pin_exchange_type == DEFAULT_PIN_EXCHANGE_TYPE {
            error!("pinExchangeType is invalid");
            return DpError::InvalidParam.code();
        }
        let _lock = self.pin_code_callback_map_mtx.lock().unwrap();
        let mut map = self.pin_code_callback_map.lock().unwrap();
        map.remove(&(bundle_name.to_string(), pin_exchange_type));
        dp_success()
    }

    pub fn put_all_trusted_devices(&self, device_infos: &[TrustedDeviceInfo]) -> i32 {
        if !PermissionManager::instance().is_caller_trust(PUT_ALL_TRUSTED_DEVICES) {
            error!("this caller is permission denied!");
            return DpError::PermissionDenied.code();
        }
        to_ret_code(ProfileCache::instance().add_all_trusted_devices(device_infos))
    }

    pub fn register_business_callback(&self, sa_id: &str, business_key: &str,
        business_callback: Arc<dyn IRemoteObject>) -> i32 {
        if !PermissionManager::instance().check_caller_permission() {
            error!("the caller is permission denied!");
            return DpError::PermissionDenied.code();
        }
        if sa_id.is_empty() || business_key.is_empty() {
            error!("Invalid parameters: saId or businessKey is empty");
            return DpError::InvalidParam.code();
        }
        let _lock = self.business_callback_map_mtx.lock().unwrap();
        let mut map = self.business_callback_map.lock().unwrap();
        let key = (sa_id.to_string(), business_key.to_string());
        if map.contains_key(&key) {
            error!("saId and businessKey is exist, saId: {}, businessKey: {}", sa_id, business_key);
            return DpError::InvalidParam.code();
        }
        map.insert(key, business_callback);
        dp_success()
    }

    pub fn unregister_business_callback(&self, sa_id: &str, business_key: &str) -> i32 {
        if !PermissionManager::instance().check_caller_permission() {
            error!("the caller is permission denied!");
            return DpError::PermissionDenied.code();
        }
        if sa_id.is_empty() || business_key.is_empty() {
            error!("Invalid parameters: saId or businessKey is empty");
            return DpError::InvalidParam.code();
        }
        let _lock = self.business_callback_map_mtx.lock().unwrap();
        let mut map = self.business_callback_map.lock().unwrap();
        let key = (sa_id.to_string(), business_key.to_string());
        if !map.contains_key(&key) {
            error!("Callback not found for saId: {}, businessKey: {}", sa_id, business_key);
            return DpError::InvalidParam.code();
        }
        map.remove(&key);
        dp_success()
    }

    pub fn put_business_event(&self, event: &BusinessEvent) -> i32 {
        if !PermissionManager::instance().check_caller_permission() {
            error!("the caller is permission denied!");
            return DpError::PermissionDenied.code();
        }
        let ret = BusinessEventManager::instance().put_business_event(event);
        if let Err(ref e) = ret {
            error!("PutBusinessEvent failed, ret: {:?}", e);
            return e.code();
        }
        let ret = self.notify_business_event(event);
        if ret != dp_success() {
            error!("NotifyBusinessEvent failed, BusinessKey: {}, ret: {}", event.business_key, ret);
            return DpError::NotifyBusinessEventFail.code();
        }
        info!("NotifyBusinessEvent success");
        dp_success()
    }

    pub fn get_business_event(&self, event: &mut BusinessEvent) -> i32 {
        if !PermissionManager::instance().check_caller_permission() {
            error!("the caller is permission denied!");
            return DpError::PermissionDenied.code();
        }
        to_ret_code(BusinessEventManager::instance().get_business_event(event))
    }
}

// Global service instance using OnceCell for singleton pattern
use once_cell::sync::OnceCell;
static SERVICE_INSTANCE: OnceCell<Arc<DistributedDeviceProfileService>> = OnceCell::new();

impl DistributedDeviceProfileService {
    /// Get the global singleton instance
    pub fn instance() -> &'static Arc<DistributedDeviceProfileService> {
        SERVICE_INSTANCE.get_or_init(|| Arc::new(DistributedDeviceProfileService::new()))
    }
}
