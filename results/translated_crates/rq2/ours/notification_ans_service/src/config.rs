use std::collections::{HashMap, HashSet};
use std::sync::{Mutex, RwLock, OnceLock};

use crate::json_parser::{Value, from_str as json_from_str};
use crate::ErrCode;

static GLOBAL_CONFIG: OnceLock<NotificationConfigParse> = OnceLock::new();

pub fn get_config() -> &'static NotificationConfigParse {
    GLOBAL_CONFIG.get_or_init(|| NotificationConfigParse::default())
}

pub struct NotificationConfigParse {
    config_jsons: RwLock<Vec<Value>>,
    default_slot_reminder: HashMap<crate::SlotType, u32>,
    slot_reminder_cache: Mutex<Option<HashMap<crate::SlotType, u32>>>,
    flow_ctrl_threshold: Mutex<FlowControlThreshold>,
    uid_list: RwLock<Vec<i32>>,
    bundle_name_list: RwLock<Vec<String>>,
    collaborative_delete_map: RwLock<Option<HashMap<String, HashMap<String, HashSet<String>>>>>,
    collaborative_delete_map_ok: RwLock<bool>,
    pub multi_device_reminder: RwLock<Option<HashMap<String, HashMap<String, Vec<crate::ReminderAffected>>>>>,
    pub start_ability_timeout: RwLock<u32>,
}

pub struct NotificationAppPrivileges { priv_flags: u32 }
impl NotificationAppPrivileges {
    pub fn from_str(s: &str) -> Result<Self, String> {
        let mut flags: u32 = 0;
        let bytes = s.as_bytes();
        if bytes.len() > 0 && bytes[0] == b'1' { flags |= 1; }
        if bytes.len() > 1 && bytes[1] == b'1' { flags |= 2; }
        if bytes.len() > 2 && bytes[2] == b'1' { flags |= 4; }
        if bytes.len() > 4 && bytes[4] == b'1' { flags |= 16; }
        Ok(Self { priv_flags: flags })
    }
    pub fn is_live_view_enabled(&self) -> bool { self.priv_flags & 1 != 0 }
    pub fn is_banner_enabled(&self) -> bool { self.priv_flags & 2 != 0 }
    pub fn is_reminder_enabled(&self) -> bool { self.priv_flags & 4 != 0 }
    pub fn is_distributed_reply_enabled(&self) -> bool { self.priv_flags & 16 != 0 }
}

#[derive(Clone)]
pub struct FlowControlThreshold {
    pub max_create_num_per_second: i32,
    pub max_update_num_per_second: i32,
    pub max_create_num_per_second_per_app: i32,
    pub max_update_num_per_second_per_app: i32,
}
impl Default for FlowControlThreshold {
    fn default() -> Self { Self { max_create_num_per_second:15, max_update_num_per_second:30, max_create_num_per_second_per_app:10, max_update_num_per_second_per_app:20 } }
}

fn default_slot_reminder_map() -> HashMap<crate::SlotType, u32> {
    let mut m = HashMap::new();
    m.insert(crate::SlotType::SOCIAL_COMMUNICATION, 0b111111);
    m.insert(crate::SlotType::SERVICE_REMINDER, 0b111111);
    m.insert(crate::SlotType::CONTENT_INFORMATION, 0b000000);
    m.insert(crate::SlotType::OTHER, 0b000000);
    m.insert(crate::SlotType::LIVE_VIEW, 0b111011);
    m.insert(crate::SlotType::CUSTOMER_SERVICE, 0b110001);
    m.insert(crate::SlotType::EMERGENCY_INFORMATION, 0b111111);
    m
}

fn slot_type_from_str(s: &str) -> Option<crate::SlotType> {
    match s {
        "SOCIAL_COMMUNICATION" => Some(crate::SlotType::SOCIAL_COMMUNICATION),
        "SERVICE_REMINDER" => Some(crate::SlotType::SERVICE_REMINDER),
        "CONTENT_INFORMATION" => Some(crate::SlotType::CONTENT_INFORMATION),
        "OTHER" => Some(crate::SlotType::OTHER),
        "LIVE_VIEW" => Some(crate::SlotType::LIVE_VIEW),
        "CUSTOMER_SERVICE" => Some(crate::SlotType::CUSTOMER_SERVICE),
        "EMERGENCY_INFORMATION" => Some(crate::SlotType::EMERGENCY_INFORMATION),
        _ => None,
    }
}

