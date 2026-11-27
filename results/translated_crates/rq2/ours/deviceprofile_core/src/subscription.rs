pub use crate::*;

// 维护订阅者映射和分发策略，处理画像变更通知的解析和远程回调调用，支持信任设备事件通知。

use crate::ProfileError;
use crate::DeviceProfile;
use crate::ServiceProfile;
use crate::CharacteristicProfile;
use crate::utils::ProfileUtils;
use crate::IPinCodeCallback;
use crate::PermissionManager;
use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::OnceLock;
use std::sync::Arc;
use std::collections::HashSet;

static PIN_CODE_CALLBACKS: OnceLock<Mutex<HashMap<(String, i32), Vec<Arc<dyn IPinCodeCallback>>>>> = OnceLock::new();

fn get_pin_code_callbacks() -> &'static Mutex<HashMap<(String, i32), Vec<Arc<dyn IPinCodeCallback>>>> {
    PIN_CODE_CALLBACKS.get_or_init(|| Mutex::new(HashMap::new()))
}


// unit_id: unit.rust.subscription.subscribe_info
// description: 定义订阅信息结构体，包含监听器代理、订阅键和关注的变更类型集合。实现 Hash 和 Eq，用于在 HashSet 中去重，基于监听器指针和订阅键组合。
// BEGIN GENERATED BODY unit.rust.subscription.subscribe_info
pub struct SubscribeInfo {
    pub listener: std::sync::Arc<dyn crate::IProfileChangeListener>,
    pub subscribe_key: String,
    pub change_types: std::collections::HashSet<crate::ProfileChangeType>,
}

impl Clone for SubscribeInfo {
    fn clone(&self) -> Self {
        SubscribeInfo {
            listener: std::sync::Arc::clone(&self.listener),
            subscribe_key: self.subscribe_key.clone(),
            change_types: self.change_types.clone(),
        }
    }
}

impl std::hash::Hash for SubscribeInfo {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        std::sync::Arc::as_ptr(&self.listener).hash(state);
        self.subscribe_key.hash(state);
    }
}

impl PartialEq for SubscribeInfo {
    fn eq(&self, other: &Self) -> bool {
        std::sync::Arc::ptr_eq(&self.listener, &other.listener) && self.subscribe_key == other.subscribe_key
    }
}

impl Eq for SubscribeInfo {}
// END GENERATED BODY unit.rust.subscription.subscribe_info

// unit_id: unit.rust.subscription.subscribe_profile_manager
// description: 定义订阅管理器单例结构体，包含 dispatch_map 和 subscribe_info_map 字段，以及相关类型别名 NotifyFunc。
// BEGIN GENERATED BODY unit.rust.subscription.subscribe_profile_manager
pub struct SubscribeProfileManager {
    dispatch_map: std::sync::RwLock<Option<HashMap<i32, fn(&SubscribeProfileManager, &str, &str) -> Result<(), ProfileError>>>>,
    subscribe_info_map: std::sync::Mutex<std::collections::HashMap<String, std::collections::HashSet<crate::subscription::SubscribeInfo>>>,
}
// END GENERATED BODY unit.rust.subscription.subscribe_profile_manager

// unit_id: unit.rust.subscription.init
// description: 提供单例获取 instance()，初始化 init() 构建 (ProfileType, ChangeType) 到通知函数的 dispatch_map，以及 uninit() 清理。
// requirements_refs: requirements://core/files/src_subscribeprofilemanager_subscribe_profile_manager_cpp, requirements://core/files/include_subscribeprofilemanager_subscribe_profile_manager_h
// BEGIN GENERATED BODY unit.rust.subscription.init
static SUBSCRIBE_MANAGER_INSTANCE: std::sync::OnceLock<SubscribeProfileManager> = std::sync::OnceLock::new();

