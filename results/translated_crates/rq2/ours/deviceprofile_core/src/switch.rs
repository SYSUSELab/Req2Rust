use std::boxed::Box;
use std::sync::Arc;
pub use crate::*;

// 通过 KV 存储管理开关位掩码，结合服务映射表提供位操作和缓存刷新。

use crate::ProfileError;
use crate::CharacteristicProfile;
use crate::utils::ProfileCache;
use crate::utils::ProfileUtils;
use std::collections::HashMap;
use std::sync::Mutex;

pub const APP_ID: &str = "distributed_device_profile_service";
pub const CUR_SWITCH_LEN: u16 = 20;

pub trait SwitchAdapter {
    fn subscribe_switch_data(&self, app_id: &str) -> Result<(), ProfileError>;
    fn put_switch(&self, app_id: &str, network_id: &str, value: u32, length: u16) -> Result<(), ProfileError>;
    fn get_switch(&self, app_id: &str, network_id: &str) -> Result<(u32, u32), ProfileError>;
}

pub struct SwitchProfileKvAdapter {
    inner: Arc<dyn crate::IKvAdapter>,
}

impl SwitchProfileKvAdapter {
    pub fn new(inner: Arc<dyn crate::IKvAdapter>) -> Self { Self { inner } }
}

impl SwitchAdapter for SwitchProfileKvAdapter {
    fn subscribe_switch_data(&self, _app_id: &str) -> Result<(), ProfileError> {
        let cb: Box<dyn Fn(&str, &str) + Send + Sync> = Box::new(move |_key: &str, value: &str| {
            let parts: Vec<&str> = value.split(':').collect();
            if parts.len() != 2 {
                return;
            }
            if let Ok(bitmask) = parts[0].parse::<u32>() {
                crate::utils::ProfileCache::instance().set_cur_switch(bitmask);
            }
        });
        self.inner.register_switch_data_callback(cb)
    }
    fn put_switch(&self, _app_id: &str, network_id: &str, value: u32, length: u16) -> Result<(), ProfileError> {
        let key = format!("switch_{}", network_id);
        let data = format!("{}:{}", value, length);
        self.inner.put(&key, &data)
    }
    fn get_switch(&self, _app_id: &str, network_id: &str) -> Result<(u32, u32), ProfileError> {
        let key = format!("switch_{}", network_id);
        let data = self.inner.get(&key).map_err(|_| ProfileError::DpGetKvDbFail)?;
        let parts: Vec<&str> = data.split(':').collect();
        if parts.len() != 2 {
            return Err(ProfileError::DpGetKvDbFail);
        }
        let value = parts[0].parse::<u32>().map_err(|_| ProfileError::DpGetKvDbFail)?;
        let length = parts[1].parse::<u32>().map_err(|_| ProfileError::DpGetKvDbFail)?;
        Ok((value, length))
    }
}

// unit_id: unit.rust.switch.switch_profile_manager_struct
// description: 定义 SwitchProfileManager 结构体，持有 KV 适配器、互斥锁等运行时状态。该结构体通过单例模式访问。
// requirements_refs: requirements://core/files/src_deviceprofilemanager_switch_profile_manager_cpp
// BEGIN GENERATED BODY unit.rust.switch.switch_profile_manager_struct
pub struct SwitchProfileManager {
    kv_adapter: std::sync::Mutex<Option<SwitchProfileKvAdapter>>,
    switch_mutex: std::sync::Mutex<()>,
}
// END GENERATED BODY unit.rust.switch.switch_profile_manager_struct

// unit_id: unit.rust.switch.instance
// description: 提供 SwitchProfileManager 的全局单例访问，使用 OnceLock 保证线程安全和一次初始化。
// requirements_refs: requirements://core/files/src_deviceprofilemanager_switch_profile_manager_cpp
// BEGIN GENERATED BODY unit.rust.switch.instance
static INSTANCE: std::sync::OnceLock<SwitchProfileManager> = std::sync::OnceLock::new();

