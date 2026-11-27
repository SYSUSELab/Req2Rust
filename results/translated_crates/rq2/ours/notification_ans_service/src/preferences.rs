pub use crate::*;

// 管理通知偏好设置、槽位 CRUD、bundle 属性以及持久化。

use crate::config::NotificationConfigParse;
use std::collections::HashSet;
use std::time::{SystemTime, UNIX_EPOCH};

const MAX_SLOTS_PER_BUNDLE: usize = 100;

#[derive(Clone)] pub struct PreferencesInfo {
    pub(crate) bundles: std::collections::HashMap<String, BundleInfo>,
    pub(crate) silent_reminder_enabled: bool,
    pub(crate) distributed_enabled_global: bool,
    pub(crate) smart_reminder_enabled_map: std::collections::HashMap<String, bool>,
    pub(crate) distributed_enabled_device_map: std::collections::HashMap<String, SwitchState>,
    pub(crate) slot_distributed_enabled_map: std::collections::HashMap<(crate::SlotType, String), bool>,
    pub(crate) do_not_disturb_dates: std::collections::HashMap<i32, crate::NotificationDoNotDisturbDate>,
    pub(crate) dnd_last_modified: u64,
    pub(crate) agent_relationships: std::collections::HashMap<String, HashSet<String>>,
    pub(crate) additional_configs: std::collections::HashMap<String, String>,
    pub(crate) profiles: std::collections::HashMap<i32, Vec<crate::NotificationDoNotDisturbProfile>>,
    pub(crate) clone_bundles: Vec<crate::clone_bundle_service::NotificationCloneBundleInfo>,
    pub(crate) clone_profiles: Vec<crate::NotificationDoNotDisturbProfile>,
    pub(crate) subscriber_exist_flags: std::collections::HashMap<String, bool>,
    pub(crate) distributed_enabled_user_map: std::collections::HashMap<i32, std::collections::HashMap<String, std::collections::HashMap<String, bool>>>,
    pub(crate) default_distributed_enabled_user_map: std::collections::HashMap<i32, std::collections::HashMap<String, bool>>,
}

#[derive(Clone)]
pub struct BundleInfo {
    pub(crate) bundle_name: String,
    pub(crate) uid: i32,
    pub(crate) user_id: i32,
    pub(crate) slots: std::collections::HashMap<crate::SlotType, crate::NotificationSlot>,
    pub(crate) is_enabled_notification: SwitchState,
    pub(crate) show_badge: bool,
    pub(crate) importance: i32,
    pub(crate) total_badge_nums: i32,
    pub(crate) has_popped_dialog: bool,
    pub(crate) silent_reminder_enabled: bool,
    pub(crate) slot_flags: u32,
}

#[derive(Clone, PartialEq, Eq, Copy)] pub enum SwitchState {
    SystemDefaultOff,
    SystemDefaultOn,
    UserModifiedOff,
    UserModifiedOn,
}

impl SwitchState {
    pub fn to_i32(&self) -> i32 {
        match self {
            SwitchState::SystemDefaultOff => 0,
            SwitchState::SystemDefaultOn => 1,
            SwitchState::UserModifiedOff => 2,
            SwitchState::UserModifiedOn => 3,
        }
    }
}

impl Default for PreferencesInfo {
    fn default() -> Self {
        PreferencesInfo {
            bundles: std::collections::HashMap::new(),
            silent_reminder_enabled: false,
            distributed_enabled_global: false,
            smart_reminder_enabled_map: std::collections::HashMap::new(),
            distributed_enabled_device_map: std::collections::HashMap::new(),
            slot_distributed_enabled_map: std::collections::HashMap::new(),
            do_not_disturb_dates: std::collections::HashMap::new(),
            dnd_last_modified: 0,
            agent_relationships: std::collections::HashMap::new(),
            additional_configs: std::collections::HashMap::new(),
            profiles: std::collections::HashMap::new(),
            clone_bundles: Vec::new(),
            clone_profiles: Vec::new(),
            subscriber_exist_flags: std::collections::HashMap::new(),
            distributed_enabled_user_map: std::collections::HashMap::new(),
            default_distributed_enabled_user_map: std::collections::HashMap::new(),
        }
    }
}

impl Default for BundleInfo {
    fn default() -> Self {
        BundleInfo {
            bundle_name: String::new(),
            uid: 0,
            user_id: 0,
            slots: std::collections::HashMap::new(),
            is_enabled_notification: SwitchState::SystemDefaultOff,
            show_badge: false,
            importance: 0,
            total_badge_nums: 0,
            has_popped_dialog: false,
            silent_reminder_enabled: false,
            slot_flags: crate::DEFAULT_SLOT_FLAGS,
        }
    }
}
// END GENERATED BODY unit.rust.preferences.preferences_info

// unit_id: unit.rust.preferences.database_trait
// description: 持久化数据库抽象，提供加载、保存和清除所有偏好数据的方法，用于解耦 NotificationPreferences 与具体存储后端。
// BEGIN GENERATED BODY unit.rust.preferences.database_trait
pub trait PreferencesDatabase: Send + Sync {
    fn load(&self) -> Result<PreferencesInfo, ErrCode>;
    fn save(&self, info: &PreferencesInfo) -> Result<(), ErrCode>;
    fn clear_all(&self) -> Result<(), ErrCode>;
    fn is_agent_relationship(&self, _agent: &str, _source: &str) -> Result<bool, ErrCode> { Ok(false) }
    fn remove_notifications_for_bundle(&self, _bundle_name: &str, _uid: i32) -> Result<(), ErrCode> { Ok(()) }
    fn remove_notification_enable_for_user(&self, _user_id: i32) -> Result<(), ErrCode> { Ok(()) }
    fn drop_user_table(&self, _user_id: i32) -> Result<(), ErrCode> { Ok(()) }
    fn remove_notifications_for_user(&self, _user_id: i32) -> Result<(), ErrCode> { Ok(()) }
    fn get_additional_config(&self, _key: &str) -> Option<String> { None }
}
// END GENERATED BODY unit.rust.preferences.database_trait

