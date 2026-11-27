pub use crate::*;

// 管理动态设备/服务/特征画像的分布式 KV 存储，实现多用户键生成、首次初始化缓存、批量写入、数据一致性修复和 E2E 同步触发。

use crate::ProfileError;
use crate::PermissionManager;
use crate::DeviceProfile;
use crate::ServiceProfile;
use crate::CharacteristicProfile;
use crate::ISyncCompletedCallback;

use crate::utils::ProfileUtils;
use crate::utils::ProfileCache;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering;
use std::collections::HashMap;
use std::collections::HashSet;


// unit_id: unit.rust.dynamic.struct
// description: 定义动态画像管理器核心结构体 DeviceProfileManager，持有 KV 存储适配器、首次初始化标志、临时缓存和互斥锁。
// requirements_refs: requirements://core/files/include_deviceprofilemanager_device_profile_manager_h
// BEGIN GENERATED BODY unit.rust.dynamic.struct
pub struct DeviceProfileManager {
    device_profile_store: Mutex<Option<Arc<dyn IKvAdapter>>>,
    put_temp_cache: Mutex<HashMap<String, String>>,
    dynamic_store_mutex: Mutex<()>,
    is_first_init: AtomicBool,
    local_udid: std::sync::OnceLock<String>,
    local_uuid: std::sync::OnceLock<String>,
}
// END GENERATED BODY unit.rust.dynamic.struct

// unit_id: unit.rust.dynamic.init
// description: 实现 DeviceProfileManager 的全局实例获取和初始化。初始化时构造 KVAdapter，注册监听器，并通过查询本地设备前缀判断是否为首次初始化。对应 unit.dynamic.init 角色。
// requirements_refs: requirements://core/files/src_deviceprofilemanager_device_profile_manager_cpp, requirements://core/files/src_persistenceadapter_kvadapter_kv_adapter_cpp
// BEGIN GENERATED BODY unit.rust.dynamic.init
impl DeviceProfileManager {
    pub fn instance() -> &'static DeviceProfileManager {
        static INSTANCE: std::sync::OnceLock<DeviceProfileManager> = std::sync::OnceLock::new();
        INSTANCE.get_or_init(|| DeviceProfileManager {
            device_profile_store: std::sync::Mutex::new(None),
            is_first_init: std::sync::atomic::AtomicBool::new(true),
            put_temp_cache: std::sync::Mutex::new(std::collections::HashMap::new()),
            dynamic_store_mutex: std::sync::Mutex::new(()),
            local_udid: std::sync::OnceLock::new(),
            local_uuid: std::sync::OnceLock::new(),
        })
    }

    pub fn init(&self) -> Result<(), crate::ProfileError> {
        use crate::{IKvAdapter, ProfileError};
        use crate::kv_adapter::{KVAdapter, KvDataChangeListener, KvSyncCompletedListener, KvDeathRecipient, TYPE_DYNAMICAL};

        // 创建监听器
        let data_listener = KvDataChangeListener::new("dp_kv_store".to_string());
        let sync_listener = KvSyncCompletedListener::new("dp_kv_store".to_string());
        let death_listener = KvDeathRecipient::new("dp_kv_store".to_string());

        // 创建 KVAdapter 实例（使用 OHOS 标准 app_id 和 store_id）
        let mut adapter = KVAdapter::new(
            crate::kv_adapter::APP_ID_DEVICE_PROFILE.to_string(),
            crate::kv_adapter::DISTRIBUTED_KV_STORE_NAME.to_string(),
            TYPE_DYNAMICAL,
            data_listener,
            sync_listener,
            death_listener,
        );

        // 初始化 KV 存储，内部重试最多 30 次，失败返回 KvInitFail
        adapter.init().map_err(|_| ProfileError::KvInitFail)?;

        // 获取本地设备 UDID 和 UUID
        let cache = ProfileCache::instance();
        let local_udid = cache.get_local_udid();
        let local_uuid = cache.get_local_uuid();
        self.local_udid.set(local_udid.clone()).unwrap();
        self.local_uuid.set(local_uuid.clone()).unwrap();

        // 生成键前缀
        let local_udid = self.local_udid.get().unwrap().clone();
        let local_uuid = self.local_uuid.get().unwrap().clone();
        let prefix = ProfileUtils::generate_device_profile_key(&local_udid);

        // 查询现有数据
        let mut values: HashMap<String, String> = HashMap::new();
        let get_result = adapter.get_by_prefix(&prefix, &mut values);

        // 根据查询结果设置 is_first_init
        let is_first = match get_result {
            Ok(()) => values.is_empty(),
            Err(_) => true, // 失败时保持 true
        };
        self.is_first_init.store(is_first, Ordering::SeqCst);

        // 将 adapter 存入 store
        {
            let mut store_lock = self.device_profile_store.lock().map_err(|_| ProfileError::InternalError)?;
            *store_lock = Some(Arc::new(adapter));
        }

        Ok(())
    }
}
// END GENERATED BODY unit.rust.dynamic.init