impl SubscribeProfileManager {
    pub fn instance() -> &'static SubscribeProfileManager {
        SUBSCRIBE_MANAGER_INSTANCE.get_or_init(|| SubscribeProfileManager {
            dispatch_map: std::sync::RwLock::new(None),
            subscribe_info_map: std::sync::Mutex::new(std::collections::HashMap::new()),
        })
    }

    pub fn init(&self) -> Result<(), crate::ProfileError> {
        let mut dispatch = self.dispatch_map.write().map_err(|_| crate::ProfileError::InternalError)?;
        if dispatch.is_some() {
            return Ok(());
        }

        let mut map: std::collections::HashMap<i32, fn(&SubscribeProfileManager, &str, &str) -> Result<(), ProfileError>> = std::collections::HashMap::with_capacity(9);

        // DeviceProfile
        map.insert(
            (crate::ProfileType::DeviceProfile as i32).wrapping_mul(crate::ChangeType::Add as i32),
            SubscribeProfileManager::notify_device_profile_add,
        );
        map.insert(
            (crate::ProfileType::DeviceProfile as i32).wrapping_mul(crate::ChangeType::Update as i32),
            SubscribeProfileManager::notify_device_profile_update,
        );
        map.insert(
            (crate::ProfileType::DeviceProfile as i32).wrapping_mul(crate::ChangeType::Delete as i32),
            SubscribeProfileManager::notify_device_profile_delete,
        );

        // ServiceProfile
        map.insert(
            (crate::ProfileType::ServiceProfile as i32).wrapping_mul(crate::ChangeType::Add as i32),
            SubscribeProfileManager::notify_service_profile_add,
        );
        map.insert(
            (crate::ProfileType::ServiceProfile as i32).wrapping_mul(crate::ChangeType::Update as i32),
            SubscribeProfileManager::notify_service_profile_update,
        );
        map.insert(
            (crate::ProfileType::ServiceProfile as i32).wrapping_mul(crate::ChangeType::Delete as i32),
            SubscribeProfileManager::notify_service_profile_delete,
        );

        // CharProfile
        map.insert(
            (crate::ProfileType::CharacteristicProfile as i32).wrapping_mul(crate::ChangeType::Add as i32),
            SubscribeProfileManager::notify_char_profile_add,
        );
        map.insert(
            (crate::ProfileType::CharacteristicProfile as i32).wrapping_mul(crate::ChangeType::Update as i32),
            SubscribeProfileManager::notify_char_profile_update,
        );
        map.insert(
            (crate::ProfileType::CharacteristicProfile as i32).wrapping_mul(crate::ChangeType::Delete as i32),
            SubscribeProfileManager::notify_char_profile_delete,
        );

        if map.len() != 9 {
            return Err(crate::ProfileError::InternalError);
        }

        *dispatch = Some(map);
        Ok(())
    }

    pub fn uninit(&self) {
        if let Ok(mut dispatch) = self.dispatch_map.write() {
            *dispatch = None;
        }
        if let Ok(mut sub_map) = self.subscribe_info_map.lock() {
            sub_map.clear();
        }
        if let Ok(mut pin_map) = get_pin_code_callbacks().lock() {
            pin_map.clear();
        }
    }
}
// END GENERATED BODY unit.rust.subscription.init

// unit_id: unit.rust.subscription.manage
// description: 实现订阅和退订管理，包括 subscribe_device_profile（单条/批量）和 unsubscribe_device_profile，强制 MAX_LISTENER_SIZE 限制和去重，并提供 get_subscribers_cloned 辅助方法供通知单元使用。
// requirements_refs: requirements://core/files/src_subscribeprofilemanager_subscribe_profile_manager_cpp, requirements://core/files/include_subscribeprofilemanager_subscribe_profile_manager_h
// BEGIN GENERATED BODY unit.rust.subscription.manage
impl SubscribeProfileManager {
    const MAX_LISTENER_SIZE: usize = 100;