// unit_id: unit.rust.preferences.notification_preferences_struct
// description: 通知偏好管理核心结构体，持有内存缓存和数据库句柄。所有操作通过其方法进行，内部使用互斥锁保护并发访问。对应 must_materialize_owned_symbols。
// BEGIN GENERATED BODY unit.rust.preferences.notification_preferences_struct
pub struct NotificationPreferences {
    cache: std::sync::Mutex<PreferencesInfo>,
    db: Box<dyn PreferencesDatabase + Send + Sync>,
}
// END GENERATED BODY unit.rust.preferences.notification_preferences_struct

// unit_id: unit.rust.preferences.persistence_impl
// description: 实现原子持久化内部逻辑，对应 unit outline persistence。提供构造函数、状态更新保护方法 mutate_and_persist、factory reset 实现 clear_in_restore_factory_settings。所有修改操作遵循原子模式：克隆-修改-持久化-替换。
// requirements_refs: requirements://ans/files/include_notification_preferences_database_h, requirements://ans/files/src_notification_preferences_database_cpp
// BEGIN GENERATED BODY unit.rust.preferences.persistence_impl
impl NotificationPreferences {
    pub fn new(db: Box<dyn PreferencesDatabase + Send + Sync>) -> Result<Self, ErrCode> {
        let info = match db.load() {
            Ok(info) => info,
            Err(_) => {
                let default_info = PreferencesInfo::default();
                // Attempt to initialize the database, ignore failure since we proceed with defaults.
                let _ = db.save(&default_info);
                default_info
            }
        };
        Ok(NotificationPreferences {
            cache: std::sync::Mutex::new(info),
            db,
        })
    }

    fn mutate_and_persist<F, R>(&self, f: F) -> Result<R, ErrCode>
    where
        F: FnOnce(&mut PreferencesInfo) -> Result<R, ErrCode>,
    {
        let mut cache = self.cache.lock().map_err(|_| {
            crate::ERR_ANS_PREFERENCES_NOTIFICATION_DB_OPERATION_FAILED
        })?;
        let mut info = cache.clone();
        match f(&mut info) {
            Ok(val) => {
                self.db.save(&info)?;
                *cache = info;
                Ok(val)
            }
            Err(e) => Err(e),
        }
    }

    pub fn clear_in_restore_factory_settings(&self) -> Result<(), ErrCode> {
        let mut cache = self.cache.lock().map_err(|_| {
            crate::ERR_ANS_PREFERENCES_NOTIFICATION_DB_OPERATION_FAILED
        })?;
        self.db.clear_all()?;
        *cache = PreferencesInfo::default();
        Ok(())
    }
}

// END GENERATED BODY unit.rust.preferences.persistence_impl

// unit_id: unit.rust.preferences.slot_management_impl
// description: 实现槽位管理 CRUD 操作，对应 unit.preferences.slots 角色。包括添加、删除、更新、查询槽位，管理槽位标志。严格遵循语义文档 sem.doc.notification_slot_management 的行为：重复添加静默忽略；删除不存在返回错误；更新仅对已存在槽位有效；提供 slot count 查询；默认 slotFlags 等。
// calls: unit.rust.preferences.persistence_impl
// requirements_refs: requirements://ans/files/include_notification_preferences_h, requirements://ans/files/src_notification_preferences_cpp
// BEGIN GENERATED BODY unit.rust.preferences.slot_management_impl
impl NotificationPreferences {
    pub fn add_slot(&self, bundle: &NotificationBundleOption, slot: NotificationSlot) -> Result<(), ErrCode> {
        if bundle.bundle_name.is_empty() {
            return Err(crate::ERR_ANS_INVALID_PARAM);
        }
        self.mutate_and_persist(|info| {
            let bundle_info = self.ensure_bundle_exists(info, &bundle.bundle_name, bundle.uid);
            if bundle_info.slots.contains_key(&slot.slot_type) {
                return Ok(());
            }
            if bundle_info.slots.len() >= MAX_SLOTS_PER_BUNDLE {
                return Err(crate::ERR_ANS_INVALID_PARAM);
            }
            bundle_info.slots.insert(slot.slot_type, slot);
            Ok(())
        })
    }

    pub fn remove_slot(&self, bundle: &NotificationBundleOption, slot_type: SlotType) -> Result<(), ErrCode> {
        self.mutate_and_persist(|info| {
            let bundle_info = info.bundles.get_mut(&bundle.bundle_name)
                .ok_or(crate::ERR_ANS_PREFERENCES_NOTIFICATION_BUNDLE_NOT_EXIST)?;
            bundle_info.slots.remove(&slot_type)
                .ok_or(crate::ERR_ANS_PREFERENCES_NOTIFICATION_SLOT_TYPE_NOT_EXIST)?;
            Ok(())
        })
    }

    pub fn update_slot(&self, bundle: &NotificationBundleOption, slot: NotificationSlot) -> Result<(), ErrCode> {
        self.mutate_and_persist(|info| {
            let bundle_info = info.bundles.get_mut(&bundle.bundle_name)
                .ok_or(crate::ERR_ANS_PREFERENCES_NOTIFICATION_BUNDLE_NOT_EXIST)?;
            if !bundle_info.slots.contains_key(&slot.slot_type) {
                return Err(crate::ERR_ANS_PREFERENCES_NOTIFICATION_SLOT_TYPE_NOT_EXIST);
            }
            bundle_info.slots.insert(slot.slot_type, slot);
            Ok(())
        })
    }