pub fn content_type_from_str(s: &str) -> Option<i32> {
    match s {
        "BASIC_TEXT" => Some(0),
        "LONG_TEXT" => Some(1),
        "PICTURE" => Some(2),
        "LOCAL_LIVE_VIEW" => Some(3),
        "COMMON_LIVE_VIEW" => Some(4),
        "SYSTEM_LIVE_VIEW" => Some(5),
        _ => None,
    }
}

fn valid_char_reminder_flag(ch: u8, _seq: usize) -> bool {
    ch == b'0' || ch == b'1'
}

pub fn parse_reminder_flags_str(s: &str) -> Option<u32> {
    if s.len() != 6 { return None; }
    let bytes = s.as_bytes();
    for (i, &ch) in bytes.iter().enumerate() {
        if !valid_char_reminder_flag(ch, i) {
            return None;
        }
    }
    let mut flags: u32 = 0;
    if bytes[0] == b'1' { flags |= 1 << 5; } // status icon
    if bytes[1] == b'1' { flags |= 1 << 4; } // vibration
    if bytes[2] == b'1' { flags |= 1 << 3; } // lightscreen
    if bytes[3] == b'1' { flags |= 1 << 2; } // banner
    if bytes[4] == b'1' { flags |= 1 << 1; } // lockscreen
    if bytes[5] == b'1' { flags |= 1 << 0; } // sound
    Some(flags)
}

impl Default for NotificationConfigParse {
    fn default() -> Self {
        Self::load_from_default_path()
    }
}

impl NotificationConfigParse {
    pub fn new_from_json_str(json_str: &str) -> Result<Self, String> {
        let parsed = json_from_str(json_str)?;
        let configs = match parsed {
            Value::Array(arr) => arr,
            other => vec![other],
        };
        let s = Self {
            config_jsons: RwLock::new(configs),
            default_slot_reminder: default_slot_reminder_map(),
            slot_reminder_cache: Mutex::new(None),
            flow_ctrl_threshold: Mutex::new(FlowControlThreshold::default()),
            uid_list: RwLock::new(vec![]),
            bundle_name_list: RwLock::new(vec![]),
            collaborative_delete_map: RwLock::new(None),
            collaborative_delete_map_ok: RwLock::new(false),
            multi_device_reminder: RwLock::new(None),
            start_ability_timeout: RwLock::new(0),
        };
        s.load_all();
        Ok(s)
    }

    pub fn load_from_default_path() -> Self {
        let default_paths = [
            "system/etc/notification/notification_config.json",
            "etc/notification/notification_config.json",
        ];
        for p in &default_paths {
            if let Ok(content) = std::fs::read_to_string(p) {
                if let Ok(cfg) = Self::new_from_json_str(&content) {
                    return cfg;
                }
            }
        }
        let s = Self {
            config_jsons: RwLock::new(vec![]),
            default_slot_reminder: default_slot_reminder_map(),
            slot_reminder_cache: Mutex::new(None),
            flow_ctrl_threshold: Mutex::new(FlowControlThreshold::default()),
            uid_list: RwLock::new(vec![]),
            bundle_name_list: RwLock::new(vec![]),
            collaborative_delete_map: RwLock::new(None),
            collaborative_delete_map_ok: RwLock::new(false),
            multi_device_reminder: RwLock::new(None),
            start_ability_timeout: RwLock::new(0),
        };
        s
    }

    fn load_all(&self) {
        self.load_slot_reminder_cache();
        self.update_flow_ctrl_config_from_json();
        self.load_collaboration_filter();
        self.load_collaborative_delete_map();
        self.load_multi_device_reminder();
        self.load_start_ability_timeout();
    }

    fn load_multi_device_reminder(&self) {
        let json = match self.get_config_json("/notificationService/multiDeviceReminder") {
            Some(j) => j,
            None => return,
        };
        let service = match json.get("notificationService") {
            Some(s) => s,
            None => return,
        };
        let arr = match service.get("multiDeviceReminder").and_then(|v| v.as_array()) {
            Some(a) => a,
            None => return,
        };
        let mut map: HashMap<String, HashMap<String, Vec<crate::ReminderAffected>>> = HashMap::new();
        for single_device in arr {
            let device_type = single_device.get("deviceType").and_then(|v| v.as_str()).unwrap_or_default().to_string();
            if device_type.is_empty() { continue; }
            let filter_device = match single_device.get("reminderFilterDevice").and_then(|v| v.as_array()) {
                Some(a) => a,
                None => continue,
            };
            let mut device_map: HashMap<String, Vec<crate::ReminderAffected>> = HashMap::new();
            for slot_entry in filter_device {
                let slot_type_str = slot_entry.get("slotType").and_then(|v| v.as_str()).unwrap_or_default();
                if slot_type_str.is_empty() { continue; }
                let slots: Vec<&str> = slot_type_str.split('|').collect();
                let filter_slot = match slot_entry.get("reminderFilterSlot").and_then(|v| v.as_array()) {
                    Some(a) => a,
                    None => continue,
                };
                for slot in slots {
                    if let Some(st) = slot_type_from_str(slot) {
                        Self::parse_reminder_filter_slot(&filter_slot, &st.to_string(), &mut device_map);
                    }
                }
            }
            if !device_map.is_empty() {
                map.insert(device_type, device_map);
            }
        }
        if !map.is_empty() {
            *self.multi_device_reminder.write().unwrap() = Some(map);
        }
    }

