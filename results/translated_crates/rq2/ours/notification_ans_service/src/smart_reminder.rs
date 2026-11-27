pub use crate::*;

use crate::json_parser::Value as JsonValue;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

const DEVICE_TYPES: [&str; 5] = ["headset", "liteWearable", "wearable", "2in1", "tablet"];
const LOCK_FLAG: u32 = 1;

// Reminder rule struct
#[derive(Clone)]
pub struct ReminderAffected {
    pub status: String,
    pub affected_by: Vec<(String, String)>,
    pub reminder_flags: u32,
}

impl ReminderAffected {
    pub fn from_json(root: &JsonValue) -> Option<Self> {
        let obj = root.as_object()?;
        // Parse status (fallback to empty string if missing or invalid)
        let status = obj.get("status")
            .and_then(|v| v.as_str())
            .filter(|s| Self::valid_status_str(s))
            .unwrap_or("")
            .to_string();
        // Parse affected_by (skip missing/invalid entries, default to empty)
        let affected_by = obj.get("affectedBy")
            .and_then(|v| v.as_array())
            .map(|arr| {
                arr.iter().filter_map(|item| {
                    let item_obj = item.as_object()?;
                    let dev_type = item_obj.get("deviceType")?.as_str()?.to_string();
                    let st = item_obj.get("status")?.as_str()?.to_string();
                    if st.is_empty() {
                        return None;
                    }
                    if Self::valid_status_str(&st) {
                        Some((dev_type, st))
                    } else {
                        None
                    }
                }).collect::<Vec<_>>()
            })
            .unwrap_or_else(|| Vec::new());
        // Parse reminderFlags (only return None if missing or parse fails)
        let flags_str = obj.get("reminderFlags")?.as_str()?;
        let flags = crate::config::parse_reminder_flags_str(flags_str)?;
        Some(ReminderAffected {
            status,
            affected_by,
            reminder_flags: flags,
        })
    }

    fn valid_status_str(s: &str) -> bool {
        if s.is_empty() {
            return true;
        }
        for part in s.split('|') {
            if part.len() != crate::DATA_DEVICE_STATUS_SIZE {
                return false;
            }
            for ch in part.chars() {
                if ch != 'x' && ch != '0' && ch != '1' {
                    return false;
                }
            }
        }
        true
    }
}

// Trait to provide device status and switch checks (decoupling from preferences and distributed status)
pub trait DeviceStateProvider {
    fn get_device_status_bitset(&self, device_type: &str) -> u32;
    fn is_distributed_enabled(&self, device_type: &str) -> bool;
    fn is_app_distributed_enabled(&self, bundle_name: &str, uid: i32, device_type: &str) -> bool;
    fn is_smart_switch_on(&self, device_type: &str) -> bool;
    fn is_collaboration_allowed(&self, _config: &crate::config::NotificationConfigParse, _request: &crate::NotificationRequest) -> bool {
        true
    }
    fn is_privilege_message(&self, request: &crate::NotificationRequest) -> bool {
        request.slot_type == crate::SlotType::EMERGENCY_INFORMATION
            || (request.is_agent_notification && request.creator_uid < 1000)
    }
    fn is_subscriber_afford_consume(&self, device_type: &str, request: &crate::NotificationRequest) -> bool;
    fn is_distributed_enabled_by_slot(&self, slot_type: crate::SlotType, device_type: &str) -> bool;
    fn is_screen_locked(&self) -> bool { false }
}

pub struct SmartReminderCenter {
    pub current_reminder_methods: HashMap<crate::SlotType, u32>,
    pub rules: HashMap<String, HashMap<String, Vec<ReminderAffected>>>,
    pub status_provider: Box<dyn DeviceStateProvider>,
    config: std::sync::Arc<crate::config::NotificationConfigParse>,
}