// unit_id: unit.rust.dynamic.cache
// description: 实现首次初始化时的临时缓存管理：向缓存添加条目，以及持久化整个缓存到 KV 存储并更新初始化标志。对应 unit.dynamic.cache 角色。
// requirements_refs: requirements://core/files/src_deviceprofilemanager_device_profile_manager_cpp
// BEGIN GENERATED BODY unit.rust.dynamic.cache
impl DeviceProfileManager {
    pub fn add_to_temp_cache(&self, entries: &HashMap<String, String>) {
        let mut cache = self.put_temp_cache.lock().unwrap();
        for (k, v) in entries {
            cache.insert(k.clone(), v.clone());
        }
    }

    pub fn save_put_temp_cache(&self, entries: &HashMap<String, String>) -> Result<(), ProfileError> {
        // Merge with internal put_temp_cache
        let merged_entries = {
            let cache = self.put_temp_cache.lock().unwrap();
            let mut merged = cache.clone();
            for (k, v) in entries {
                merged.insert(k.clone(), v.clone());
            }
            merged
        };

        if merged_entries.is_empty() {
            self.is_first_init.store(false, Ordering::Release);
            return Ok(());
        }

        let store_lock = self.device_profile_store.lock().map_err(|_| ProfileError::InternalError)?;
        let store = store_lock.as_ref().ok_or(ProfileError::KvInitFail)?;
        if let Err(e) = store.put_batch(&merged_entries) {
            return Err(e);
        }

        self.is_first_init.store(false, Ordering::Release);
        {
            let mut cache = self.put_temp_cache.lock().unwrap();
            cache.clear();
        }
        Ok(())
    }

    pub fn is_first_init_db(&self) -> bool {
        self.is_first_init.load(Ordering::Acquire)
    }

    pub fn reset_first(&self) {
        self.is_first_init.store(false, Ordering::Release);
    }
}
// END GENERATED BODY unit.rust.dynamic.cache

// unit_id: unit.rust.dynamic.put
// description: 实现 DeviceProfileManager 的各类画像写入方法（单个/批量），包括数据验证、多用户键生成、首次初始化缓存和批量 KV 写入。对应 unit.dynamic.put 角色。
// requirements_refs: requirements://core/files/src_deviceprofilemanager_device_profile_manager_cpp
// BEGIN GENERATED BODY unit.rust.dynamic.put
impl DeviceProfileManager {
    pub fn put_device_profile(&self, profile: &DeviceProfile) -> Result<(), ProfileError> {
        if !PermissionManager::instance().is_caller_trust("PutDeviceProfile") {
            return Err(ProfileError::PermissionDenied);
        }
        if !ProfileUtils::is_dev_profile_valid(profile) {
            return Err(ProfileError::InvalidParams);
        }
        let mut entries = HashMap::new();
        if profile.is_multi_user {
            let multi_entries = ProfileUtils::device_profile_to_entries(profile, true);
            entries.extend(multi_entries);
            let foreground_user_id = crate::multi_user::MultiUserManager::instance().get_current_foreground_user_id();
            if profile.user_id == foreground_user_id {
                let default_entries = ProfileUtils::device_profile_to_entries(profile, false);
                entries.extend(default_entries);
            }
        } else {
            let default_entries = ProfileUtils::device_profile_to_entries(profile, false);
            entries.extend(default_entries);
        }

        if self.is_first_init.load(Ordering::Acquire) {
            self.add_to_temp_cache(&entries);
            Ok(())
        } else {
            let store_lock = self.device_profile_store.lock().map_err(|_| ProfileError::InternalError)?;
            match store_lock.as_ref() {
                Some(store) => store.put_batch(&entries).map_err(|_| ProfileError::DpPutKvDbFail),
                None => Err(ProfileError::DpKvDbPtrNull),
            }
        }
    }