    fn parse_reminder_filter_slot(
        filter_slot: &[Value],
        slot_type_key: &str,
        device_map: &mut HashMap<String, Vec<crate::ReminderAffected>>,
    ) {
        for content_entry in filter_slot {
            let mut valid_content_type = true;
            let content_type_str = content_entry.get("contentType").and_then(|v| v.as_str()).unwrap_or_default();
            if content_type_str.is_empty() || crate::config::content_type_from_str(content_type_str).is_none() {
                valid_content_type = false;
            }
            let filter_content: &[Value] = match content_entry.get("reminderFilterContent").and_then(|v| v.as_array()) {
                Some(a) => a.as_slice(),
                None => {
                    valid_content_type = false;
                    &[]
                }
            };
            if valid_content_type && !filter_content.is_empty() {
                let content_type_val = crate::config::content_type_from_str(content_type_str).unwrap();
                let combined = format!("{}#{}", slot_type_key, content_type_val);
                Self::parse_reminder_filter_content(&filter_content, &combined, device_map);
            } else {
                Self::collect_leaf_rules(&[content_entry.clone()], slot_type_key, device_map);
            }
        }
    }

    fn parse_reminder_filter_content(
        filter_content: &[Value],
        type_key: &str,
        device_map: &mut HashMap<String, Vec<crate::ReminderAffected>>,
    ) {
        for code_entry in filter_content {
            let mut valid_type_code = true;
            let type_code = code_entry.get("typeCode").and_then(|v| v.as_i64()).map(|n| n as i32).unwrap_or(0);
            let filter_code: &[Value] = match code_entry.get("reminderFilterCode").and_then(|v| v.as_array()) {
                Some(a) => a.as_slice(),
                None => {
                    valid_type_code = false;
                    &[]
                }
            };
            if valid_type_code && !filter_code.is_empty() {
                let combined = format!("{}#{}", type_key, type_code);
                Self::parse_reminder_filter_code(&filter_code, &combined, device_map);
            } else {
                Self::collect_leaf_rules(&[code_entry.clone()], type_key, device_map);
            }
        }
    }

    fn parse_reminder_filter_code(
        filter_code: &[Value],
        type_key: &str,
        device_map: &mut HashMap<String, Vec<crate::ReminderAffected>>,
    ) {
        Self::collect_leaf_rules(filter_code, type_key, device_map);
    }

    fn collect_leaf_rules(
        entries: &[Value],
        type_key: &str,
        device_map: &mut HashMap<String, Vec<crate::ReminderAffected>>,
    ) {
        for entry in entries {
            if let Some(rule) = crate::ReminderAffected::from_json(entry) {
                device_map.entry(type_key.to_string()).or_default().push(rule);
            }
        }
    }

    fn get_config_json(&self, key: &str) -> Option<Value> {
        let configs = self.config_jsons.read().unwrap();
        if configs.is_empty() { return None; }
        let iter: Vec<Value> = configs.iter().rev().cloned().collect();
        for json in iter {
            if key.contains('/') {
                let pointer = if key.starts_with('/') { key.to_string() } else { format!("/{}", key) };
                if json.pointer(&pointer).is_some() {
                    return Some(json);
                }
            } else {
                if json.get(key).is_some() {
                    return Some(json);
                }
            }
        }
        None
    }

    fn load_slot_reminder_cache(&self) {
        let json = match self.get_config_json("/notificationService/slotTypeReminder") {
            Some(j) => j,
            None => return,
        };
        let service = match json.get("notificationService") {
            Some(s) => s,
            None => return,
        };
        let arr = match service.get("slotTypeReminder").and_then(|v| v.as_array()) {
            Some(a) => a,
            None => return,
        };
        let mut map: HashMap<crate::SlotType, u32> = HashMap::new();
        for item in arr {
            let name = item.get("name").and_then(|v| v.as_str()).unwrap_or_default();
            let flags_str = item.get("reminderFlags").and_then(|v| v.as_str()).unwrap_or_default();
            if let Some(st) = slot_type_from_str(name) {
                if let Some(flags) = parse_reminder_flags_str(flags_str) {
                    map.insert(st, flags);
                }
            }
        }
        if !map.is_empty() {
            *self.slot_reminder_cache.lock().unwrap() = Some(map);
        }
    }