    pub fn get_slot(&self, bundle: &NotificationBundleOption, slot_type: SlotType) -> Result<NotificationSlot, ErrCode> {
        let info = self.cache.lock().unwrap();
        let bundle_info = info.bundles.get(&bundle.bundle_name)
            .ok_or(crate::ERR_ANS_PREFERENCES_NOTIFICATION_BUNDLE_NOT_EXIST)?;
        let slot = bundle_info.slots.get(&slot_type)
            .ok_or(crate::ERR_ANS_PREFERENCES_NOTIFICATION_SLOT_TYPE_NOT_EXIST)?;
        Ok(slot.clone())
    }

    pub fn get_slots_num_for_bundle(&self, bundle: &NotificationBundleOption) -> Result<usize, ErrCode> {
        let info = self.cache.lock().unwrap();
        match info.bundles.get(&bundle.bundle_name) {
            Some(bundle_info) => Ok(bundle_info.slots.len()),
            None => Ok(0),
        }
    }

    pub fn set_slot_flags_for_bundle(&self, bundle: &NotificationBundleOption, flags: u32) -> Result<(), ErrCode> {
        self.mutate_and_persist(|info| {
            let bundle_info = info.bundles.get_mut(&bundle.bundle_name)
                .ok_or(crate::ERR_ANS_PREFERENCES_NOTIFICATION_BUNDLE_NOT_EXIST)?;
            bundle_info.slot_flags = flags;
            for slot in bundle_info.slots.values_mut() {
                let config_mode = crate::config::NotificationConfigParse::reminder_mode_for(&crate::config::NotificationConfigParse::default(), &slot.slot_type);
                slot.reminder_flags = flags & config_mode;
            }
            Ok(())
        })
    }

    pub fn get_slot_flags_for_bundle(&self, bundle: &NotificationBundleOption) -> Result<u32, ErrCode> {
        let info = self.cache.lock().unwrap();
        match info.bundles.get(&bundle.bundle_name) {
            Some(bundle_info) => {
                if bundle_info.silent_reminder_enabled {
                    Ok(crate::SILENT_REMINDER__SLOT_FLAGS)
                } else {
                    Ok(bundle_info.slot_flags)
                }
            },
            None => Ok(crate::DEFAULT_SLOT_FLAGS),
        }
    }

    pub fn set_enabled_for_bundle_slot(&self, bundle: &NotificationBundleOption, slot_type: SlotType, enabled: bool, force_control: bool) -> Result<(), ErrCode> {
        match self.get_slot(bundle, slot_type) {
            Ok(mut slot) => {
                slot.enabled = enabled;
                slot.force_control = force_control;
                slot.authorized = true;
                self.update_slot(bundle, slot.clone())?;
                Ok(())
            }
            Err(_) => {
                let mut new_slot = NotificationSlot::default();
                new_slot.slot_type = slot_type;
                new_slot.enabled = enabled;
                new_slot.force_control = force_control;
                new_slot.authorized = true;
                new_slot.reminder_flags = 0;
                self.add_slot(bundle, new_slot)?;
                Ok(())
            }
        }
    }

    pub fn remove_all_slots(&self, bundle: &NotificationBundleOption) -> Result<(), ErrCode> {
        self.mutate_and_persist(|info| {
            let bundle_info = info.bundles.get_mut(&bundle.bundle_name)
                .ok_or(crate::ERR_ANS_PREFERENCES_NOTIFICATION_BUNDLE_NOT_EXIST)?;
            bundle_info.slots.clear();
            Ok(())
        })
    }
}
// END GENERATED BODY unit.rust.preferences.slot_management_impl