    pub fn subscribe_device_profile(&self, info: &SubscribeInfo) -> Result<(), ProfileError> {
        let mut map = self.subscribe_info_map.lock().unwrap();
        if map.len() > Self::MAX_LISTENER_SIZE {
            return Err(ProfileError::ExceedMaxSize);
        }
        let key = info.subscribe_key.clone();
        if let Some(set) = map.get(&key) {
            if set.len() > Self::MAX_LISTENER_SIZE {
                return Err(ProfileError::ExceedMaxSize);
            }
        }
        let set = map.entry(key).or_insert_with(HashSet::new);
        set.remove(info);
        set.insert(info.clone());
        Ok(())
    }

    pub fn subscribe_device_profile_batch(&self, infos: &HashMap<String, SubscribeInfo>) -> Result<(), ProfileError> {
        for info in infos.values() {
            let _ = self.subscribe_device_profile(info);
        }
        Ok(())
    }

    pub fn unsubscribe_device_profile(&self, info: &SubscribeInfo) -> Result<(), ProfileError> {
        let mut map = self.subscribe_info_map.lock().unwrap();
        let should_remove_key = if let Some(set) = map.get_mut(&info.subscribe_key) {
            set.remove(info);
            set.is_empty()
        } else {
            false
        };
        if should_remove_key {
            map.remove(&info.subscribe_key);
        }
        Ok(())
    }

    pub fn get_subscribers_cloned(&self, key: &str) -> Vec<SubscribeInfo> {
        let map = self.subscribe_info_map.lock().unwrap();
        if let Some(set) = map.get(key) {
            set.iter().cloned().collect()
        } else {
            Vec::new()
        }
    }
}
// END GENERATED BODY unit.rust.subscription.manage

// unit_id: unit.rust.subscription.notify
// description: 实现 notify_profile_change 分发方法，以及 9 个静态私有通知函数，完成画像键值解析、订阅者过滤和 IProfileChangeListener 远程回调调用。
// calls: unit.rust.subscription.manage
// requirements_refs: requirements://core/files/src_subscribeprofilemanager_subscribe_profile_manager_cpp, requirements://core/files/include_subscribeprofilemanager_subscribe_profile_manager_h
// BEGIN GENERATED BODY unit.rust.subscription.notify
impl SubscribeProfileManager {
    pub fn notify_profile_change(&self, profile_type: crate::ProfileType, change_type: crate::ChangeType, db_key: &str, db_value: &str) -> Result<(), crate::ProfileError> {
        let code = (profile_type as i32).wrapping_mul(change_type as i32);
        crate::radar::report_notify_profile_change(code);
        let dispatch_guard = self.dispatch_map.read().map_err(|_| crate::ProfileError::InternalError)?;
        let dispatch_map = dispatch_guard.as_ref().ok_or(crate::ProfileError::InternalError)?;
        let notify_fn = dispatch_map.get(&code).ok_or(crate::ProfileError::InvalidParams)?;
        notify_fn(self, db_key, db_value)
    }

    fn notify_device_profile_add(&self, db_key: &str, db_value: &str) -> Result<(), crate::ProfileError> {
        let mut entries = HashMap::new();
        entries.insert(db_key.to_string(), db_value.to_string());
        let mut device_profile = crate::utils::ProfileUtils::entries_to_device_profile(&entries);
        device_profile.device_id = crate::utils::ProfileUtils::get_device_id_by_db_key(db_key)?;
        let user_id = crate::utils::ProfileUtils::get_user_id_from_db_key(db_key).unwrap_or(crate::DEFAULT_USER_ID);
        device_profile.user_id = user_id;
        device_profile.is_multi_user = user_id != crate::DEFAULT_USER_ID;
        let subscribe_key = crate::utils::ProfileUtils::db_key_to_subscribe_key(db_key)?;
        let subscribers = Self::instance().get_subscribers_cloned(&subscribe_key);
        if subscribers.is_empty() {
            return Ok(());
        }
        for sub in &subscribers {
            let listener = &sub.listener;
            if sub.change_types.contains(&crate::ProfileChangeType::DeviceProfileAdd) {
                listener.on_device_profile_add(&device_profile);
            }
        }
        Ok(())
    }