    pub fn get_config_slot_reminder_mode_by_type(&self, slot_type: crate::SlotType) -> u32 {
        let cache = self.slot_reminder_cache.lock().unwrap().clone();
        if let Some(ref map) = cache {
            if let Some(v) = map.get(&slot_type) { return *v; }
        }
        // fallback to default
        self.default_slot_reminder.get(&slot_type).copied().unwrap_or(0)
    }

    pub fn get_app_privileges(&self, bundle_name: &str) -> Option<NotificationAppPrivileges> {
        let json = self.get_config_json("/appPrivileges")?;
        let privileges = json.get("appPrivileges")?;
        let obj = privileges.as_object()?;
        let flag_str = obj.get(bundle_name)?.as_str()?;
        NotificationAppPrivileges::from_str(flag_str).ok()
    }

    pub fn is_live_view_enabled(&self, bundle_name: &str) -> bool {
        self.get_app_privileges(bundle_name).map(|p| p.is_live_view_enabled()).unwrap_or(false)
    }

    pub fn is_banner_enabled(&self, bundle_name: &str) -> bool {
        self.get_app_privileges(bundle_name).map(|p| p.is_banner_enabled()).unwrap_or(false)
    }

    pub fn is_reminder_enabled(&self, bundle_name: &str) -> bool {
        self.get_app_privileges(bundle_name).map(|p| p.is_reminder_enabled()).unwrap_or(false)
    }

    pub fn is_distributed_reply_enabled(&self, bundle_name: &str) -> bool {
        self.get_app_privileges(bundle_name).map(|p| p.is_distributed_reply_enabled()).unwrap_or(false)
    }

    pub fn get_flow_ctrl_config(&self) -> FlowControlThreshold {
        self.flow_ctrl_threshold.lock().unwrap().clone()
    }

    fn update_flow_ctrl_config_from_json(&self) {
        let json = match self.get_config_json("/notificationService") {
            Some(j) => j,
            None => return,
        };
        let service = match json.get("notificationService") {
            Some(s) => s,
            None => return,
        };
        let mut threshold = self.flow_ctrl_threshold.lock().unwrap();
        if let Some(v) = service.get("MaxCreateNumPerSecond").and_then(|v| v.as_i64()) {
            threshold.max_create_num_per_second = v as i32;
        }
        if let Some(v) = service.get("MaxUpdateNumPerSecond").and_then(|v| v.as_i64()) {
            threshold.max_update_num_per_second = v as i32;
        }
        if let Some(v) = service.get("MaxCreateNumPerSecondPerApp").and_then(|v| v.as_i64()) {
            threshold.max_create_num_per_second_per_app = v as i32;
        }
        if let Some(v) = service.get("MaxUpdateNumPerSecondPerApp").and_then(|v| v.as_i64()) {
            threshold.max_update_num_per_second_per_app = v as i32;
        }
    }

    fn load_collaboration_filter(&self) {
        self.load_filter_uid_and_bundle_name("uid");
        self.load_filter_uid_and_bundle_name("bundleName");
    }

    fn load_filter_uid_and_bundle_name(&self, key: &str) {
        let pointer = format!("/notificationService/collaborationFilter/{}", key);
        let json = match self.get_config_json(&pointer) {
            Some(j) => j,
            None => return,
        };
        let service = match json.get("notificationService") {
            Some(s) => s,
            None => return,
        };
        let filter = match service.get("collaborationFilter") {
            Some(f) => f,
            None => return,
        };
        let arr = filter.get(key).and_then(|v| v.as_array()).cloned().unwrap_or_default();
        for item in arr {
            if let Some(num) = item.as_i64() {
                self.uid_list.write().unwrap().push(num as i32);
            } else if let Some(s) = item.as_str() {
                self.bundle_name_list.write().unwrap().push(s.to_string());
            }
        }
    }

    pub fn is_in_collaboration_filter(&self, bundle_name: &str, uid: i32) -> bool {
        let uid_list = self.uid_list.read().unwrap();
        let name_list = self.bundle_name_list.read().unwrap();
        if uid_list.is_empty() && name_list.is_empty() { return false; }
        if uid_list.iter().any(|&u| u == uid) { return true; }
        if name_list.iter().any(|n| n == bundle_name) { return true; }
        false
    }