// unit_id: unit.rust.preferences.bundle_property_management_impl
// description: 实现 bundle 属性管理，对应 unit.preferences.bundle_props 角色。提供 show badge、importance、total badge、enabled 状态、dialog popped、agent relationship、additional config 的 get/set。处理 API 兼容性回退创建默认 enable 状态。遵循 sem.doc.notification_bundle_property。
// calls: unit.rust.preferences.persistence_impl
// requirements_refs: requirements://ans/files/include_notification_preferences_h, requirements://ans/files/src_notification_preferences_cpp
// BEGIN GENERATED BODY unit.rust.preferences.bundle_property_management_impl
impl NotificationPreferences {
    fn ensure_bundle_exists<'a>(&self, info: &'a mut PreferencesInfo, bundle_name: &str, uid: i32) -> &'a mut BundleInfo {
        info.bundles.entry(bundle_name.to_string()).or_insert_with(|| {
            let compatible = crate::bundle::check_api_compatibility_fallback(
                &NotificationBundleOption { bundle_name: bundle_name.to_string(), uid, instance_key: String::new() }
            );
            let initial_state = if compatible {
                SwitchState::SystemDefaultOn
            } else {
                SwitchState::SystemDefaultOff
            };
            let user_id = crate::os_account_helper::get_os_account_local_id_from_uid(uid).unwrap_or(0);
            BundleInfo {
                bundle_name: bundle_name.to_string(),
                uid,
                user_id,
                slots: std::collections::HashMap::new(),
                is_enabled_notification: initial_state,
                show_badge: false,
                importance: 0,
                total_badge_nums: 0,
                has_popped_dialog: false,
                silent_reminder_enabled: false,
                slot_flags: crate::DEFAULT_SLOT_FLAGS,
            }
        })
    }

    pub fn set_enabled_for_bundle(&self, bundle: &NotificationBundleOption, state: SwitchState) -> Result<(), ErrCode> {
        if !bundle.is_valid() {
            return Err(ERR_ANS_INVALID_PARAM);
        }
        self.mutate_and_persist(|info| {
            let b = self.ensure_bundle_exists(info, &bundle.bundle_name, bundle.uid);
            b.is_enabled_notification = state;
            Ok(())
        })
    }

    pub fn get_enabled_for_bundle(&self, bundle: &NotificationBundleOption) -> Result<SwitchState, ErrCode> {
        if !bundle.is_valid() {
            return Err(ERR_ANS_INVALID_PARAM);
        }
        let info = self.cache.lock().unwrap();
        match info.bundles.get(&bundle.bundle_name) {
            Some(b) => Ok(b.is_enabled_notification),
            None => Err(ERR_ANS_PREFERENCES_NOTIFICATION_BUNDLE_NOT_EXIST),
        }
    }

    pub fn set_show_badge(&self, bundle: &NotificationBundleOption, enable: bool) -> Result<(), ErrCode> {
        if !bundle.is_valid() {
            return Err(ERR_ANS_INVALID_PARAM);
        }
        self.mutate_and_persist(|info| {
            let b = self.ensure_bundle_exists(info, &bundle.bundle_name, bundle.uid);
            b.show_badge = enable;
            Ok(())
        })
    }

    pub fn is_show_badge(&self, bundle: &NotificationBundleOption) -> Result<bool, ErrCode> {
        if !bundle.is_valid() {
            return Err(ERR_ANS_INVALID_PARAM);
        }
        let info = self.cache.lock().unwrap();
        match info.bundles.get(&bundle.bundle_name) {
            Some(b) => Ok(b.show_badge),
            None => Err(ERR_ANS_PREFERENCES_NOTIFICATION_BUNDLE_NOT_EXIST),
        }
    }

    pub fn set_importance(&self, bundle: &NotificationBundleOption, importance: i32) -> Result<(), ErrCode> {
        if !bundle.is_valid() {
            return Err(ERR_ANS_INVALID_PARAM);
        }
        self.mutate_and_persist(|info| {
            let b = self.ensure_bundle_exists(info, &bundle.bundle_name, bundle.uid);
            b.importance = importance;
            Ok(())
        })
    }

    pub fn get_importance(&self, bundle: &NotificationBundleOption) -> Result<i32, ErrCode> {
        if !bundle.is_valid() {
            return Err(ERR_ANS_INVALID_PARAM);
        }
        let info = self.cache.lock().unwrap();
        match info.bundles.get(&bundle.bundle_name) {
            Some(b) => Ok(b.importance),
            None => Err(ERR_ANS_PREFERENCES_NOTIFICATION_BUNDLE_NOT_EXIST),
        }
    }

    pub fn set_total_badge_nums(&self, bundle: &NotificationBundleOption, num: i32) -> Result<(), ErrCode> {
        if !bundle.is_valid() {
            return Err(ERR_ANS_INVALID_PARAM);
        }
        self.mutate_and_persist(|info| {
            let b = self.ensure_bundle_exists(info, &bundle.bundle_name, bundle.uid);
            b.total_badge_nums = num;
            Ok(())
        })
    }

    pub fn get_total_badge_nums(&self, bundle: &NotificationBundleOption) -> Result<i32, ErrCode> {
        if !bundle.is_valid() {
            return Err(ERR_ANS_INVALID_PARAM);
        }
        let info = self.cache.lock().unwrap();
        match info.bundles.get(&bundle.bundle_name) {
            Some(b) => Ok(b.total_badge_nums),
            None => Err(ERR_ANS_PREFERENCES_NOTIFICATION_BUNDLE_NOT_EXIST),
        }
    }

    pub fn set_has_popped_dialog(&self, bundle: &NotificationBundleOption, popped: bool) -> Result<(), ErrCode> {
        self.mutate_and_persist(|info| {
            let b = self.ensure_bundle_exists(info, &bundle.bundle_name, bundle.uid);
            b.has_popped_dialog = popped;
            Ok(())
        })
    }

    pub fn get_has_popped_dialog(&self, bundle: &NotificationBundleOption) -> Result<bool, ErrCode> {
        if !bundle.is_valid() {
            return Err(ERR_ANS_INVALID_PARAM);
        }
        let info = self.cache.lock().unwrap();
        match info.bundles.get(&bundle.bundle_name) {
            Some(b) => Ok(b.has_popped_dialog),
            None => Err(ERR_ANS_PREFERENCES_NOTIFICATION_BUNDLE_NOT_EXIST),
        }
    }

    pub fn get_notifications_enabled_for_bundle(&self, bundle: &NotificationBundleOption) -> Result<SwitchState, ErrCode> {
        if !bundle.is_valid() {
            return Err(ERR_ANS_INVALID_PARAM);
        }
        let info = self.cache.lock().unwrap();
        match info.bundles.get(&bundle.bundle_name) {
            Some(b) => Ok(b.is_enabled_notification),
            None => Err(ERR_ANS_PREFERENCES_NOTIFICATION_BUNDLE_NOT_EXIST),
        }
    }

    pub fn set_silent_reminder_enabled_for_bundle(&self, bundle: &NotificationBundleOption, enabled: bool) -> Result<(), ErrCode> {
        if !bundle.is_valid() {
            return Err(ERR_ANS_INVALID_PARAM);
        }
        self.mutate_and_persist(|info| {
            let b = self.ensure_bundle_exists(info, &bundle.bundle_name, bundle.uid);
            b.silent_reminder_enabled = enabled;
            Ok(())
        })
    }

    pub fn get_silent_reminder_enabled_for_bundle(&self, bundle: &NotificationBundleOption) -> Result<bool, ErrCode> {
        if !bundle.is_valid() {
            return Err(ERR_ANS_INVALID_PARAM);
        }
        let info = self.cache.lock().unwrap();
        match info.bundles.get(&bundle.bundle_name) {
            Some(b) => Ok(b.silent_reminder_enabled),
            None => Err(ERR_ANS_PREFERENCES_NOTIFICATION_BUNDLE_NOT_EXIST),
        }
    }

    pub fn add_agent_relationship(&self, agent_bundle: &str, source_bundle: &str) -> Result<(), ErrCode> {
        self.mutate_and_persist(|info| {
            info.agent_relationships.entry(agent_bundle.to_string())
                .or_insert_with(HashSet::new)
                .insert(source_bundle.to_string());
            Ok(())
        })
    }

    pub fn remove_agent_relationship(&self, agent_bundle: &str, source_bundle: &str) -> Result<(), ErrCode> {
        self.mutate_and_persist(|info| {
            if let Some(set) = info.agent_relationships.get_mut(agent_bundle) {
                set.remove(source_bundle);
                if set.is_empty() {
                    info.agent_relationships.remove(agent_bundle);
                }
            }
            Ok(())
        })
    }

    pub fn is_agent_relationship(&self, agent_bundle: &str, source_bundle: &str) -> Result<bool, ErrCode> {
        if crate::access_token_helper::check_permission("OHOS_PERMISSION_NOTIFICATION_AGENT_CONTROLLER") {
            return Ok(true);
        }
        if let Ok(true) = self.db.is_agent_relationship(agent_bundle, source_bundle) {
            return Ok(true);
        }
        let info = self.cache.lock().unwrap();
        if let Some(set) = info.agent_relationships.get(agent_bundle) {
            return Ok(set.contains(source_bundle));
        }
        Ok(false)
    }

    pub fn set_additional_config(&self, key: &str, value: &str) -> Result<(), ErrCode> {
        self.mutate_and_persist(|info| {
            info.additional_configs.insert(key.to_string(), value.to_string());
            Ok(())
        })
    }

    pub fn get_additional_config(&self, key: &str) -> String {
        // Always query DB first to match C++ contract (no stale cache).
        if let Some(val) = self.db.get_additional_config(key) {
            if let Ok(mut cache) = self.cache.lock() {
                cache.additional_configs.insert(key.to_string(), val.clone());
            }
            return val;
        }
        // Fallback to in-memory cache.
        let info = self.cache.lock().unwrap();
        info.additional_configs.get(key).cloned().unwrap_or_default()
    }

    pub fn check_api_compatibility(&self, bundle: &crate::NotificationBundleOption) -> Result<bool, ErrCode> {
        Ok(crate::config::check_api_compatibility(bundle))
    }

    pub fn get_notification_slot(&self, bundle: &NotificationBundleOption, slot_type: SlotType) -> Result<NotificationSlot, ErrCode> {
        self.get_slot(bundle, slot_type)
    }
}
// END GENERATED BODY unit.rust.preferences.bundle_property_management_impl