impl SmartReminderCenter {
    pub fn new(config: std::sync::Arc<crate::config::NotificationConfigParse>, provider: Box<dyn DeviceStateProvider>) -> Self {
        let mut current_reminder_methods = HashMap::new();
        // Load default slot reminder flags from config (the cache)
        for slot_type in &[
            crate::SlotType::SOCIAL_COMMUNICATION,
            crate::SlotType::SERVICE_REMINDER,
            crate::SlotType::CONTENT_INFORMATION,
            crate::SlotType::OTHER,
            crate::SlotType::LIVE_VIEW,
            crate::SlotType::CUSTOMER_SERVICE,
            crate::SlotType::EMERGENCY_INFORMATION,
        ] {
            let flags = config.get_config_slot_reminder_mode_by_type(*slot_type);
            current_reminder_methods.insert(*slot_type, flags);
        }

        let rules = config.get_multi_device_reminder_rules().unwrap_or_default();

        Self {
            current_reminder_methods,
            rules,
            status_provider: provider,
            config,
        }
    }

    pub fn evaluate(&self, request: &mut crate::NotificationRequest) {
        // Retrieve default slot reminder flags
        let default_flags = self.current_reminder_methods.get(&request.slot_type).copied().unwrap_or(0);

        // Privilege message check
        if self.status_provider.is_privilege_message(request) {
            // Set current device flags to the request's existing flags.
            request.set_device_flags("current_device".to_string(), request.flags);
            return;
        }

        // Set baseline current device flags early, matching C++ defaultFlag assignment.
        request.set_device_flags("current_device".to_string(), default_flags);

        if !self.status_provider.is_collaboration_allowed(&self.config, request) {
            return;
        }

        let mut sync_devices = HashSet::new();
        let mut smart_devices = HashSet::new();
        let mut status_map: HashMap<String, u32> = HashMap::new();
        self.init_valid_devices(request, &mut sync_devices, &mut smart_devices,
                                &mut status_map);

        if sync_devices.len() <= 1 {
            request.set_device_flags("current_device".to_string(), default_flags);
            return;
        }

        for (device_type, reminder_filter_device) in &self.rules {
            self.handle_reminder_methods(
                device_type,
                reminder_filter_device,
                request,
                &sync_devices,
                &smart_devices,
                default_flags,
                &status_map,
            );
        }
    }

    fn init_valid_devices(
        &self,
        request: &mut crate::NotificationRequest,
        sync_devices: &mut HashSet<String>,
        smart_devices: &mut HashSet<String>,
        status_map: &mut HashMap<String, u32>,
    ) {
        // Always add current device
        sync_devices.insert("current_device".to_string());
        smart_devices.insert("current_device".to_string());
        let mut status = self.status_provider.get_device_status_bitset("current_device");
        let screen_locked = self.status_provider.is_screen_locked();
        if screen_locked {
            status &= !(1 << LOCK_FLAG);
        } else {
            status |= 1 << LOCK_FLAG;
        }
        status_map.insert("current_device".to_string(), status);

        let device_types = DEVICE_TYPES;
        for &device_type in &device_types {
            // Skip PC/PAD devices (2in1/tablet) unless ALL_SCENARIO_COLLABORATION
            if device_type == "2in1" || device_type == "tablet" {
                continue;
            }
            // Subscriber affordability check
            let afford_consume = self.status_provider.is_subscriber_afford_consume(device_type, request);
            if !afford_consume {
                continue;
            }


            let query_device = if device_type == "wearable" { "litewearable" } else { device_type };
            let status = self.status_provider.get_device_status_bitset(device_type);
            status_map.insert(device_type.to_string(), status);

            // Add device status to request (for logging)
            request.add_device_status(device_type.to_string(), format!("{:04b}", status));

            if request.slot_type == crate::SlotType::LIVE_VIEW {
                // Check distributed enabled by slot
                let is_enable = self.status_provider.is_distributed_enabled_by_slot(request.slot_type, query_device);
                if !is_enable {
                    continue;
                }
                sync_devices.insert(device_type.to_string());
                smart_devices.insert(device_type.to_string());
                request.control_flags |= crate::CONTROL_BY_SMART_REMINDER;
            } else {
                if request.slot_type != crate::SlotType::SOCIAL_COMMUNICATION &&
                    request.slot_type != crate::SlotType::SERVICE_REMINDER &&
                    request.slot_type != crate::SlotType::CUSTOMER_SERVICE {
                    continue;
                }
                // Use switch evaluation
                let distributed_switch = self.status_provider.is_distributed_enabled(device_type);
                if !distributed_switch {
                    continue;
                }
                let app_switch = self.status_provider.is_app_distributed_enabled(
                    &request.owner_bundle_name,
                    request.owner_uid,
                    device_type,
                );
                if !app_switch {
                    continue;
                }

                let smart_switch = self.status_provider.is_smart_switch_on(device_type);
                if smart_switch {
                    sync_devices.insert(device_type.to_string());
                    smart_devices.insert(device_type.to_string());
                    request.control_flags |= crate::CONTROL_BY_SMART_REMINDER;
                } else {
                    sync_devices.insert(device_type.to_string());
                }
            }
        }
    }