    pub fn put_service_profile(&self, profile: &ServiceProfile) -> Result<(), ProfileError> {
        if !PermissionManager::instance().is_caller_trust("PutServiceProfile") {
            return Err(ProfileError::PermissionDenied);
        }
        if !ProfileUtils::is_svr_profile_valid(profile) {
            return Err(ProfileError::InvalidParams);
        }
        let mut entries = HashMap::new();
        if profile.is_multi_user {
            let multi_entries = ProfileUtils::service_profile_to_entries(profile, true);
            entries.extend(multi_entries);
            let foreground_user_id = crate::multi_user::MultiUserManager::instance().get_current_foreground_user_id();
            if profile.user_id == foreground_user_id {
                let default_entries = ProfileUtils::service_profile_to_entries(profile, false);
                entries.extend(default_entries);
            }
        } else {
            let default_entries = ProfileUtils::service_profile_to_entries(profile, false);
            entries.extend(default_entries);
        }

        if self.is_first_init.load(Ordering::Acquire) {
            self.add_to_temp_cache(&entries);
            Ok(())
        } else {
            let store_lock = self.device_profile_store.lock().map_err(|_| ProfileError::InternalError)?;
            match store_lock.as_ref() {
                Some(store) => store.put_batch(&entries).map_err(|_| ProfileError::DpPutKvDbFail),
                None => Err(ProfileError::DpKvDbPtrNull),
            }
        }
    }

    pub fn put_service_profile_batch(&self, profiles: &[ServiceProfile]) -> Result<(), ProfileError> {
        if !PermissionManager::instance().is_caller_trust("PutServiceProfileBatch") {
            return Err(ProfileError::PermissionDenied);
        }
        let mut entries = HashMap::new();
        for profile in profiles {
            if !ProfileUtils::is_svr_profile_valid(profile) {
                continue;
            }
            if profile.is_multi_user {
                let multi_entries = ProfileUtils::service_profile_to_entries(profile, true);
                entries.extend(multi_entries);
                let foreground_user_id = crate::multi_user::MultiUserManager::instance().get_current_foreground_user_id();
                if profile.user_id == foreground_user_id {
                    let default_entries = ProfileUtils::service_profile_to_entries(profile, false);
                    entries.extend(default_entries);
                }
            } else {
                let default_entries = ProfileUtils::service_profile_to_entries(profile, false);
                entries.extend(default_entries);
            }
        }

        if self.is_first_init.load(Ordering::Acquire) {
            self.add_to_temp_cache(&entries);
            Ok(())
        } else {
            let store_lock = self.device_profile_store.lock().map_err(|_| ProfileError::InternalError)?;
            match store_lock.as_ref() {
                Some(store) => store.put_batch(&entries).map_err(|_| ProfileError::DpPutKvDbFail),
                None => Err(ProfileError::DpKvDbPtrNull),
            }
        }
    }