// unit_id: unit.rust.preferences.dnd_placeholder_methods
// description: Methods for setting/getting do-not-disturb dates and managing profiles.
// BEGIN GENERATED BODY unit.rust.preferences.dnd_placeholder_methods
impl NotificationPreferences {
    pub fn set_do_not_disturb_date(&self, user_id: i32, date: &crate::NotificationDoNotDisturbDate) -> Result<(), ErrCode> {
        let now_ts = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        self.mutate_and_persist(|info| {
            info.do_not_disturb_dates.insert(user_id, date.clone());
            info.dnd_last_modified = now_ts;
            Ok(())
        })
    }

    pub fn get_do_not_disturb_date(&self, user_id: i32) -> Result<crate::NotificationDoNotDisturbDate, ErrCode> {
        let cache = self.cache.lock().map_err(|_| crate::ERR_ANS_PREFERENCES_NOTIFICATION_DB_OPERATION_FAILED)?;
        Ok(cache.do_not_disturb_dates.get(&user_id)
            .cloned()
            .unwrap_or_else(|| crate::NotificationDoNotDisturbDate {
                dnd_type: crate::DoNotDisturbType::NONE,
                begin: 0,
                end: 0,
            }))
    }

    pub fn add_do_not_disturb_profiles(&self, user_id: i32, profiles: &[crate::NotificationDoNotDisturbProfile]) -> Result<(), ErrCode> {
        self.mutate_and_persist(|info| {
            let list = info.profiles.entry(user_id).or_default();
            for p in profiles {
                // If a profile with same id exists, remove it first (replace).
                list.retain(|existing| existing.id != p.id);
                list.push(p.clone());
            }
            Ok(())
        })
    }

    pub fn remove_do_not_disturb_profiles(&self, user_id: i32, profiles: &[crate::NotificationDoNotDisturbProfile]) -> Result<(), ErrCode> {
        self.mutate_and_persist(|info| {
            if let Some(list) = info.profiles.get_mut(&user_id) {
                for p in profiles {
                    list.retain(|existing| existing.id != p.id);
                }
            }
            Ok(())
        })
    }

    pub fn get_dnd_last_modified(&self) -> Result<u64, ErrCode> {
        let cache = self.cache.lock().map_err(|_| crate::ERR_ANS_PREFERENCES_NOTIFICATION_DB_OPERATION_FAILED)?;
        Ok(cache.dnd_last_modified)
    }

    pub fn set_dnd_last_modified(&self, ts: u64) -> Result<(), ErrCode> {
        self.mutate_and_persist(|info| {
            info.dnd_last_modified = ts;
            Ok(())
        })
    }
}
// END GENERATED BODY unit.rust.preferences.dnd_placeholder_methods