    fn notify_device_profile_update(&self, db_key: &str, db_value: &str) -> Result<(), crate::ProfileError> {
        let mut entries = HashMap::new();
        entries.insert(db_key.to_string(), db_value.to_string());
        let device_id = crate::utils::ProfileUtils::get_device_id_by_db_key(db_key)?;
        let mut new_device_profile = crate::utils::ProfileUtils::entries_to_device_profile(&entries);
        new_device_profile.device_id = crate::utils::ProfileUtils::get_device_id_by_db_key(db_key)?;
        let user_id = crate::utils::ProfileUtils::get_user_id_from_db_key(db_key).unwrap_or(crate::DEFAULT_USER_ID);
        new_device_profile.user_id = user_id;
        new_device_profile.is_multi_user = user_id != crate::DEFAULT_USER_ID;
        let subscribe_key = crate::utils::ProfileUtils::db_key_to_subscribe_key(db_key)?;
        let subscribers = Self::instance().get_subscribers_cloned(&subscribe_key);
        if subscribers.is_empty() {
            return Ok(());
        }
        let old_device_profile = crate::utils::ProfileCache::instance().get_device_profile(&device_id);
        for sub in &subscribers {
            let listener = &sub.listener;
            if sub.change_types.contains(&crate::ProfileChangeType::DeviceProfileUpdate) {
                if let Some(ref old) = old_device_profile {
                    listener.on_device_profile_update(old, &new_device_profile);
                } else {
                    listener.on_device_profile_add(&new_device_profile);
                }
            }
        }
        Ok(())
    }

    fn notify_device_profile_delete(&self, db_key: &str, db_value: &str) -> Result<(), crate::ProfileError> {
        let mut entries = HashMap::new();
        entries.insert(db_key.to_string(), db_value.to_string());
        let mut device_profile = crate::utils::ProfileUtils::entries_to_device_profile(&entries);
        device_profile.device_id = crate::utils::ProfileUtils::get_device_id_by_db_key(db_key)?;
        let user_id = crate::utils::ProfileUtils::get_user_id_from_db_key(db_key).unwrap_or(crate::DEFAULT_USER_ID);
        device_profile.user_id = user_id;
        device_profile.is_multi_user = user_id != crate::DEFAULT_USER_ID;
        let subscribe_key = crate::utils::ProfileUtils::db_key_to_subscribe_key(db_key)?;
        let subscribers = Self::instance().get_subscribers_cloned(&subscribe_key);
        if subscribers.is_empty() {
            return Ok(());
        }
        for sub in &subscribers {
            let listener = &sub.listener;
            if sub.change_types.contains(&crate::ProfileChangeType::DeviceProfileDelete) {
                listener.on_device_profile_delete(&device_profile);
            }
        }
        Ok(())
    }

    fn notify_service_profile_add(&self, db_key: &str, db_value: &str) -> Result<(), crate::ProfileError> {
        let mut entries = HashMap::new();
        entries.insert(db_key.to_string(), db_value.to_string());
        let service_profile = crate::utils::ProfileUtils::entries_to_service_profile(&entries)?;
        let subscribe_key = crate::utils::ProfileUtils::db_key_to_subscribe_key(db_key)?;
        let subscribers = Self::instance().get_subscribers_cloned(&subscribe_key);
        if subscribers.is_empty() {
            return Ok(());
        }
        for sub in &subscribers {
            let listener = &sub.listener;
            if sub.change_types.contains(&crate::ProfileChangeType::ServiceProfileAdd) {
                listener.on_service_profile_add(&service_profile);
            }
        }
        Ok(())
    }