    fn handle_reminder_methods(
        &self,
        device_type: &str,
        reminder_filter_device: &HashMap<String, Vec<ReminderAffected>>,
        request: &mut crate::NotificationRequest,
        sync_devices: &HashSet<String>,
        smart_devices: &HashSet<String>,
        default_flags: u32,
        status_map: &HashMap<String, u32>,
    ) {
        if !sync_devices.contains(device_type) {
            return;
        }

        // VOIP classification handling
        if request.classification == "voip" && device_type == "current_device" {
            return;
        }

        // Determine if this device is smart or default flags
        if !smart_devices.contains(device_type) {
            request.set_device_flags(device_type.to_string(), default_flags);
            return;
        }
        if device_type == "current_device" && smart_devices.len() <= 1 {
            request.set_device_flags(device_type.to_string(), default_flags);
            return;
        }

        // Retrieve matching rules for this request
        let rules = self.get_reminder_affecteds(reminder_filter_device, request);
        if rules.is_empty() {
            return;
        }

        let bit_status = match status_map.get(device_type) {
            Some(&s) => s,
            None => {
                return;
            }
        };

        for rule in &rules {
            if !Self::compare_status(&rule.status, bit_status) {
                continue;
            }
            if rule.affected_by.is_empty() {
                request.set_device_flags(device_type.to_string(), rule.reminder_flags);
                return;
            } else {
                let matched = self.handle_affected_reminder(device_type, rule, smart_devices, status_map);
                if matched {
                    request.set_device_flags(device_type.to_string(), rule.reminder_flags);
                    return;
                }
            }
        }
    }

    fn get_reminder_affecteds(
        &self,
        reminder_filter_device: &HashMap<String, Vec<ReminderAffected>>,
        request: &crate::NotificationRequest,
    ) -> Vec<ReminderAffected> {
        let slot_type_int = Self::slot_type_to_int(request.slot_type);
        let slot_type_str = slot_type_int.to_string();
        let content_type_str = (request.content_type as i32).to_string();
        let content_type_combination = format!("{}#{}", slot_type_str, content_type_str);
        let type_code_combination = format!("{}#{}", content_type_combination, request.live_view_type_code);

        if let Some(v) = reminder_filter_device.get(&type_code_combination) {
            return v.iter().cloned().collect();
        }
        if let Some(v) = reminder_filter_device.get(&content_type_combination) {
            return v.iter().cloned().collect();
        }
        if let Some(v) = reminder_filter_device.get(&slot_type_str) {
            return v.iter().cloned().collect();
        }
        Vec::new()
    }

    fn handle_affected_reminder(
        &self,
        device_type: &str,
        rule: &ReminderAffected,
        smart_devices: &HashSet<String>,
        status_map: &HashMap<String, u32>,
    ) -> bool {
        for (affected_device, _affected_status) in &rule.affected_by {
            if !smart_devices.contains(affected_device) {
                return false;
            }
            let affected_bit_status = match status_map.get(affected_device) {
                Some(&s) => s,
                None => return false,
            };
            if !Self::compare_status(_affected_status, affected_bit_status) {
                return false;
            }
        }
        true
    }