// Distributed preferences methods
impl NotificationPreferences {
    pub fn set_distributed_enabled_global(&self, enabled: bool) -> Result<(), ErrCode> {
        self.mutate_and_persist(|info| {
            info.distributed_enabled_global = enabled;
            Ok(())
        })
    }

    pub fn is_distributed_enabled_global(&self) -> Result<bool, ErrCode> {
        let cache = match self.cache.lock() {
            Ok(c) => c,
            Err(_) => return Ok(false),
        };
        Ok(cache.distributed_enabled_global)
    }

    pub fn get_distributed_enabled(&self, bundle: &NotificationBundleOption, device_type: &str, user_id: i32, default_enabled: bool) -> Result<bool, ErrCode> {
        let cache = self.cache.lock().map_err(|_| crate::ERR_ANS_PREFERENCES_NOTIFICATION_DB_OPERATION_FAILED)?;
        let user_map = cache.distributed_enabled_user_map.get(&user_id);
        match user_map.and_then(|m| m.get(&bundle.bundle_name)).and_then(|d| d.get(device_type)) {
            Some(&enabled) => Ok(enabled),
            None => Ok(default_enabled),
        }
    }

    pub fn set_distributed_enabled_for_bundle(&self, user_id: i32, bundle: &NotificationBundleOption, device_type: &str, enabled: bool) -> Result<(), ErrCode> {
        self.mutate_and_persist(|info| {
            let bundle_map = info.distributed_enabled_user_map.entry(user_id).or_default();
            let device_map = bundle_map.entry(bundle.bundle_name.clone()).or_default();
            device_map.insert(device_type.to_string(), enabled);
            Ok(())
        })
    }

    pub fn set_default_distributed_enabled(&self, user_id: i32, bundle: &NotificationBundleOption, enabled: bool) -> Result<(), ErrCode> {
        self.mutate_and_persist(|info| {
            let bundle_user_map = info.default_distributed_enabled_user_map.entry(user_id).or_default();
            bundle_user_map.insert(bundle.bundle_name.clone(), enabled);
            Ok(())
        })
    }

    pub fn get_default_distributed_enabled(&self, user_id: i32, bundle: &NotificationBundleOption) -> Result<bool, ErrCode> {
        let cache = match self.cache.lock() {
            Ok(c) => c,
            Err(_) => return Ok(false),
        };
        match cache.default_distributed_enabled_user_map.get(&user_id)
            .and_then(|m| m.get(&bundle.bundle_name))
        {
            Some(&enabled) => Ok(enabled),
            None => Ok(false),
        }
    }