    fn notify_service_profile_update(&self, db_key: &str, db_value: &str) -> Result<(), crate::ProfileError> {
        let mut entries = HashMap::new();
        entries.insert(db_key.to_string(), db_value.to_string());
        let service_name = crate::utils::ProfileUtils::get_service_name_from_db_key(db_key)?;
        let new_service_profile = crate::utils::ProfileUtils::entries_to_service_profile(&entries)?;
        let subscribe_key = crate::utils::ProfileUtils::db_key_to_subscribe_key(db_key)?;
        let subscribers = Self::instance().get_subscribers_cloned(&subscribe_key);
        if subscribers.is_empty() {
            return Ok(());
        }
        let old_service_profile = crate::utils::ProfileCache::instance().get_service_profile(&service_name);
        for sub in &subscribers {
            let listener = &sub.listener;
            if sub.change_types.contains(&crate::ProfileChangeType::ServiceProfileUpdate) {
                if let Some(ref old) = old_service_profile {
                    listener.on_service_profile_update(old, &new_service_profile);
                } else {
                    listener.on_service_profile_add(&new_service_profile);
                }
            }
        }
        Ok(())
    }

    fn notify_service_profile_delete(&self, db_key: &str, db_value: &str) -> Result<(), crate::ProfileError> {
        let mut entries = HashMap::new();
        entries.insert(db_key.to_string(), db_value.to_string());
        let service_profile = crate::utils::ProfileUtils::entries_to_service_profile(&entries)?;
        let subscribe_key = crate::utils::ProfileUtils::db_key_to_subscribe_key(db_key)?;
        let subscribers = Self::instance().get_subscribers_cloned(&subscribe_key);
        if subscribers.is_empty() {
            return Ok(());
        }
        for sub in &subscribers {
            let listener = &sub.listener;
            if sub.change_types.contains(&crate::ProfileChangeType::ServiceProfileDelete) {
                listener.on_service_profile_delete(&service_profile);
            }
        }
        Ok(())
    }

    fn notify_char_profile_add(&self, db_key: &str, db_value: &str) -> Result<(), crate::ProfileError> {
        let mut entries = HashMap::new();
        entries.insert(db_key.to_string(), db_value.to_string());
        let char_key = crate::utils::ProfileUtils::get_char_key_from_db_key(db_key)?;
        let is_switch = char_key == "SWITCH_STATUS";
        let user_id = if is_switch {
            0
        } else {
            crate::utils::ProfileUtils::get_user_id_from_db_key(db_key).unwrap_or(0)
        };
        let is_multi_user = !is_switch && (user_id != 0);
        let char_profile = crate::utils::ProfileUtils::entries_to_char_profile(&entries, &char_key, user_id, is_multi_user)?;
        let subscribe_key = crate::utils::ProfileUtils::db_key_to_subscribe_key(db_key)?;
        let subscribers = Self::instance().get_subscribers_cloned(&subscribe_key);
        if subscribers.is_empty() {
            return Ok(());
        }
        for sub in &subscribers {
            let listener = &sub.listener;
            if sub.change_types.contains(&crate::ProfileChangeType::CharacteristicProfileAdd) {
                listener.on_char_profile_add(&char_profile);
            }
        }
        Ok(())
    }

    fn notify_char_profile_update(&self, db_key: &str, db_value: &str) -> Result<(), crate::ProfileError> {
        let mut entries = HashMap::new();
        entries.insert(db_key.to_string(), db_value.to_string());
        let char_key = crate::utils::ProfileUtils::get_char_key_from_db_key(db_key)?;
        let is_switch = char_key == "SWITCH_STATUS";
        let user_id = if is_switch {
            0
        } else {
            crate::utils::ProfileUtils::get_user_id_from_db_key(db_key).unwrap_or(0)
        };
        let is_multi_user = !is_switch && (user_id != 0);
        let new_char_profile = crate::utils::ProfileUtils::entries_to_char_profile(&entries, &char_key, user_id, is_multi_user)?;
        let subscribe_key = crate::utils::ProfileUtils::db_key_to_subscribe_key(db_key)?;
        let subscribers = Self::instance().get_subscribers_cloned(&subscribe_key);
        if subscribers.is_empty() {
            return Ok(());
        }
        let device_id = crate::utils::ProfileUtils::get_device_id_by_db_key(db_key)?;
        let service_name = crate::utils::ProfileUtils::get_service_name_from_db_key(db_key)?;
        let old_char_profile = crate::utils::ProfileCache::instance().get_char_profile(&device_id, &service_name, &char_key);
        for sub in &subscribers {
            let listener = &sub.listener;
            if sub.change_types.contains(&crate::ProfileChangeType::CharacteristicProfileUpdate) {
                if let Some(ref old) = old_char_profile {
                    listener.on_char_profile_update(old, &new_char_profile);
                } else {
                    listener.on_char_profile_add(&new_char_profile);
                }
            }
        }
        Ok(())
    }