    pub fn compare_status(status: &str, bit_status: u32) -> bool {
        if status.is_empty() {
            return true;
        }
        let mut status_patterns: Vec<&str> = status.split('|').collect();
        for pattern in status_patterns {
            if pattern.len() != crate::DATA_DEVICE_STATUS_SIZE {
                continue;
            }
            let reversed: String = pattern.chars().rev().collect();
            let mut matched = true;
            for (i, ch) in reversed.char_indices() {
                if ch == 'x' {
                    continue;
                }
                if ch == '0' && (bit_status & (1 << i)) != 0 {
                    matched = false;
                    break;
                }
                if ch == '1' && (bit_status & (1 << i)) == 0 {
                    matched = false;
                    break;
                }
            }
            if matched {
                return true;
            }
        }
        false
    }

    fn slot_type_to_int(slot_type: crate::SlotType) -> i32 {
        match slot_type {
            crate::SlotType::SOCIAL_COMMUNICATION => 0,
            crate::SlotType::SERVICE_REMINDER => 1,
            crate::SlotType::CONTENT_INFORMATION => 2,
            crate::SlotType::OTHER => 3,
            crate::SlotType::LIVE_VIEW => 4,
            crate::SlotType::CUSTOMER_SERVICE => 5,
            crate::SlotType::EMERGENCY_INFORMATION => 6,
        }
    }
}

// Simple DeviceStateProvider implementation for testing (always returns false/0)
pub struct DefaultDeviceStateProvider;

impl DeviceStateProvider for DefaultDeviceStateProvider {
    fn get_device_status_bitset(&self, _device_type: &str) -> u32 { 0 }
    fn is_distributed_enabled(&self, _device_type: &str) -> bool { false }
    fn is_app_distributed_enabled(&self, _bundle_name: &str, _uid: i32, _device_type: &str) -> bool { false }
    fn is_smart_switch_on(&self, _device_type: &str) -> bool { false }
    fn is_collaboration_allowed(&self, _config: &crate::config::NotificationConfigParse, _request: &crate::NotificationRequest) -> bool { false }
    fn is_subscriber_afford_consume(&self, _device_type: &str, _request: &crate::NotificationRequest) -> bool { false }
    fn is_distributed_enabled_by_slot(&self, _slot_type: crate::SlotType, _device_type: &str) -> bool { false }
    fn is_screen_locked(&self) -> bool { false }
}

pub fn create_smart_reminder_center(
    prefs: std::sync::Arc<crate::preferences::NotificationPreferences>,
    sub_mgr: std::sync::Arc<crate::subscriber::SubscriberManager>,
    config: std::sync::Arc<crate::config::NotificationConfigParse>,
    device_status: Box<dyn DeviceStatusProvider>,
) -> SmartReminderCenter {
    let provider = Box::new(ServiceDeviceStateProvider::new(prefs, sub_mgr, std::sync::Arc::clone(&config), device_status));
    SmartReminderCenter::new(config, provider)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    struct MockDeviceStatusProvider;
    impl DeviceStatusProvider for MockDeviceStatusProvider {
        fn get_device_status(&self, _device_type: &str) -> u32 { 0 }
    }

    #[test]
    fn test_evaluate_default() {
        // Simple test to verify creation and evaluate does not panic
        let prefs = Arc::new(crate::preferences::NotificationPreferences::new(Box::new(crate::preferences::MockDatabase::new())).unwrap());
        let sub_mgr = Arc::new(crate::subscriber::SubscriberManager {
            subscriber_list: std::sync::Mutex::new(Vec::new()),
            on_subscriber_add_callback: std::sync::Mutex::new(None),
        });
        let config = Arc::new(crate::config::NotificationConfigParse::default());
        let device_status = Box::new(MockDeviceStatusProvider);
        let center = create_smart_reminder_center(prefs, sub_mgr, config, device_status);
        let mut request = crate::NotificationRequest::default();
        request.slot_type = crate::SlotType::SOCIAL_COMMUNICATION;
        center.evaluate(&mut request);
        // Just ensure it doesn't crash
    }
}

pub trait DeviceStatusProvider: Send + Sync {
    fn get_device_status(&self, device_type: &str) -> u32;
}

pub struct DefaultDeviceStatusProvider {
    status_map: std::collections::HashMap<String, u32>,
}