    pub fn is_distributed_enabled_for_bundle_any_device(&self, user_id: i32, bundle: &NotificationBundleOption) -> Result<bool, ErrCode> {
        let cache = self.cache.lock().map_err(|_| crate::ERR_ANS_PREFERENCES_NOTIFICATION_DB_OPERATION_FAILED)?;
        // Check per-bundle default first
        if let Some(&default) = cache.default_distributed_enabled_user_map.get(&user_id)
            .and_then(|m| m.get(&bundle.bundle_name))
        {
            if default {
                return Ok(true);
            }
        }
        // Then check device-specific maps for this user
        if let Some(bundle_map) = cache.distributed_enabled_user_map.get(&user_id) {
            if let Some(device_map) = bundle_map.get(&bundle.bundle_name) {
                if device_map.values().any(|&v| v) {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    /// Sets distributed bundle options for a batch of bundles. The persistence is atomic across all bundles.
    pub fn set_distributed_bundle_options(&self, bundles: &[(crate::NotificationBundleOption, String, bool)], user_id: i32) -> Result<(), ErrCode> {
        self.mutate_and_persist(|info| {
            let bundle_map = info.distributed_enabled_user_map.entry(user_id).or_default();
            for (bundle, device_type, enabled) in bundles {
                let device_map = bundle_map.entry(bundle.bundle_name.clone()).or_default();
                device_map.insert(device_type.clone(), *enabled);
            }
            Ok(())
        })
    }

    pub fn is_smart_reminder_enabled(&self, device_type: &str) -> Result<bool, ErrCode> {
        let cache = self.cache.lock().map_err(|_| crate::ERR_ANS_PREFERENCES_NOTIFICATION_DB_OPERATION_FAILED)?;
        Ok(cache.smart_reminder_enabled_map.get(device_type).cloned().unwrap_or(false))
    }

    pub fn set_smart_reminder_enabled(&self, device_type: &str, enabled: bool) -> Result<(), ErrCode> {
        self.mutate_and_persist(|info| {
            info.smart_reminder_enabled_map.insert(device_type.to_string(), enabled);
            Ok(())
        })
    }

    pub fn is_distributed_enabled_state(&self, device_type: &str) -> Result<crate::preferences::SwitchState, ErrCode> {
        let cache = self.cache.lock().map_err(|_| crate::ERR_ANS_PREFERENCES_NOTIFICATION_DB_OPERATION_FAILED)?;
        Ok(cache.distributed_enabled_device_map.get(device_type).cloned().unwrap_or(crate::preferences::SwitchState::SystemDefaultOff))
    }

    pub fn set_distributed_enabled_state(&self, device_type: &str, state: crate::preferences::SwitchState) -> Result<(), ErrCode> {
        self.mutate_and_persist(|info| {
            info.distributed_enabled_device_map.insert(device_type.to_string(), state);
            Ok(())
        })
    }

    pub fn is_distributed_enabled_by_slot(&self, slot_type: crate::SlotType, device_type: &str) -> Result<bool, ErrCode> {
        let cache = self.cache.lock().map_err(|_| crate::ERR_ANS_PREFERENCES_NOTIFICATION_DB_OPERATION_FAILED)?;
        let key = (slot_type, device_type.to_string());
        Ok(cache.slot_distributed_enabled_map.get(&key).cloned().unwrap_or(false))
    }

    pub fn set_distributed_enabled_by_slot(&self, slot_type: crate::SlotType, device_type: &str, enabled: bool) -> Result<(), ErrCode> {
        self.mutate_and_persist(|info| {
            info.slot_distributed_enabled_map.insert((slot_type, device_type.to_string()), enabled);
            Ok(())
        })
    }

    pub fn set_subscriber_exist_flag(&self, device_type: &str, exists: bool) -> Result<(), ErrCode> {
        self.mutate_and_persist(|info| {
            info.subscriber_exist_flags.insert(device_type.to_string(), exists);
            Ok(())
        })
    }

    pub fn get_subscriber_exist_flag(&self, device_type: &str) -> Result<bool, ErrCode> {
        let cache = self.cache.lock().map_err(|_| crate::ERR_ANS_PREFERENCES_NOTIFICATION_DB_OPERATION_FAILED)?;
        Ok(*cache.subscriber_exist_flags.get(device_type).unwrap_or(&false))
    }
}



// unit_id: unit.rust.preferences.removal_operations
// description: 用于系统事件处理器的偏好和通知清理方法。
impl NotificationPreferences {
    pub fn remove_enabled_db(&self, bundle: &crate::NotificationBundleOption) -> Result<(), ErrCode> {
        self.mutate_and_persist(|info| {
            if let Some(b) = info.bundles.get_mut(&bundle.bundle_name) {
                b.is_enabled_notification = crate::SwitchState::SystemDefaultOff;
            }
            Ok(())
        })
    }

    pub fn remove_silent_enabled_db(&self, bundle: &crate::NotificationBundleOption) -> Result<(), ErrCode> {
        self.mutate_and_persist(|info| {
            if let Some(b) = info.bundles.get_mut(&bundle.bundle_name) {
                b.silent_reminder_enabled = false;
            }
            Ok(())
        })
    }

    pub fn remove_notification_for_bundle(&self, bundle: &crate::NotificationBundleOption) -> Result<(), ErrCode> {
        self.db.remove_notifications_for_bundle(&bundle.bundle_name, bundle.uid)
    }

    pub fn remove_ans_bundle_db_info(&self, bundle: &crate::NotificationBundleOption) -> Result<(), ErrCode> {
        // In production C++ this removes a separate AnsBundleDbInfo table entry.
        // Within the current unified preferences store, no separate table exists.
        Ok(())
    }

    pub fn remove_distributed_bundle_info(&self, bundle: &crate::NotificationBundleOption) -> Result<(), ErrCode> {
        // Clear per-user distributed enabled data for this bundle.
        self.mutate_and_persist(|info| {
            for (_, bundle_map) in info.distributed_enabled_user_map.iter_mut() {
                bundle_map.remove(&bundle.bundle_name);
            }
            for (_, bundle_user_map) in info.default_distributed_enabled_user_map.iter_mut() {
                bundle_user_map.remove(&bundle.bundle_name);
            }
            Ok(())
        })
    }

    pub fn remove_settings(&self, user_id: i32) -> Result<(), ErrCode> {
        // In production C++, RemoveSettings calls RemoveNotificationEnable(userId) on in-memory info and DB,
        // RemoveDoNotDisturbDate, and DropUserTable.
        // We replicate this by clearing in-memory enable flags, DND data, and calling the DB backend.
        self.mutate_and_persist(|info| {
            // Clear in-memory enable flags for this user across all bundles
            for bundle_info in info.bundles.values_mut() {
                if bundle_info.user_id == user_id {
                    bundle_info.is_enabled_notification = crate::SwitchState::SystemDefaultOff;
                    bundle_info.silent_reminder_enabled = false;
                }
            }
            // Remove DND dates and profiles for the user
            info.do_not_disturb_dates.remove(&user_id);
            info.profiles.remove(&user_id);
            Ok(())
        })?;
        // Remove DB-level notification enable entries and DND data for the user
        self.db.remove_notification_enable_for_user(user_id)?;
        // Drop user-specific table (if any)
        self.db.drop_user_table(user_id)?;
        Ok(())
    }

    pub fn remove_do_not_disturb_profile_trust_list(&self, user_id: i32, bundle: &crate::NotificationBundleOption) -> Result<(), ErrCode> {
        self.mutate_and_persist(|info| {
            if let Some(profiles) = info.profiles.get_mut(&user_id) {
                for profile in profiles {
                    profile.trust_list.retain(|item| {
                        item.bundle_name != bundle.bundle_name || item.uid != bundle.uid
                    });
                }
            }
            Ok(())
        })
    }

    pub fn remove_notifications_for_user(&self, user_id: i32) -> Result<(), ErrCode> {
        self.db.remove_notifications_for_user(user_id)
    }
}

// description: C ABI 出厂重置入口点。获取全局 NotificationPreferences 实例，执行清除操作，返回结果码。满足 surface_constraint 的签名和语义。
// calls: unit.rust.preferences.persistence_impl
// requirements_refs: requirements://ans/interfaces/if_include_notification_preferences_h_function_notificationpreferences_clearnotificationinrestorefactorysettings_294
// BEGIN GENERATED BODY unit.rust.preferences.clear_factory_reset_ffi
use std::sync::OnceLock;

static GLOBAL_PREFS: OnceLock<NotificationPreferences> = OnceLock::new();

pub fn init_global_prefs(prefs: NotificationPreferences) {
    let _ = GLOBAL_PREFS.set(prefs);
}

fn safe_clear_in_restore_factory_settings() -> Result<(), ErrCode> {
    match GLOBAL_PREFS.get() {
        Some(prefs) => prefs.clear_in_restore_factory_settings(),
        None => Err(-1),
    }
}

#[no_mangle]
pub unsafe extern "C" fn ClearNotificationInRestoreFactorySettings() -> ErrCode {
    match safe_clear_in_restore_factory_settings() {
        Ok(()) => 0,
        Err(e) => e,
    }
}
// END GENERATED BODY unit.rust.preferences.clear_factory_reset_ffi

impl NotificationPreferences {
    // Clone bundle methods
    pub fn get_all_clone_bundles_info(&self, _user_id: i32) -> Result<Vec<crate::clone_bundle_service::NotificationCloneBundleInfo>, crate::ErrCode> {
        let cache = self.cache.lock().map_err(|_| crate::ERR_ANS_PREFERENCES_NOTIFICATION_DB_OPERATION_FAILED)?;
        Ok(cache.clone_bundles.clone())
    }

    pub fn update_clone_bundle_info(&self, bundle_info: &crate::clone_bundle_service::NotificationCloneBundleInfo) -> Result<(), crate::ErrCode> {
        // In C++ this updates distributed enabled info via AdvancedNotificationService.
        // For now, just store in preferences.
        self.mutate_and_persist(|info| {
            if let Some(pos) = info.clone_bundles.iter().position(|b| b.bundle_name == bundle_info.bundle_name && b.app_index == bundle_info.app_index) {
                info.clone_bundles[pos] = bundle_info.clone();
            } else {
                info.clone_bundles.push(bundle_info.clone());
            }
            Ok(())
        })
    }

    pub fn del_clone_bundle_info(&self, _user_id: i32, bundle_info: &crate::clone_bundle_service::NotificationCloneBundleInfo) -> Result<(), crate::ErrCode> {
        self.mutate_and_persist(|info| {
            info.clone_bundles.retain(|b| b.bundle_name != bundle_info.bundle_name || b.app_index != bundle_info.app_index);
            Ok(())
        })
    }

    pub fn del_batch_clone_bundle_info(&self, _user_id: i32, bundles_info: &[crate::clone_bundle_service::NotificationCloneBundleInfo]) -> Result<(), crate::ErrCode> {
        self.mutate_and_persist(|info| {
            for bundle in bundles_info {
                info.clone_bundles.retain(|b| b.bundle_name != bundle.bundle_name || b.app_index != bundle.app_index);
            }
            Ok(())
        })
    }

    pub fn update_batch_clone_bundle_info(&self, _user_id: i32, bundles_info: &[crate::clone_bundle_service::NotificationCloneBundleInfo]) -> Result<(), crate::ErrCode> {
        self.mutate_and_persist(|info| {
            for bundle in bundles_info {
                if let Some(pos) = info.clone_bundles.iter().position(|b| b.bundle_name == bundle.bundle_name && b.app_index == bundle.app_index) {
                    info.clone_bundles[pos] = bundle.clone();
                } else {
                    info.clone_bundles.push(bundle.clone());
                }
            }
            Ok(())
        })
    }

    // Clone disturb (DoNotDisturbProfile) methods
    pub fn get_do_not_disturb_profile_list_by_user_id(&self, _user_id: i32) -> Result<Vec<crate::NotificationDoNotDisturbProfile>, crate::ErrCode> {
        let cache = self.cache.lock().map_err(|_| crate::ERR_ANS_PREFERENCES_NOTIFICATION_DB_OPERATION_FAILED)?;
        Ok(cache.clone_profiles.clone())
    }

    pub fn update_do_not_disturb_profiles(&self, _user_id: i32, _profile_id: i32, _name: &str, bundle_list: &[crate::NotificationBundleOption]) -> Result<(), crate::ErrCode> {
        // In C++ this updates trust list for a profile.
        self.mutate_and_persist(|info| {
            // Find profile and update its trust_list
            if let Some(profile) = info.clone_profiles.iter_mut().find(|p| p.id == _profile_id && p.name == _name) {
                profile.trust_list = bundle_list.to_vec();
            }
            Ok(())
        })
    }

    pub fn del_batch_clone_profile_info(&self, _user_id: i32, profiles: &[crate::NotificationDoNotDisturbProfile]) -> Result<(), crate::ErrCode> {
        self.mutate_and_persist(|info| {
            for profile in profiles {
                info.clone_profiles.retain(|p| p.id != profile.id);
            }
            Ok(())
        })
    }

    pub fn update_batch_clone_profile_info(&self, _user_id: i32, profiles: &[crate::NotificationDoNotDisturbProfile]) -> Result<(), crate::ErrCode> {
        self.mutate_and_persist(|info| {
            for profile in profiles {
                if let Some(pos) = info.clone_profiles.iter().position(|p| p.id == profile.id) {
                    info.clone_profiles[pos] = profile.clone();
                } else {
                    info.clone_profiles.push(profile.clone());
                }
            }
            Ok(())
        })
    }

    pub fn get_all_clone_profile_info(&self, _user_id: i32) -> Result<Vec<crate::NotificationDoNotDisturbProfile>, crate::ErrCode> {
        let cache = self.cache.lock().map_err(|_| crate::ERR_ANS_PREFERENCES_NOTIFICATION_DB_OPERATION_FAILED)?;
        Ok(cache.clone_profiles.clone())
    }

    pub fn del_clone_profile_info(&self, _user_id: i32, profile: &crate::NotificationDoNotDisturbProfile) -> Result<(), crate::ErrCode> {
        self.mutate_and_persist(|info| {
            info.clone_profiles.retain(|p| p.id != profile.id);
            Ok(())
        })
    }
}