    fn load_collaborative_delete_map(&self) -> bool {
        let json = match self.get_config_json("/notificationService/collaborativeDeleteTypesDevices") {
            Some(j) => j,
            None => return false,
        };
        let service = match json.get("notificationService") {
            Some(s) => s,
            None => return false,
        };
        let devices_arr = match service.get("collaborativeDeleteTypesDevices").and_then(|v| v.as_array()) {
            Some(a) => a,
            None => return false,
        };
        if devices_arr.is_empty() {
            return false;
        }
        let mut map: HashMap<String, HashMap<String, HashSet<String>>> = HashMap::new();
        for device in devices_arr {
            let local = match device.get("localDeviceType").and_then(|v| v.as_str()) {
                Some(s) => s.to_string(),
                None => continue,
            };
            let peers = match device.get("peerDeleteFilterDevice").and_then(|v| v.as_array()) {
                Some(a) => a,
                None => continue,
            };
            let mut peer_map: HashMap<String, HashSet<String>> = HashMap::new();
            for peer in peers {
                let peer_type = match peer.get("peerDeviceType").and_then(|v| v.as_str()) {
                    Some(s) => s.to_string(),
                    None => continue,
                };
                let slots_arr = match peer.get("deleteSlotTypes").and_then(|v| v.as_array()) {
                    Some(a) => a,
                    None => continue,
                };
                let slots: HashSet<String> = slots_arr.iter()
                    .filter_map(|v| v.as_str().map(|s| s.to_string()))
                    .collect();
                peer_map.insert(peer_type, slots);
            }
            map.insert(local, peer_map);
        }
        *self.collaborative_delete_map.write().unwrap() = Some(map);
        *self.collaborative_delete_map_ok.write().unwrap() = true;
        true
    }

    pub fn get_collaborative_delete_map(&self) -> Result<Option<HashMap<String, HashMap<String, HashSet<String>>>>, crate::ErrCode> {
        if !*self.collaborative_delete_map_ok.read().unwrap() {
            return Err(crate::ERR_ANS_PREFERENCES_NOTIFICATION_DB_OPERATION_FAILED);
        }
        let map = self.collaborative_delete_map.read().unwrap().clone();
        Ok(map)
    }

    fn load_start_ability_timeout(&self) {
        let json = match self.get_config_json("/notificationService") {
            Some(j) => j,
            None => return,
        };
        let service = match json.get("notificationService") {
            Some(s) => s,
            None => return,
        };
        if let Some(v) = service.get("startAbilityTimeout").and_then(|v| v.as_u64()) {
            *self.start_ability_timeout.write().unwrap() = v as u32;
        }
    }

    pub fn get_multi_device_reminder_rules(&self) -> Option<HashMap<String, HashMap<String, Vec<crate::ReminderAffected>>>> {
        self.multi_device_reminder.read().unwrap().clone()
    }

    pub fn get_app_and_device_relation_map(&self) -> Option<HashMap<String, String>> {
        let json = self.get_config_json("/notificationService/appAndDeviceRelationMap")?;
        let service = json.get("notificationService")?;
        let map_obj = service.get("appAndDeviceRelationMap")?;
        let obj = map_obj.as_object()?;
        let mut map = HashMap::new();
        for (k, v) in obj.iter() {
            if let Some(s) = v.as_str() {
                map.insert(k.clone(), s.to_string());
            }
        }
        if map.is_empty() {
            return None;
        }
        Some(map)
    }

    pub fn check_api_compatibility(&self, _bundle: &crate::NotificationBundleOption) -> Result<bool, crate::ErrCode> { Ok(crate::bundle_manager::check_api_compatibility(_bundle)) }
    pub fn initial_enabled_for(_bundle_name: &str) -> bool { true }
    pub fn reminder_mode_for(&self, slot_type: &crate::SlotType) -> u32 {
        self.get_config_slot_reminder_mode_by_type(*slot_type)
    }
}

pub fn check_api_compatibility(bundle: &crate::NotificationBundleOption) -> bool {
    crate::bundle_manager::check_api_compatibility(bundle)
}

pub trait ConfigTrait: Send + Sync {
    fn is_bundle_clone_enabled(&self, bundle_name: &str) -> Result<bool, crate::ErrCode>;
}

impl ConfigTrait for NotificationConfigParse {
    fn is_bundle_clone_enabled(&self, _bundle_name: &str) -> Result<bool, crate::ErrCode> {
        Ok(false)
    }
}