    pub fn put_characteristic_profile(&self, profile: &CharacteristicProfile) -> Result<(), ProfileError> {
        if !PermissionManager::instance().is_caller_trust("PutCharacteristicProfile") {
            return Err(ProfileError::PermissionDenied);
        }
        if !ProfileUtils::is_char_profile_valid(profile) {
            return Err(ProfileError::InvalidParams);
        }
        let mut entries = HashMap::new();
        if profile.is_multi_user {
            let multi_entries = ProfileUtils::characteristic_profile_to_entries(profile, true);
            entries.extend(multi_entries);
            let foreground_user_id = crate::multi_user::MultiUserManager::instance().get_current_foreground_user_id();
            if profile.user_id == foreground_user_id {
                let default_entries = ProfileUtils::characteristic_profile_to_entries(profile, false);
                entries.extend(default_entries);
            }
        } else {
            let default_entries = ProfileUtils::characteristic_profile_to_entries(profile, false);
            entries.extend(default_entries);
        }

        if self.is_first_init.load(Ordering::Acquire) {
            self.add_to_temp_cache(&entries);
            Ok(())
        } else {
            let store_lock = self.device_profile_store.lock().map_err(|_| ProfileError::InternalError)?;
            match store_lock.as_ref() {
                Some(store) => store.put_batch(&entries).map_err(|_| ProfileError::DpPutKvDbFail),
                None => Err(ProfileError::DpKvDbPtrNull),
            }
        }
    }

    pub fn put_characteristic_profile_batch(&self, profiles: &[CharacteristicProfile]) -> Result<(), ProfileError> {
        if !PermissionManager::instance().is_caller_trust("PutCharacteristicProfileBatch") {
            return Err(ProfileError::PermissionDenied);
        }
        let mut entries = HashMap::new();
        for profile in profiles {
            if !ProfileUtils::is_char_profile_valid(profile) {
                continue;
            }
            if profile.is_multi_user {
                let multi_entries = ProfileUtils::characteristic_profile_to_entries(profile, true);
                entries.extend(multi_entries);
                let foreground_user_id = crate::multi_user::MultiUserManager::instance().get_current_foreground_user_id();
                if profile.user_id == foreground_user_id {
                    let default_entries = ProfileUtils::characteristic_profile_to_entries(profile, false);
                    entries.extend(default_entries);
                }
            } else {
                let default_entries = ProfileUtils::characteristic_profile_to_entries(profile, false);
                entries.extend(default_entries);
            }
        }

        if self.is_first_init.load(Ordering::Acquire) {
            self.add_to_temp_cache(&entries);
            Ok(())
        } else {
            let store_lock = self.device_profile_store.lock().map_err(|_| ProfileError::InternalError)?;
            match store_lock.as_ref() {
                Some(store) => store.put_batch(&entries).map_err(|_| ProfileError::DpPutKvDbFail),
                None => Err(ProfileError::DpKvDbPtrNull),
            }
        }
    }
}
// END GENERATED BODY unit.rust.dynamic.put

// unit_id: unit.rust.dynamic.get_device_profile
// description: 根据键从 KV 存储获取设备画像并反序列化。
// requirements_refs: requirements://core/files/src_deviceprofilemanager_device_profile_manager_cpp
// BEGIN GENERATED BODY unit.rust.dynamic.get_device_profile
impl DeviceProfileManager {
    pub fn get_device_profile(&self, key: &str) -> Result<DeviceProfile, ProfileError> {
        if !PermissionManager::instance().is_caller_trust("GetDeviceProfile") {
            return Err(ProfileError::PermissionDenied);
        }
        let store_lock = self.device_profile_store.lock().map_err(|_| ProfileError::InternalError)?;
        let store = store_lock.as_ref().ok_or(ProfileError::KvGetFail)?;
        let value = match store.get(key) {
            Ok(v) => v,
            Err(e @ ProfileError::NotFound) => return Err(e),
            Err(_) => return Err(ProfileError::KvGetFail),
        };
        let mut entries = HashMap::new();
        for line in value.lines() {
            if let Some((k, v)) = line.split_once('=') {
                entries.insert(k.to_string(), v.to_string());
            } else {
                return Err(ProfileError::JsonParseFail);
            }
        }
        let profile = ProfileUtils::entries_to_device_profile(&entries);
        Ok(profile)
    }

    pub fn get_service_profile(&self, device_id: &str, service_id: &str) -> Result<ServiceProfile, ProfileError> {
        if !PermissionManager::instance().is_caller_trust("GetServiceProfile") {
            return Err(ProfileError::PermissionDenied);
        }
        Err(ProfileError::InternalError)
    }