    fn notify_char_profile_delete(&self, db_key: &str, db_value: &str) -> Result<(), crate::ProfileError> {
        let mut entries = HashMap::new();
        entries.insert(db_key.to_string(), db_value.to_string());
        let char_key = crate::utils::ProfileUtils::get_char_key_from_db_key(db_key)?;
        let is_switch = char_key == "SWITCH_STATUS";
        let user_id = if is_switch {
            0
        } else {
            crate::utils::ProfileUtils::get_user_id_from_db_key(db_key).unwrap_or(0)
        };
        let is_multi_user = !is_switch && (user_id != 0);
        let char_profile = crate::utils::ProfileUtils::entries_to_char_profile(&entries, &char_key, user_id, is_multi_user)?;
        let subscribe_key = crate::utils::ProfileUtils::db_key_to_subscribe_key(db_key)?;
        let subscribers = Self::instance().get_subscribers_cloned(&subscribe_key);
        if subscribers.is_empty() {
            return Ok(());
        }
        for sub in &subscribers {
            let listener = &sub.listener;
            if sub.change_types.contains(&crate::ProfileChangeType::CharacteristicProfileDelete) {
                listener.on_char_profile_delete(&char_profile);
            }
        }
        Ok(())
    }
}
// END GENERATED BODY unit.rust.subscription.notify

// unit_id: unit.rust.subscription.trust
// description: 实现信任设备画像事件的通知方法，使用固定订阅键获取订阅者，依事件类型调用 IProfileChangeListener 的对应回调。
// calls: unit.rust.subscription.manage
// requirements_refs: requirements://core/files/src_subscribeprofilemanager_subscribe_profile_manager_cpp, requirements://core/files/include_subscribeprofilemanager_subscribe_profile_manager_h
// BEGIN GENERATED BODY unit.rust.subscription.trust
impl SubscribeProfileManager {
    const TRUST_DEVICE_PROFILE_KEY: &str = "trust_device_profile";

    pub fn notify_trust_device_profile_active(&self, profile: &crate::TrustDeviceProfile) -> Result<(), crate::ProfileError> {
        let subscribers = Self::instance().get_subscribers_cloned(Self::TRUST_DEVICE_PROFILE_KEY);
        if subscribers.is_empty() {
            return Ok(());
        }
        for subscriber in subscribers {
            let listener = &subscriber.listener;
            if subscriber.change_types.contains(&crate::ProfileChangeType::TrustDeviceProfileActive) {
                if let Err(e) = listener.on_trust_device_profile_active(profile) {
                    eprintln!("NotifyTrustDeviceProfileActive failed: {:?}", e);
                }
            }
        }
        Ok(())
    }

    pub fn notify_trust_device_profile_inactive(&self, profile: &crate::TrustDeviceProfile) -> Result<(), crate::ProfileError> {
        let subscribers = Self::instance().get_subscribers_cloned(Self::TRUST_DEVICE_PROFILE_KEY);
        if subscribers.is_empty() {
            return Ok(());
        }
        for subscriber in subscribers {
            let listener = &subscriber.listener;
            if subscriber.change_types.contains(&crate::ProfileChangeType::TrustDeviceProfileInactive) {
                if let Err(e) = listener.on_trust_device_profile_inactive(profile) {
                    eprintln!("NotifyTrustDeviceProfileInactive failed: {:?}", e);
                }
            }
        }
        Ok(())
    }

