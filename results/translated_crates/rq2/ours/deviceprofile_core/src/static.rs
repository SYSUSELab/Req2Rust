
fn simple_json_parse(s: &str) -> Result<String, crate::ProfileError> {
    Ok(s.to_string())
}
pub use crate::*;

// 管理静态特征画像的 KV 存储，提供通过静态能力摘要的查询机制，包含 JSON 解析、版本比较和缓存写入。

use crate::ProfileError;
use crate::CharacteristicProfile;
use crate::IKvAdapter;
use crate::utils::ProfileCache;
use crate::utils::ProfileUtils;
use crate::kv_adapter::{KVAdapter, KvDataChangeListener, KvSyncCompletedListener, KvDeathRecipient, TYPE_STATICS};
use std::sync::Arc;
use std::sync::Mutex;


// unit_id: unit.rust.static.struct
// description: 管理静态特征画像的单例结构体。内部持有 KV 存储适配器（Arc<dyn IKvAdapter>），并通过 Mutex 保护初始化和并发访问，保证线程安全。
// requirements_refs: requirements://core/files/src_deviceprofilemanager_static_profile_manager_cpp, requirements://core/files/include_deviceprofilemanager_static_profile_manager_h
// BEGIN GENERATED BODY unit.rust.static.struct
pub struct StaticProfileManager {
    store: std::sync::Mutex<Option<std::sync::Arc<dyn crate::IKvAdapter + Send + Sync>>>,
}
// END GENERATED BODY unit.rust.static.struct

// unit_id: unit.rust.static.instance
// description: 返回 StaticProfileManager 的全局单例引用。使用 OnceLock 保证惰性初始化，首次调用时创建实例（store 为空），随后由 init() 方法填充适配器。调用方需确保在调用 put/get 等操作前已通过 init() 完成初始化。
// requirements_refs: requirements://core/files/src_deviceprofilemanager_static_profile_manager_cpp, requirements://core/files/include_deviceprofilemanager_static_profile_manager_h
// BEGIN GENERATED BODY unit.rust.static.instance
impl StaticProfileManager {
    pub fn instance() -> &'static Self {
        static INSTANCE: std::sync::OnceLock<StaticProfileManager> = std::sync::OnceLock::new();
        INSTANCE.get_or_init(|| StaticProfileManager {
            store: std::sync::Mutex::new(None),
        })
    }
    pub fn init(&self) -> Result<(), ProfileError> {
        let mut store_guard = self.store.lock().map_err(|_| ProfileError::InternalError)?;
        let adapter = KVAdapter::new(
            "distributed_device_profile_service".to_string(),
            "dp_kv_static_store".to_string(),
            TYPE_STATICS,
            KvDataChangeListener::new("dp_kv_static_store".to_string()),
            KvSyncCompletedListener::new("dp_kv_static_store".to_string()),
            KvDeathRecipient::new("dp_kv_static_store".to_string()),
        );
        let mut box_adapter: Box<dyn IKvAdapter> = Box::new(adapter);
        box_adapter.init()?;
        box_adapter.register_data_change_listener()?;
        let arc_adapter: std::sync::Arc<dyn IKvAdapter> = std::sync::Arc::from(box_adapter);
        *store_guard = Some(arc_adapter);
        Ok(())
    }
    pub fn put_characteristic_profile(&self, profile: &CharacteristicProfile) -> Result<(), ProfileError> {
        put_characteristic_profile(profile)
    }
    pub fn get_characteristic_profile(&self, device_id: &str, service_name: &str, characteristic_key: &str) -> Result<CharacteristicProfile, ProfileError> {
        get_characteristic_profile(device_id, service_name, characteristic_key)
    }
    pub fn uninit(&self) -> Result<(), ProfileError> {
        let mut guard = self.store.lock().map_err(|_| ProfileError::InternalError)?;
        *guard = None;
        Ok(())
    }
}
// END GENERATED BODY unit.rust.static.instance


// unit_id: unit.rust.static.init
// description: 初始化静态特征画像 KV 存储。接受一个拥有所有权的 IKvAdapter trait 对象，调用其 init() 方法完成底层初始化；若成功，将适配器包装为 Arc<dyn IKvAdapter> 并存入全局单例的 store 字段（锁保护）。若 store 已存在（重复调用），返回 CacheExist 错误。该方法由服务启动流程调用一次。
// requirements_refs: requirements://core/files/src_deviceprofilemanager_static_profile_manager_cpp, requirements://core/files/include_deviceprofilemanager_static_profile_manager_h
// BEGIN GENERATED BODY unit.rust.static.init
pub fn init(mut adapter: Box<dyn IKvAdapter>) -> Result<(), ProfileError> {
    let manager = crate::static_mod::StaticProfileManager::instance();
    let mut store_guard = manager.store.lock().map_err(|_| ProfileError::InternalError)?;
    if store_guard.is_some() {
        return Err(ProfileError::CacheExist);
    }
    adapter.init()?;
    let arc_adapter: std::sync::Arc<dyn IKvAdapter> = std::sync::Arc::from(adapter);
    *store_guard = Some(arc_adapter);
    Ok(())
}
// END GENERATED BODY unit.rust.static.init