    pub fn get_characteristic_profile(&self, device_id: &str, service_id: &str, characteristic_key: &str) -> Result<CharacteristicProfile, ProfileError> {
        if !PermissionManager::instance().is_caller_trust("GetCharacteristicProfile") {
            return Err(ProfileError::PermissionDenied);
        }
        Err(ProfileError::InternalError)
    }
}
// END GENERATED BODY unit.rust.dynamic.get_device_profile

// BEGIN additional delete methods
impl DeviceProfileManager {
    pub fn delete_device_profile(&self, device_id: &str) -> Result<(), ProfileError> {
        if !PermissionManager::instance().is_caller_trust("DeleteDeviceProfile") {
            return Err(ProfileError::PermissionDenied);
        }
        Err(ProfileError::InternalError)
    }

    pub fn delete_service_profile(&self, device_id: &str, service_id: &str, is_multi_user: bool, user_id: i32) -> Result<(), ProfileError> {
        if !PermissionManager::instance().is_caller_trust("DeleteServiceProfile") {
            return Err(ProfileError::PermissionDenied);
        }
        Err(ProfileError::InternalError)
    }

    pub fn delete_characteristic_profile(&self, device_id: &str, service_id: &str, characteristic_key: &str, is_multi_user: bool, user_id: i32) -> Result<(), ProfileError> {
        if !PermissionManager::instance().is_caller_trust("DeleteCharacteristicProfile") {
            return Err(ProfileError::PermissionDenied);
        }
        Err(ProfileError::InternalError)
    }

    pub fn delete_removed_user_data(&self, user_id: i32) -> Result<(), ProfileError> {
        if !PermissionManager::instance().is_caller_trust("DeleteRemovedUserData") {
            return Err(ProfileError::PermissionDenied);
        }
        // Stub: just remove entries from local KV that match user_id
        if user_id < 0 {
            return Err(ProfileError::InvalidParams);
        }
        let store_lock = self.device_profile_store.lock().map_err(|_| ProfileError::InternalError)?;
        let store = store_lock.as_ref().ok_or(ProfileError::KvDeleteFail)?;
        // Build prefix for local udid
        let prefix = ProfileUtils::generate_device_profile_key(self.local_udid.get().unwrap().as_str());
        let mut values: HashMap<String, String> = HashMap::new();
        store.get_by_prefix(&prefix, &mut values)?;
        let mut keys_to_delete: Vec<String> = Vec::new();
        for key in values.keys() {
            // Simple heuristic: if key contains "USER_ID" and matches user_id; real logic would parse
            if key.contains(&format!("USER_ID={}", user_id)) {
                keys_to_delete.push(key.clone());
            }
        }
        for key in keys_to_delete {
            store.delete(&key)?;
        }
        Ok(())
    }

    pub fn get_profiles_by_owner(&self, uuid: &str, out: &mut HashSet<String>) -> Result<(), ProfileError> {
        if uuid.is_empty() {
            return Err(ProfileError::InvalidParams);
        }
        let store_lock = self.device_profile_store.lock().map_err(|_| ProfileError::InternalError)?;
        let store = store_lock.as_ref().ok_or(ProfileError::KvGetFail)?;
        // In C++ this calls GetDeviceEntries which returns all entries for that uuid.
        // Simplistic: use a prefix that includes uuid; real implementation would call GetDeviceEntries.
        let prefix = uuid;
        let mut entries: HashMap<String, String> = HashMap::new();
        store.get_by_prefix(prefix, &mut entries)?;
        for key in entries.keys() {
            out.insert(key.clone());
        }
        Ok(())
    }
}
// END additional delete methods