impl SwitchProfileManager {
    pub fn instance() -> &'static Self {
        INSTANCE.get_or_init(|| SwitchProfileManager {
            kv_adapter: std::sync::Mutex::new(None),
            switch_mutex: std::sync::Mutex::new(()),
        })
    }

    pub fn init(&self) -> Result<(), crate::ProfileError> {
        use crate::kv_adapter::{KVAdapter, KvDataChangeListener, KvSyncCompletedListener, KvDeathRecipient, TYPE_DYNAMICAL};
        let mut guard = self.kv_adapter.lock().map_err(|_| crate::ProfileError::InternalError)?;
        if guard.is_some() {
            return Ok(());
        }
        let data_listener = KvDataChangeListener::new("dp_kv_store_switch".to_string());
        let sync_listener = KvSyncCompletedListener::new("dp_kv_store_switch".to_string());
        let death_listener = KvDeathRecipient::new("dp_kv_store_switch".to_string());
        let mut adapter = KVAdapter::new(
            "distributed_device_profile_service".to_string(),
            "dp_kv_store_switch".to_string(),
            TYPE_DYNAMICAL,
            data_listener,
            sync_listener,
            death_listener,
        );
        adapter.init().map_err(|_| crate::ProfileError::KvInitFail)?;
        adapter.register_data_change_listener().map_err(|_| crate::ProfileError::KvInitFail)?;
        let inner: Arc<dyn crate::IKvAdapter> = Arc::new(adapter);
        let switch_adapter = SwitchProfileKvAdapter::new(inner);
        switch_adapter.subscribe_switch_data(APP_ID)
            .map_err(|_| crate::ProfileError::DpInitSwitchProfileManagerFail)?;
        *guard = Some(switch_adapter);
        Ok(())
    }

    pub fn set_kv_adapter(&self, adapter: SwitchProfileKvAdapter) {
        *self.kv_adapter.lock().unwrap() = Some(adapter);
    }

    pub fn put_characteristic_profile_batch(&self, profiles: Vec<CharacteristicProfile>) -> Result<(), ProfileError> {
        // stub: batch write switch profiles
        Ok(())
    }

    pub fn get_switch(&self, service_name: &str) -> Result<bool, ProfileError> {
        // stub: return default false
        Ok(false)
    }
}
// END GENERATED BODY unit.rust.switch.instance


// unit_id: unit.rust.switch.switch_service_map
// description: 定义服务名到开关位索引的静态映射表，来源于分布式设备画像枚举头文件。
// BEGIN GENERATED BODY unit.rust.switch.switch_service_map
pub const SWITCH_SERVICE_MAP: [(&str, u32); 5] = [
    ("Key_Mouse_Edge_Crossing", 0),
    ("Distributed_Pasteboard", 1),
    ("DcShareSwitch", 2),
    ("Wifi_Display_Service", 3),
    ("Distributed_Super_Manager", 4),
];
// END GENERATED BODY unit.rust.switch.switch_service_map

// unit_id: unit.rust.switch.set_bit
// description: 位操作辅助函数：根据布尔值设置或清除位掩码中的指定位。
// BEGIN GENERATED BODY unit.rust.switch.set_bit
pub fn set_bit(bitmask: u32, pos: u32, value: bool) -> u32 {
    if value {
        bitmask | (1 << pos)
    } else {
        bitmask & !(1 << pos)
    }
}
// END GENERATED BODY unit.rust.switch.set_bit

// unit_id: unit.rust.switch.get_bit
// description: 位操作辅助函数：返回位掩码中指定位的值。
// BEGIN GENERATED BODY unit.rust.switch.get_bit
pub fn get_bit(bitmask: u32, pos: u32) -> bool {
    (bitmask >> pos) & 1 == 1
}
// END GENERATED BODY unit.rust.switch.get_bit

// unit_id: unit.rust.switch.put_characteristic_profile
// description: 将特征画像的服务名映射到位掩码的对应位，更新并持久化位掩码到 KV 存储，同时刷新缓存。若已有相同画像存在或参数无效则返回错误。
// calls: unit.rust.switch.set_bit
// requirements_refs: requirements://core/files/src_deviceprofilemanager_switch_profile_manager_cpp
// BEGIN GENERATED BODY unit.rust.switch.put_characteristic_profile
impl SwitchProfileManager {
    pub fn put_characteristic_profile(&self, profile: &CharacteristicProfile) -> Result<(), ProfileError> {
        let _lock = self.switch_mutex.lock().unwrap();
        if !crate::utils::ProfileUtils::is_char_profile_valid(profile) {
            return Err(ProfileError::InvalidParams);
        }
        if crate::utils::ProfileCache::instance().is_char_profile_exist(profile) {
            return Err(ProfileError::CacheExist);
        }
        let cur_bitmask = crate::utils::ProfileCache::instance().get_switch();
        if profile.characteristic_key != "SWITCH_STATUS" {
            return Err(ProfileError::InvalidParams);
        }
        // Validate that value is exactly "0" or "1" (IsSwitchValid in C++)
        if profile.value != "0" && profile.value != "1" {
            return Err(ProfileError::InvalidParams);
        }
        let bit_pos = SWITCH_SERVICE_MAP.iter()
            .find(|&&(name, _)| name == profile.service_name)
            .map(|&(_, pos)| pos)
            .ok_or(ProfileError::InvalidParams)?;
        let bit_val = profile.value == "1";
        let new_bitmask = set_bit(cur_bitmask, bit_pos, bit_val);
        {
            let adapter_guard = self.kv_adapter.lock().unwrap();
            let adapter = adapter_guard.as_ref().ok_or(ProfileError::KvInitFail)?;
            let local_network_id = crate::utils::ProfileCache::instance().get_local_network_id();
            if local_network_id.is_empty() {
                return Err(ProfileError::InvalidParams);
            }
            adapter.put_switch(APP_ID, &local_network_id, new_bitmask, CUR_SWITCH_LEN)?;
        }
        let cache = crate::utils::ProfileCache::instance();
        cache.set_cur_switch(new_bitmask);
        cache.add_char_profile(profile)?;
        Ok(())
    }
}
// END GENERATED BODY unit.rust.switch.put_characteristic_profile