// unit_id: unit.rust.static.put
// description: 向静态 KV 存储写入一个特征画像。验证输入有效性，检查缓存是否已存在（存在则返回 CacheExist），通过 ProfileUtils 生成特定 DB 键值对（CHAR#... 前缀），调用适配器 put_batch 批量写入，成功后将画像添加到 ProfileCache。
// requirements_refs: requirements://core/files/src_deviceprofilemanager_static_profile_manager_cpp, requirements://core/files/include_deviceprofilemanager_static_profile_manager_h
// BEGIN GENERATED BODY unit.rust.static.put
pub fn put_characteristic_profile(profile: &crate::CharacteristicProfile) -> Result<(), crate::ProfileError> {
    let instance = crate::static_mod::StaticProfileManager::instance();
    let guard = instance.store.lock().unwrap();
    let adapter = guard.as_ref().ok_or(crate::ProfileError::InvalidParams)?;


    if !crate::utils::ProfileUtils::is_char_profile_valid(profile) {
        return Err(crate::ProfileError::InvalidParams);
    }

    if crate::utils::ProfileCache::instance().is_char_profile_exist(profile) {
        return Err(crate::ProfileError::CacheExist);
    }

    let entries = crate::utils::ProfileUtils::characteristic_profile_to_entries(profile, profile.is_multi_user);

    adapter.put_batch(&entries).map_err(|_| crate::ProfileError::KvPutFail)?;

    crate::utils::ProfileCache::instance().add_static_char_profile(profile.clone());

    Ok(())
}
// END GENERATED BODY unit.rust.static.put

// unit_id: unit.rust.static.get
// description: 查询静态特征画像。先验证参数有效性，然后检查缓存；未命中时通过 KV 存储获取静态能力摘要（固定服务名/特征键），解析其 JSON 负载，调用内部 helper 解析并展开所有静态画像，最后根据查找键返回目标画像并更新缓存。失败时返回相应错误。
// calls: unit.rust.static.parse_and_load_static_profiles
// requirements_refs: requirements://core/files/src_deviceprofilemanager_static_profile_manager_cpp, requirements://core/files/include_deviceprofilemanager_static_profile_manager_h
// BEGIN GENERATED BODY unit.rust.static.get
pub fn get_characteristic_profile(device_id: &str, service_name: &str, characteristic_key: &str) -> Result<crate::CharacteristicProfile, crate::ProfileError> {
    // validate parameters
    if !crate::utils::ProfileUtils::is_key_valid(device_id) ||
       !crate::utils::ProfileUtils::is_key_valid(service_name) ||
       !crate::utils::ProfileUtils::is_key_valid(characteristic_key) {
        return Err(crate::ProfileError::InvalidParams);
    }

    let cache = crate::utils::ProfileCache::instance();
    if let Some(profile) = cache.get_static_characteristic_profile(device_id, service_name, characteristic_key) {
        return Ok(profile);
    }

    let manager = crate::static_mod::StaticProfileManager::instance();
    let store_guard = manager.store.lock().map_err(|_| crate::ProfileError::InternalError)?;
    let store = store_guard.as_ref().ok_or(crate::ProfileError::InternalError)?;

    // retrieve static capability summary
    let base_key = crate::utils::ProfileUtils::generate_char_profile_key(device_id, crate::STATIC_CAPABILITY_SVR_ID, crate::STATIC_CAPABILITY_CHAR_ID);
    let key_key = format!("{}#{}", base_key, crate::CHARACTERISTIC_KEY);
    let value_key = format!("{}#{}", base_key, crate::CHARACTERISTIC_VALUE);

    let char_key_value = store.get(&key_key).map_err(|_| crate::ProfileError::KvGetFail)?;
    let char_value_value = store.get(&value_key).map_err(|_| crate::ProfileError::KvGetFail)?;

    let mut entries = std::collections::HashMap::new();
    entries.insert(key_key, char_key_value);
    entries.insert(value_key, char_value_value);

    let static_capability_profile = crate::utils::ProfileUtils::entries_to_characteristic_profile(&entries)
        .map_err(|_| crate::ProfileError::JsonParseFail)?;

    let json_str = &static_capability_profile.value;
    // Use lightweight JSON extraction from static_capability
    let version = crate::static_capability::json_find_key_value_raw(json_str, "staticCapabilityVersion")
        .and_then(|(v, _)| crate::static_capability::extract_string_content(v))
        .ok_or(crate::ProfileError::JsonParseFail)?;
    let value = crate::static_capability::json_find_key_value_raw(json_str, "staticCapabilityValue")
        .and_then(|(v, _)| crate::static_capability::extract_string_content(v))
        .ok_or(crate::ProfileError::JsonParseFail)?;

    let profiles_map = parse_and_load_static_profiles(device_id, version, value)?;

    let lookup_key = crate::utils::ProfileUtils::generate_char_profile_key(device_id, service_name, characteristic_key);
    let profile = profiles_map.get(&lookup_key).ok_or(crate::ProfileError::NotFound)?.clone();

    cache.add_static_characteristic_profile_batch(&profiles_map);

    Ok(profile)
}
// END GENERATED BODY unit.rust.static.get

// unit_id: unit.rust.static.parse_and_load_static_profiles
// description: 内部辅助函数。解析静态能力版本和数值，通过正则验证版本格式，然后调用 StaticCapabilityLoader 模块加载并展开为特征画像映射。仅供 get_characteristic_profile 调用。
// BEGIN GENERATED BODY unit.rust.static.parse_and_load_static_profiles
fn parse_and_load_static_profiles(device_id: &str, static_capability_version: &str, static_capability_value: &str) -> Result<std::collections::HashMap<String, crate::CharacteristicProfile>, crate::ProfileError> {
    // Expand static capability into characteristic profiles
    crate::static_capability::StaticCapabilityLoader::instance()
        .load_static_profiles(device_id, static_capability_value, static_capability_version)
}
// END GENERATED BODY unit.rust.static.parse_and_load_static_profiles