// unit_id: unit.rust.dynamic.online
// description: 设备上线时清理本地不一致数据、远程 peer 遗留数据，并触发 E2E 同步。对应 unit.dynamic.online 角色。
// requirements_refs: requirements://core/files/src_deviceprofilemanager_device_profile_manager_cpp
// BEGIN GENERATED BODY unit.rust.dynamic.online
impl DeviceProfileManager {
    pub fn on_device_online(&self, device_info: &crate::TrustDeviceProfile) -> Result<(), ProfileError> {
        let local_data = self.fix_data_on_device_online(device_info)?;

        if device_info.os_type == OHOS_TYPE {
            self.fix_remote_data_oh(device_info, &local_data);
        } else {
            self.fix_remote_data_non_oh(device_info);
        }

        if device_info.os_type != OHOS_TYPE && device_info.is_p2p {
            self.notify_not_oh_base_online(device_info);
        }

        if self.is_e2e_sync_enabled() {
            self.trigger_e2e_sync(&device_info.network_id)?;
        }

        Ok(())
    }

    fn fix_data_on_device_online(&self, device_info: &crate::TrustDeviceProfile) -> Result<HashSet<String>, ProfileError> {
        let local_uuid = self.local_uuid.get().unwrap().as_str();
        let local_udid = self.local_udid.get().unwrap().as_str();
        let mut local_data: HashSet<String> = HashSet::new();
        self.get_profiles_by_owner(local_uuid, &mut local_data)?;
        self.fix_local_data(local_udid, &local_data);
        Ok(local_data)
    }

    fn fix_local_data(&self, local_udid: &str, local_data: &HashSet<String>) {
        let prefix = ProfileUtils::generate_device_profile_key(local_udid);
        let store_lock = match self.device_profile_store.lock() {
            Ok(l) => l,
            Err(_) => return,
        };
        let store = match store_lock.as_ref() {
            Some(s) => s,
            None => return,
        };
        let mut all_local: HashMap<String, String> = HashMap::new();
        if store.get_by_prefix(&prefix, &mut all_local).is_err() {
            return;
        }
        for key in all_local.keys() {
            if !local_data.contains(key) {
                if let Err(e) = store.delete(key) {
                    eprintln!("fix_local_data delete key {} failed: {:?}", key, e);
                }
            }
        }
    }

    fn fix_remote_data_oh(&self, device_info: &crate::TrustDeviceProfile, local_data: &HashSet<String>) {
        let remote_udid = &device_info.udid;
        let keys_to_delete: Vec<_> = local_data.iter()
            .filter(|key| key.contains(remote_udid))
            .cloned()
            .collect();
        if keys_to_delete.is_empty() {
            return;
        }
        let store_lock = match self.device_profile_store.lock() {
            Ok(l) => l,
            Err(_) => return,
        };
        let store = match store_lock.as_ref() {
            Some(s) => s,
            None => return,
        };
        for key in keys_to_delete {
            if let Err(e) = store.delete(&key) {
                eprintln!("fix_remote_data_oh delete key {} failed: {:?}", key, e);
            }
        }
    }

    fn fix_remote_data_non_oh(&self, device_info: &crate::TrustDeviceProfile) {
        let remote_udid = &device_info.udid;
        let prefix = ProfileUtils::generate_device_profile_key(remote_udid);
        let store_lock = match self.device_profile_store.lock() {
            Ok(l) => l,
            Err(_) => return,
        };
        let store = match store_lock.as_ref() {
            Some(s) => s,
            None => return,
        };
        let mut remote_entries: HashMap<String, String> = HashMap::new();
        if store.get_by_prefix(&prefix, &mut remote_entries).is_err() {
            return;
        }
        let services_to_check = ["collaborationFwk", "Nfc_Publish_Br_Mac_Address"];
        for key in remote_entries.keys() {
            if services_to_check.iter().any(|s| key.contains(s)) || key.contains("_OH") {
                if let Err(e) = store.delete(key) {
                    eprintln!("fix_remote_data_non_oh delete key {} failed: {:?}", key, e);
                }
            }
        }
    }

    fn notify_not_oh_base_online(&self, _device_info: &crate::TrustDeviceProfile) {
        // stub: real implementation would notify non-OH base of online status
    }

    fn trigger_e2e_sync(&self, remote_network_id: &str) -> Result<(), ProfileError> {
        let devices = [remote_network_id.to_owned()];
        let store_lock = self.device_profile_store.lock().map_err(|_| ProfileError::InternalError)?;
        let store = store_lock.as_ref().ok_or(ProfileError::KvSyncFail)?;
        store.sync(&devices, crate::SyncMode::PushPull)
    }