    pub fn notify_trust_device_profile_add(&self, profile: &crate::TrustDeviceProfile) -> Result<(), crate::ProfileError> {
        let subscribers = Self::instance().get_subscribers_cloned(Self::TRUST_DEVICE_PROFILE_KEY);
        if subscribers.is_empty() {
            return Ok(());
        }
        for subscriber in subscribers {
            let listener = &subscriber.listener;
            if subscriber.change_types.contains(&crate::ProfileChangeType::TrustDeviceProfileAdd) {
                if let Err(e) = listener.on_trust_device_profile_add(profile) {
                    eprintln!("NotifyTrustDeviceProfileAdd failed: {:?}", e);
                }
            }
        }
        Ok(())
    }

    pub fn notify_trust_device_profile_update(&self, old_profile: &crate::TrustDeviceProfile, new_profile: &crate::TrustDeviceProfile) -> Result<(), crate::ProfileError> {
        let subscribers = Self::instance().get_subscribers_cloned(Self::TRUST_DEVICE_PROFILE_KEY);
        if subscribers.is_empty() {
            return Ok(());
        }
        for subscriber in subscribers {
            let listener = &subscriber.listener;
            if subscriber.change_types.contains(&crate::ProfileChangeType::TrustDeviceProfileUpdate) {
                if let Err(e) = listener.on_trust_device_profile_update(old_profile, new_profile) {
                    eprintln!("NotifyTrustDeviceProfileUpdate failed: {:?}", e);
                }
            }
        }
        Ok(())
    }

    pub fn notify_trust_device_profile_delete(&self, profile: &crate::TrustDeviceProfile) -> Result<(), crate::ProfileError> {
        let subscribers = Self::instance().get_subscribers_cloned(Self::TRUST_DEVICE_PROFILE_KEY);
        if subscribers.is_empty() {
            return Ok(());
        }
        for subscriber in subscribers {
            let listener = &subscriber.listener;
            if subscriber.change_types.contains(&crate::ProfileChangeType::TrustDeviceProfileDelete) {
                if let Err(e) = listener.on_trust_device_profile_delete(profile) {
                    eprintln!("NotifyTrustDeviceProfileDelete failed: {:?}", e);
                }
            }
        }
        Ok(())
    }

    pub fn notify_trust_device_add(&self, profile: &crate::TrustDeviceProfile) -> Result<(), crate::ProfileError> {
        self.notify_trust_device_profile_add(profile)
    }

    pub fn subscribe_pin_code_invalid(&self, bundle_name: &str, pin_exchange_type: i32, callback: Arc<dyn IPinCodeCallback>) -> Result<(), ProfileError> {
        let mut map = get_pin_code_callbacks().lock().map_err(|_| ProfileError::InternalError)?;
        let key = (bundle_name.to_string(), pin_exchange_type);
        map.entry(key).or_default().push(callback);
        Ok(())
    }

    pub fn unsubscribe_pin_code_invalid(&self, bundle_name: &str, pin_exchange_type: i32) -> Result<(), ProfileError> {
        let mut map = get_pin_code_callbacks().lock().map_err(|_| ProfileError::InternalError)?;
        let key = (bundle_name.to_string(), pin_exchange_type);
        map.remove(&key);
        Ok(())
    }

    pub fn notify_pin_code_invalid(&self, bundle_name: &str, pin_exchange_type: i32) {
        if let Ok(map) = get_pin_code_callbacks().lock() {
            let key = (bundle_name.to_string(), pin_exchange_type);
            if let Some(callbacks) = map.get(&key) {
                for cb in callbacks {
                    cb.on_pin_code_invalid(bundle_name, pin_exchange_type);
                }
            }
        }
    }
}
// END GENERATED BODY unit.rust.subscription.trust