impl DefaultDeviceStatusProvider {
    pub fn new() -> Self {
        Self { status_map: std::collections::HashMap::new() }
    }

    pub fn set(&mut self, device: String, status: u32) {
        self.status_map.insert(device, status);
    }
}

impl DeviceStatusProvider for DefaultDeviceStatusProvider {
    fn get_device_status(&self, device_type: &str) -> u32 {
        self.status_map.get(device_type).copied().unwrap_or(0)
    }
}

// Real DeviceStateProvider that queries NotificationPreferences, SubscriberManager, config, and device status
pub struct ServiceDeviceStateProvider {
    prefs: std::sync::Arc<crate::preferences::NotificationPreferences>,
    sub_mgr: std::sync::Arc<crate::subscriber::SubscriberManager>,
    config: std::sync::Arc<crate::config::NotificationConfigParse>,
    device_status: Box<dyn DeviceStatusProvider>,
}

impl ServiceDeviceStateProvider {
    pub fn new(
        prefs: std::sync::Arc<crate::preferences::NotificationPreferences>,
        sub_mgr: std::sync::Arc<crate::subscriber::SubscriberManager>,
        config: std::sync::Arc<crate::config::NotificationConfigParse>,
        device_status: Box<dyn DeviceStatusProvider>,
    ) -> Self {
        Self { prefs, sub_mgr, config, device_status }
    }
}

fn map_device_type(device_type: &str) -> &str {
    if device_type == "wearable" { "litewearable" } else { device_type }
}

impl DeviceStateProvider for ServiceDeviceStateProvider {
    fn get_device_status_bitset(&self, device_type: &str) -> u32 {
        self.device_status.get_device_status(device_type)
    }

    fn is_distributed_enabled(&self, device_type: &str) -> bool {
        if device_type != "wearable" && device_type != "litewearable" {
            return true;
        }
        match self.prefs.is_distributed_enabled_state("litewearable") {
            Ok(state) => {
                state == crate::preferences::SwitchState::SystemDefaultOn
                    || state == crate::preferences::SwitchState::UserModifiedOn
            }
            Err(_) => false,
        }
    }

    fn is_app_distributed_enabled(&self, bundle_name: &str, uid: i32, device_type: &str) -> bool {
        let mapped = map_device_type(device_type);
        let bundle_opt = crate::NotificationBundleOption {
            bundle_name: bundle_name.to_string(),
            uid,
            instance_key: String::new(),
        };
        let user_id = crate::os_account_helper::get_os_account_local_id_from_uid(uid).unwrap_or(100);
        let default_enabled = crate::bundle_manager::check_api_compatibility(&bundle_opt);
        self.prefs.get_distributed_enabled(&bundle_opt, mapped, user_id, default_enabled).unwrap_or(false)
    }

    fn is_smart_switch_on(&self, device_type: &str) -> bool {
        let mapped = map_device_type(device_type);
        self.prefs.is_smart_reminder_enabled(mapped).unwrap_or(false)
    }

    fn is_collaboration_allowed(&self, _config: &crate::config::NotificationConfigParse, request: &crate::NotificationRequest) -> bool {
        if !request.is_system_app { return true; }
        if request.is_not_distributed { return false; }
        if request.is_force_distributed { return true; }
        !(&*self.config).is_in_collaboration_filter(&request.owner_bundle_name, request.creator_uid)
    }

    fn is_privilege_message(&self, request: &crate::NotificationRequest) -> bool {
        request.slot_type == crate::SlotType::EMERGENCY_INFORMATION
            || (request.is_agent_notification && request.creator_uid < 1000)
    }

    fn is_subscriber_afford_consume(&self, device_type: &str, request: &crate::NotificationRequest) -> bool {
        self.sub_mgr.is_device_type_afford_consume(device_type, request)
    }

    fn is_distributed_enabled_by_slot(&self, slot_type: crate::SlotType, device_type: &str) -> bool {
        let mapped = map_device_type(device_type);
        self.prefs.is_distributed_enabled_by_slot(slot_type, mapped).unwrap_or(false)
    }
    fn is_screen_locked(&self) -> bool { false }
}