    fn is_e2e_sync_enabled(&self) -> bool {
        true
    }
}
// END GENERATED BODY unit.rust.dynamic.online

// unit_id: unit.rust.dynamic.sync
// description: 根据同步选项分组设备列表，OH 设备通过 KV sync 接口同步，非 OH 设备通过 DP 同步适配器逐个同步。对应 unit.dynamic.sync 角色。
// requirements_refs: requirements://core/files/src_deviceprofilemanager_device_profile_manager_cpp
// BEGIN GENERATED BODY unit.rust.dynamic.sync
impl DeviceProfileManager {
    pub fn sync_device_profile(&self, options: &crate::DpSyncOptions) -> Result<(), ProfileError> {
        if !PermissionManager::instance().is_caller_trust("SyncDeviceProfile") {
            return Err(ProfileError::PermissionDenied);
        }
        let devices = &options.devices;
        let sync_mode = options.sync_mode.clone();

        let (oh_devices, non_oh_devices) = ProfileCache::instance()
            .filter_and_group_online_devices(devices);

        if oh_devices.is_empty() && non_oh_devices.is_empty() {
            return Err(ProfileError::InvalidParams);
        }

        if !oh_devices.is_empty() {
            let _lock = self.dynamic_store_mutex.lock().unwrap();
            let store_lock = self.device_profile_store.lock().map_err(|_| ProfileError::InternalError)?;
            let store = store_lock.as_ref().ok_or(ProfileError::KvSyncFail)?;
            store.sync(&oh_devices, sync_mode).map_err(|_| ProfileError::KvSyncFail)?;
        }

        if !non_oh_devices.is_empty() {
            let devices_clone = non_oh_devices.clone();
            std::thread::spawn(move || {
                for device_id in &devices_clone {
                    Self::sync_with_not_oh_device(device_id);
                }
            });
        }

        Ok(())
    }

    pub fn sync_device_profile_with_callback(&self, options: &crate::DpSyncOptions, callback: Option<Arc<dyn crate::ISyncCompletedCallback>>) -> Result<(), ProfileError> {
        match self.sync_device_profile(options) {
            Ok(()) => {
                if let Some(ref cb) = callback {
                    cb.on_sync_completed(0);
                }
                Ok(())
            }
            Err(e) => {
                if let Some(ref cb) = callback {
                    cb.on_sync_completed(e.as_i32());
                }
                Err(e)
            }
        }
    }

    fn sync_with_not_oh_device(device_id: &str) {
        let adapter = crate::DpSyncAdapter::instance();
        if let Err(e) = adapter.sync_profile(device_id) {
            eprintln!("sync_with_not_oh_device failed for device {}: {:?}", device_id, e);
        }
    }
}
// END GENERATED BODY unit.rust.dynamic.sync

// Additional stubs required by init.rs
impl DeviceProfileManager {
    pub fn get_profiles_by_key_prefix(&self, prefix: &str, values: &mut HashMap<String, String>) -> Result<(), ProfileError> {
        let store_lock = self.device_profile_store.lock().map_err(|_| ProfileError::InternalError)?;
        let store = store_lock.as_ref().ok_or(ProfileError::KvGetFail)?;
        store.get_by_prefix(prefix, values)
    }

    /// Called when the foreground user changes.
    /// In C++ this migrates profiles from the old user to the new user.
    pub fn on_user_change(&self, last_user_id: i32, cur_user_id: i32) {
        if last_user_id == cur_user_id {
            return;
        }
        // For now, we just log the event. Full implementation requires key migration.
        eprintln!("DeviceProfileManager::on_user_change: last={}, cur={}", last_user_id, cur_user_id);
    }
}

pub const OHOS_TYPE: i32 = 1;

impl crate::TrustDeviceProfile {
    pub fn dump(&self) -> String {
        format!("TrustDeviceProfile: ...")
    }
}

// Make some methods accessible for other modules via re-export (already pub)