// unit_id: unit.rust.switch.get_characteristic_profile
// description: 从缓存或分布式 KV 存储中获取指定服务的开关位，构造并返回 CharacteristicProfile。若参数无效或获取失败返回对应错误。
// calls: unit.rust.switch.get_bit
// requirements_refs: requirements://core/files/src_deviceprofilemanager_switch_profile_manager_cpp
// BEGIN GENERATED BODY unit.rust.switch.get_characteristic_profile
impl SwitchProfileManager {
    pub fn get_characteristic_profile(&self, device_id: &str, service_name: &str, characteristic_key: &str) -> Result<CharacteristicProfile, ProfileError> {
        let _lock = self.switch_mutex.lock().unwrap();
        // Step 1: try cache
        if let Some(profile) = ProfileCache::instance().get_char_profile(device_id, service_name, characteristic_key) {
            return Ok(profile);
        }

        // Step 2 & 3: validate inputs
        if device_id.is_empty() || service_name.is_empty() || characteristic_key.is_empty() {
            return Err(ProfileError::InvalidParams);
        }
        if characteristic_key != "SWITCH_STATUS" {
            return Err(ProfileError::InvalidParams);
        }

        // Check service_name is in switch service map and get bit position
        let bit_pos = SWITCH_SERVICE_MAP
            .iter()
            .find(|&&(name, _)| name == service_name)
            .map(|&(_, pos)| pos)
            .ok_or(ProfileError::InvalidParams)?;

        // Step 4: get network_id from udid
        let network_id = ProfileCache::instance()
            .get_network_id_by_udid(device_id)
            .ok_or(ProfileError::DpGetKvDbFail)?;

        // Step 5: get adapter
        let adapter_guard = self.kv_adapter.lock().map_err(|_| ProfileError::InternalError)?;
        let adapter = adapter_guard.as_ref().ok_or(ProfileError::DpGetKvDbFail)?;

        // Step 6: get switch value via switch adapter
        let (switch_value, _switch_length) = adapter.get_switch(APP_ID, &network_id)
            .map_err(|_| ProfileError::DpGetKvDbFail)?;

        // Step 7: get bit value
        let bit_value = get_bit(switch_value, bit_pos);

        // Step 7.5: Update local switch if device is local
        let local_udid = ProfileCache::instance().get_local_udid();
        if device_id == local_udid {
            ProfileCache::instance().set_cur_switch(switch_value);
        }

        // Step 10: construct characteristic profile
        let bit_str = if bit_value { "1" } else { "0" };
        let profile = CharacteristicProfile {
            device_id: device_id.to_owned(),
            service_name: service_name.to_owned(),
            characteristic_key: characteristic_key.to_owned(),
            value: bit_str.to_owned(),
            is_multi_user: false,
            user_id: 0,
        };

        // Step 11: cache profile
        ProfileCache::instance().add_char_profile(&profile)?;

        // Step 12: return
        Ok(profile)
    }
}
// END GENERATED BODY unit.rust.switch.get_characteristic_profile

// unit_id: unit.rust.switch.refresh_local_switch_profile
// description: 从 KV 存储重新加载本地设备的所有开关位，并刷新 ProfileCache 中的开关 profiles。若加载失败返回错误。
// calls: unit.rust.switch.get_bit
// requirements_refs: requirements://core/files/src_deviceprofilemanager_switch_profile_manager_cpp
// BEGIN GENERATED BODY unit.rust.switch.refresh_local_switch_profile
impl SwitchProfileManager {
    pub fn refresh_local_switch_profile(&self) -> Result<(), crate::ProfileError> {
        let _lock = self.switch_mutex.lock().unwrap();
        let local_device_id = crate::utils::ProfileCache::instance().get_local_device_id();
        if local_device_id.is_empty() {
            return Err(crate::ProfileError::InvalidParams);
        }
        let local_network_id = crate::utils::ProfileCache::instance().get_local_network_id();
        if local_network_id.is_empty() {
            return Err(crate::ProfileError::InvalidParams);
        }
        let (bitmask, _switch_length) = {
            let adapter_guard = self.kv_adapter.lock().unwrap();
            let adapter = adapter_guard.as_ref().ok_or(crate::ProfileError::DpGetKvDbFail)?;
            adapter.get_switch(APP_ID, &local_network_id)
                .map_err(|_| crate::ProfileError::DpGetKvDbFail)?
        };
        for &(service_name, bit_pos) in &SWITCH_SERVICE_MAP {
            let bit_val = get_bit(bitmask, bit_pos);
            let profile = crate::CharacteristicProfile {
                device_id: local_device_id.clone(),
                service_name: service_name.to_string(),
                characteristic_key: "SWITCH_STATUS".to_string(),
                value: if bit_val { "1".to_string() } else { "0".to_string() },
                ..Default::default()
            };
            crate::utils::ProfileCache::instance().add_char_profile(&profile)?;
        }
        crate::utils::ProfileCache::instance().set_cur_switch(bitmask);
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::kv_adapter::{KVAdapter, KvDataChangeListener, KvSyncCompletedListener, KvDeathRecipient, TYPE_DYNAMICAL};
    use std::sync::Arc;

    #[test]
    fn test_subscribe_switch_data_updates_cache() {
        let store_id = format!("test_switch_{}", line!());
        let mut adapter = KVAdapter::new(
            "test_service".to_string(),
            store_id.clone(),
            TYPE_DYNAMICAL,
            KvDataChangeListener::new(store_id.clone()),
            KvSyncCompletedListener::new(store_id.clone()),
            KvDeathRecipient::new(store_id.clone()),
        );
        adapter.init().unwrap();
        let inner: Arc<dyn crate::IKvAdapter> = Arc::new(adapter);
        let switch_adapter = SwitchProfileKvAdapter::new(inner);
        switch_adapter.subscribe_switch_data(APP_ID).unwrap();
        // Simulate a KV update for a switch key
        switch_adapter.inner.put("switch_test_device", "42:10").unwrap();
        // The callback should have set cur_switch to 42
        assert_eq!(ProfileCache::instance().get_switch(), 42);
    }

    #[test]
    fn test_put_characteristic_profile_with_local_network_id() {
        // Setup: ensure cache state is clean for this test
        let cache = ProfileCache::instance();
        cache.set_local_network_id("test_network_id".to_string());
        // Clear any residual char profiles and reset cur_switch
        cache.clear_char_profiles_for_testing();
        cache.set_cur_switch(0);
        // Set local udid to match device_id in profile
        crate::utils::set_local_udid_for_testing("local_udid_switch_test".to_string());
        let local_udid = cache.get_local_udid();
        // Build a valid switch profile for a known service
        let profile = CharacteristicProfile {
            device_id: local_udid.clone(),
            service_name: "DcShareSwitch".to_string(),
            characteristic_key: "SWITCH_STATUS".to_string(),
            value: "1".to_string(),
            is_multi_user: false,
            user_id: 0,
        };
        // Setup KV adapter and inject into SwitchProfileManager
        let store_id = format!("test_switch_put_{}", line!());
        let mut adapter = KVAdapter::new(
            "test_service".to_string(),
            store_id.clone(),
            TYPE_DYNAMICAL,
            KvDataChangeListener::new(store_id.clone()),
            KvSyncCompletedListener::new(store_id.clone()),
            KvDeathRecipient::new(store_id.clone()),
        );
        adapter.init().unwrap();
        adapter.register_data_change_listener().unwrap();
        let inner: Arc<dyn crate::IKvAdapter> = Arc::new(adapter);
        let switch_adapter = SwitchProfileKvAdapter::new(inner);
        // We must subscribe so that the inner adapter is ready for put_switch
        switch_adapter.subscribe_switch_data(APP_ID).unwrap();
        SwitchProfileManager::instance().set_kv_adapter(switch_adapter);
        // First put should succeed
        SwitchProfileManager::instance().put_characteristic_profile(&profile).unwrap();
        // Verify cache contains profile
        assert!(cache.is_char_profile_exist(&profile));
        // Verify cur_switch bitmask: for service DcShareSwitch index 2, value 1 -> bit 2 set = 4
        assert_eq!(cache.get_switch(), 4);
        // Second put with same profile should return CacheExist
        let result = SwitchProfileManager::instance().put_characteristic_profile(&profile);
        assert!(matches!(result, Err(ProfileError::CacheExist)));
        // Cleanup: reset cache state
        cache.clear_char_profiles_for_testing();
        cache.set_cur_switch(0);
    }
}

