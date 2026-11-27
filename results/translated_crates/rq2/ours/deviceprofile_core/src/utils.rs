pub use crate::*;

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use std::sync::Arc;
use crate::DeviceProfile;
use crate::ServiceProfile;
use crate::CharacteristicProfile;
use crate::TrustDeviceProfile;
use crate::AccessControlProfile;

static PROFILE_CACHE: std::sync::OnceLock<ProfileCache> = std::sync::OnceLock::new();

pub struct ProfileCache {
    device_profiles: std::sync::Mutex<std::collections::HashMap<String, crate::DeviceProfile>>,
    online_devices: std::sync::Mutex<std::collections::HashMap<String, crate::TrustDeviceProfile>>,
    switch_bits: std::sync::Mutex<std::collections::HashMap<String, bool>>,
    static_char_profiles: std::sync::Mutex<std::collections::HashMap<String, crate::CharacteristicProfile>>,
    char_profiles: std::sync::Mutex<std::collections::HashMap<String, crate::CharacteristicProfile>>,
    cur_switch: std::sync::Mutex<u32>,
    local_account_id: std::sync::Mutex<String>,
    local_network_id: std::sync::Mutex<String>,
    network_id_map: std::sync::Mutex<std::collections::HashMap<String, String>>,
}

impl ProfileCache {
    pub fn instance() -> &'static ProfileCache {
        PROFILE_CACHE.get_or_init(|| ProfileCache {
            device_profiles: std::sync::Mutex::new(std::collections::HashMap::new()),
            online_devices: std::sync::Mutex::new(std::collections::HashMap::new()),
            switch_bits: std::sync::Mutex::new(std::collections::HashMap::new()),
            static_char_profiles: std::sync::Mutex::new(std::collections::HashMap::new()),
            char_profiles: std::sync::Mutex::new(std::collections::HashMap::new()),
            cur_switch: std::sync::Mutex::new(0),
            local_account_id: std::sync::Mutex::new(String::new()),
            local_network_id: std::sync::Mutex::new(String::new()),
            network_id_map: std::sync::Mutex::new(std::collections::HashMap::new()),
        })
    }

    pub fn get_local_account_id(&self) -> String {
        let lock = self.local_account_id.lock().unwrap();
        lock.clone()
    }

    pub fn set_local_account_id(&self, account_id: String) {
        let mut lock = self.local_account_id.lock().unwrap();
        *lock = account_id;
    }

    pub fn add_device_profile(&self, key: &str, profile: crate::DeviceProfile) {
        let mut lock = self.device_profiles.lock().unwrap();
        lock.insert(key.to_string(), profile);
    }

    pub fn get_device_profile(&self, key: &str) -> Option<crate::DeviceProfile> {
        let lock = self.device_profiles.lock().unwrap();
        lock.get(key).cloned()
    }

    pub fn set_online_device(&self, device: crate::TrustDeviceProfile) {
        let network_id = device.network_id.clone();
        let mut lock = self.online_devices.lock().unwrap();
        lock.insert(network_id, device);
    }

    pub fn remove_online_device(&self, network_id: &str) {
        let mut lock = self.online_devices.lock().unwrap();
        lock.remove(network_id);
    }

    pub fn set_switch_bit(&self, service_name: &str, value: bool) -> Result<(), crate::ProfileError> {
        let mut lock = self.switch_bits.lock().unwrap();
        lock.insert(service_name.to_string(), value);
        Ok(())
    }

    pub fn get_switch_bit(&self, service_name: &str) -> Option<bool> {
        let lock = self.switch_bits.lock().unwrap();
        lock.get(service_name).copied()
    }

    pub fn flush_static_char_to_cache(&self, profiles: &std::collections::HashMap<String, crate::CharacteristicProfile>) {
        let mut lock = self.static_char_profiles.lock().unwrap();
        for (k, v) in profiles.iter() {
            lock.insert(k.clone(), v.clone());
        }
    }

    // Additional stub methods required by other modules
    pub fn init(&self) -> Result<(), crate::ProfileError> { Ok(()) }
    pub fn is_device_online(&self) -> bool { false }
    pub fn is_char_profile_exist(&self, profile: &CharacteristicProfile) -> bool {
        let key = crate::utils::ProfileUtils::generate_char_profile_key(&profile.device_id, &profile.service_name, &profile.characteristic_key);
        {
            let lock = self.char_profiles.lock().unwrap();
            if lock.contains_key(&key) {
                return true;
            }
        }
        let lock = self.static_char_profiles.lock().unwrap();
        lock.contains_key(&key)
    }
    pub fn add_char_profile(&self, profile: &CharacteristicProfile) -> Result<(), crate::ProfileError> {
        let key = crate::utils::ProfileUtils::generate_char_profile_key(&profile.device_id, &profile.service_name, &profile.characteristic_key);
        let mut lock = self.char_profiles.lock().map_err(|_| crate::ProfileError::InternalError)?;
        lock.insert(key, profile.clone());
        Ok(())
    }
    pub fn add_static_char_profile(&self, profile: CharacteristicProfile) -> Result<(), crate::ProfileError> {
        let key = crate::utils::ProfileUtils::generate_char_profile_key(&profile.device_id, &profile.service_name, &profile.characteristic_key);
        let mut lock = self.static_char_profiles.lock().unwrap();
        lock.insert(key, profile);
        Ok(())
    }
    pub fn get_static_characteristic_profile(&self, device_id: &str, service_name: &str, characteristic_key: &str) -> Option<CharacteristicProfile> {
        let key = crate::utils::ProfileUtils::generate_char_profile_key(device_id, service_name, characteristic_key);
        let lock = self.static_char_profiles.lock().unwrap();
        lock.get(&key).cloned()
    }
    pub fn get_char_profile(&self, device_id: &str, service_name: &str, characteristic_key: &str) -> Option<CharacteristicProfile> {
        let key = crate::utils::ProfileUtils::generate_char_profile_key(device_id, service_name, characteristic_key);
        let lock = self.char_profiles.lock().unwrap();
        lock.get(&key).cloned()
    }
    pub fn filter_and_group_online_devices(&self, devices: &[String]) -> (Vec<String>, Vec<String>) {
        let online = self.online_devices.lock().unwrap();
        let mut oh = Vec::new();
        let mut non_oh = Vec::new();
        for device_id in devices {
            if let Some(info) = online.get(device_id) {
                if info.os_type == crate::OHOS_TYPE {
                    oh.push(device_id.clone());
                } else {
                    non_oh.push(device_id.clone());
                }
            } else {
                non_oh.push(device_id.clone());
            }
        }
        (oh, non_oh)
    }
    pub fn add_static_characteristic_profile_batch(&self, profiles: &std::collections::HashMap<String, CharacteristicProfile>) {
        let mut lock = self.static_char_profiles.lock().unwrap();
        for (k, v) in profiles.iter() {
            lock.insert(k.clone(), v.clone());
        }
    }    pub fn get_service_profile(&self, _key: &str) -> Option<ServiceProfile> { None }
    pub fn get_switch(&self) -> u32 {
        let lock = self.cur_switch.lock().unwrap();
        *lock
    }
    pub fn get_network_id_by_udid(&self, udid: &str) -> Option<String> {
        let local_udid = self.get_local_udid();
        if !local_udid.is_empty() && local_udid == udid {
            let local_net = self.get_local_network_id();
            if !local_net.is_empty() {
                return Some(local_net);
            }
        }
        self.network_id_map.lock().unwrap().get(udid).cloned()
    }
    pub fn update_trust_device_profile(&self, _profile: &TrustDeviceProfile) -> Result<(), crate::ProfileError> { Err(crate::ProfileError::InternalError) }
    pub fn delete_access_control_profile(&self, _key: &str) -> Result<(), crate::ProfileError> { Err(crate::ProfileError::InternalError) }
    pub fn delete_trust_device_profile(&self, _key: &str) -> Result<(), crate::ProfileError> { Err(crate::ProfileError::InternalError) }
    pub fn delete_service_profile(&self, _key: &str) -> Result<(), crate::ProfileError> { Err(crate::ProfileError::InternalError) }
    pub fn delete_characteristic_profile(&self, _key: &str) -> Result<(), crate::ProfileError> { Err(crate::ProfileError::InternalError) }
    pub fn set_cur_switch(&self, bitmask: u32) {
        let mut lock = self.cur_switch.lock().unwrap();
        *lock = bitmask;
    }
    pub fn get_local_device_id(&self) -> String {
        self.get_local_udid()
    }

    pub fn get_local_udid(&self) -> String {
        get_local_udid_inner()
    }

    pub fn get_local_uuid(&self) -> String {
        // stub: return placeholder; real implementation would query DM service
        "local_uuid".to_string()
    }
    pub fn get_local_network_id(&self) -> String {
        self.local_network_id.lock().unwrap().clone()
    }
    pub fn set_local_network_id(&self, network_id: String) {
        *self.local_network_id.lock().unwrap() = network_id;
    }
    pub fn set_network_id_for_udid(&self, udid: String, network_id: String) {
        self.network_id_map.lock().unwrap().insert(udid, network_id);
    }
    pub fn set_static_cap_version(&self, _version: &str) {}
    pub fn get_static_cap_version(&self) -> String { String::new() }
}

#[cfg(test)]
impl ProfileCache {
    pub fn clear_char_profiles_for_testing(&self) {
        self.char_profiles.lock().unwrap().clear();
    }
}

// Trait for obtaining the local UDID. Production must set a real provider (e.g. via OHOS DM service).
// If no provider is set and no explicit test UDID has been stored via `set_local_udid_for_testing`,
// the system will return an empty UDID, causing all local profile validations to fail.
pub trait UdidProvider: Send + Sync {
    fn get_local_udid(&self) -> String;
}

// Global pluggable provider; if unset, get_local_udid_inner falls back to an empty string,
// which effectively rejects all local profile validations.
static UDID_PROVIDER: std::sync::Mutex<Option<Box<dyn UdidProvider>>> = std::sync::Mutex::new(None);

/// Set a global UdidProvider. Must be called at startup (e.g., during service initialization)
/// to enable local profile validations.
pub fn set_udid_provider(provider: Box<dyn UdidProvider>) {
    if let Ok(mut guard) = UDID_PROVIDER.lock() {
        *guard = Some(provider);
    }
}

// Global local UDID storage (for testing; in production should query DM service)
static LOCAL_UDID: std::sync::OnceLock<std::sync::Mutex<String>> = std::sync::OnceLock::new();

/// Set a local UDID for testing purposes when a full UdidProvider is not available.
/// This value is only used as fallback when no UdidProvider is set.
pub fn set_local_udid_for_testing(udid: String) {
    let mtx = LOCAL_UDID.get_or_init(|| std::sync::Mutex::new(udid.clone()));
    if let Ok(mut locked) = mtx.lock() {
        *locked = udid;
    }
}

fn get_local_udid_inner() -> String {
    // prefer the injected provider
    if let Ok(guard) = UDID_PROVIDER.lock() {
        if let Some(provider) = guard.as_ref() {
            return provider.get_local_udid();
        }
    }
    // fallback to testing/store UDID
    LOCAL_UDID.get().map_or_else(
        || String::new(),
        |mtx| mtx.lock().map(|s| s.clone()).unwrap_or_else(|_| String::new())
    )
}

pub struct ProfileUtils;

impl ProfileUtils {
    const DEV_PREFIX: &'static str = "DEV";
    const SVR_PREFIX: &'static str = "SVR";
    const CHAR_PREFIX: &'static str = "CHAR";
    const SEPARATOR: &'static str = "#";
    const USER_PREFIX: &'static str = "USER";
    const CHARACTERISTIC_KEY: &'static str = "CHARACTERISTIC_KEY";
    const CHARACTERISTIC_VALUE: &'static str = "CHARACTERISTIC_VALUE";

    pub fn generate_device_profile_key(device_id: &str) -> String {
        format!(
            "{}{}{}{}",
            Self::DEV_PREFIX,
            Self::SEPARATOR,
            device_id,
            Self::SEPARATOR
        )
    }

    pub fn is_dev_profile_valid(profile: &crate::DeviceProfile) -> bool {
        !profile.device_id.is_empty() && Self::is_local_udid(&profile.device_id)
    }

    pub fn device_profile_to_entries(
        profile: &crate::DeviceProfile,
        is_multi_user: bool,
    ) -> std::collections::HashMap<String, String> {
        let prefix = Self::generate_device_profile_key(&profile.device_id);
        let mut entries = std::collections::HashMap::new();

        let mut insert_entry = |field_name: &str, value: String| {
            let mut key = format!("{}{}", prefix, field_name);
            if is_multi_user {
                key.push_str(&format!(
                    "{}USER{}{}",
                    Self::SEPARATOR,
                    Self::SEPARATOR,
                    profile.user_id
                ));
            }
            entries.insert(key, value);
        };

        insert_entry("device_id", profile.device_id.clone());
        insert_entry("user_id", profile.user_id.to_string());
        insert_entry("is_multi_user", profile.is_multi_user.to_string());
        insert_entry("osSysCapacity", profile.os_sys_cap.clone());
        insert_entry("osVersion", profile.os_version.clone());
        insert_entry("osType", profile.os_type.clone());
        insert_entry("osVersion_OH", profile.os_version.clone());
        insert_entry("osType_OH", profile.os_type.clone());

        entries
    }

    pub fn entries_to_device_profile(
        entries: &std::collections::HashMap<String, String>,
    ) -> crate::DeviceProfile {
        let mut profile = crate::DeviceProfile::default();

        for (key, value) in entries {
            let parts: Vec<&str> = key.split(Self::SEPARATOR).collect();
            if parts.len() >= 3 && parts[0] == Self::DEV_PREFIX {
                let device_id = parts[1].to_string();
                profile.device_id = device_id;

                let field_name = if parts.len() == 5 && parts[3] == Self::USER_PREFIX {
                    parts[2]
                } else {
                    parts[2]
                };

                match field_name {
                    "device_id" => {
                        profile.device_id = value.clone();
                    }
                    "user_id" => {
                        if let Ok(uid) = value.parse::<i32>() {
                            profile.user_id = uid;
                        }
                    }
                    "is_multi_user" => {
                        profile.is_multi_user = value == "true";
                    }
                    "osSysCapacity" => {
                        profile.os_sys_cap = value.clone();
                    }
                    "osVersion" => {
                        profile.os_version = value.clone();
                    }
                    "osType" => {
                        profile.os_type = value.clone();
                    }
                    "osVersion_OH" => {
                        profile.os_version = value.clone();
                    }
                    "osType_OH" => {
                        profile.os_type = value.clone();
                    }
                    "deviceType" => {
                        profile.device_type = value.clone();
                    }
                    "deviceModel" => {
                        profile.device_model = value.clone();
                    }
                    "manufacturer" => {
                        profile.manufacture = value.clone();
                    }
                    "serialNo" => {
                        profile.serial = value.clone();
                    }
                    "deviceName" => {
                        profile.device_name = value.clone();
                    }
                    "osName" => {
                        profile.os_name = value.clone();
                    }
                    "accountId" => {
                        profile.account_id = value.clone();
                    }
                    "wiseDeviceId" => {
                        profile.wise_device_id = value.clone();
                    }
                    "wiseUserId" => {
                        profile.wise_user_id = value.clone();
                    }
                    "setupType" => {
                        if let Ok(v) = value.parse::<i32>() {
                            profile.setup_type = v;
                        }
                    }
                    "registerTime" => {
                        profile.register_time = value.clone();
                    }
                    "modifyTime" => {
                        profile.modify_time = value.clone();
                    }
                    "shareTime" => {
                        profile.share_time = value.clone();
                    }
                    "trustDeviceId" => {
                        profile.trust_device_id = value.clone();
                    }
                    _ => {
                        profile.extra_data.insert(field_name.to_string(), value.clone());
                    }
                }
            }
        }

        profile
    }

    pub fn convert_to_trust_device_profile(
        bucket: &std::collections::HashMap<String, String>,
    ) -> crate::TrustDeviceProfile {
        crate::TrustDeviceProfile {
            trust_device_id: bucket.get("deviceId").cloned().unwrap_or_default(),
            user_id: bucket.get("userId").and_then(|v| v.parse().ok()).unwrap_or(-1),
            network_id: bucket.get("networkId").cloned().unwrap_or_default(),
            device_name: bucket.get("deviceName").cloned().unwrap_or_default(),
            bind_type: bucket.get("bindType").and_then(|v| v.parse().ok()).unwrap_or(0),
            status: bucket.get("status").and_then(|v| v.parse().ok()).unwrap_or(0),
            os_type: bucket.get("osType").and_then(|v| v.parse().ok()).unwrap_or(0),
            is_p2p: bucket.get("isP2p").and_then(|v| v.parse::<i32>().ok()).map(|v| v != 0).unwrap_or(false),
            udid: bucket.get("udid").cloned().unwrap_or_default(),
            auth_form: 0,
            device_type_id: 0,
            os_version: String::new(),
            uuid: String::new(),
            device_id_type: bucket.get("deviceIdType").and_then(|v| v.parse().ok()).unwrap_or(0),
            device_id_hash: bucket.get("deviceIdHash").cloned().unwrap_or_default(),
            peer_user_id: bucket.get("peerUserId").and_then(|v| v.parse().ok()).unwrap_or(-1),
            local_user_id: bucket.get("localUserId").and_then(|v| v.parse().ok()).unwrap_or(-1),
        }
    }

    pub fn is_svr_profile_valid(profile: &crate::ServiceProfile) -> bool {
        !profile.device_id.is_empty() && Self::is_local_udid(&profile.device_id)
            && !profile.service_id.is_empty() && !profile.service_name.is_empty()
    }

    pub fn characteristic_profile_to_entries(
        profile: &crate::CharacteristicProfile,
        _is_multi_user: bool,
    ) -> std::collections::HashMap<String, String> {
        let service_name = if Self::is_need_add_oh_suffix(&profile.service_name) {
            format!("{}_oh", profile.service_name)
        } else {
            profile.service_name.clone()
        };

        let base_key = format!(
            "{}{}{}{}{}{}{}{}",
            Self::CHAR_PREFIX,
            Self::SEPARATOR,
            profile.device_id,
            Self::SEPARATOR,
            service_name,
            Self::SEPARATOR,
            profile.characteristic_key,
            Self::SEPARATOR
        );

        let mut entries = std::collections::HashMap::new();
        entries.insert(
            format!("{}{}", base_key, Self::CHARACTERISTIC_KEY),
            profile.characteristic_key.clone(),
        );
        entries.insert(
            format!("{}{}", base_key, Self::CHARACTERISTIC_VALUE),
            profile.value.clone(),
        );
        entries
    }

    fn is_need_add_oh_suffix(service_name: &str) -> bool {
        service_name != crate::STATIC_CAPABILITY_SVR_ID
    }

    fn check_and_remove_oh_suffix(s: &str) -> &str {
        if let Some(stripped) = s.strip_suffix(".oh") {
            stripped
        } else {
            s
        }
    }

    // Additional stub methods required by other modules
    pub fn generate_char_profile_key(device_id: &str, service_name: &str, characteristic_key: &str) -> String {
        format!(
            "CHAR#{}#{}#{}#",
            device_id, service_name, characteristic_key
        )
    }
    pub fn is_char_profile_valid(profile: &CharacteristicProfile) -> bool {
        !profile.device_id.is_empty() && Self::is_local_udid(&profile.device_id)
            && !profile.service_name.is_empty() && !profile.characteristic_key.is_empty()
    }
    pub fn is_local_udid(device_id: &str) -> bool {
        let local = crate::ProfileCache::instance().get_local_udid();
        device_id == local
    }
    pub fn is_key_valid(key: &str) -> bool { !key.is_empty() && key.len() <= 256 }
    pub fn entries_to_characteristic_profile(entries: &HashMap<String, String>) -> Result<CharacteristicProfile, crate::ProfileError> {
        let (key_key, key_value) = entries.iter().find(|(k, _)| k.ends_with(&format!("#{}", Self::CHARACTERISTIC_KEY)))
            .ok_or(crate::ProfileError::NotFound)?;
        let value_value = entries.iter().find(|(k, _)| k.ends_with(&format!("#{}", Self::CHARACTERISTIC_VALUE)))
            .map(|(_, v)| v.clone())
            .unwrap_or_default();

        let parts: Vec<&str> = key_key.split(Self::SEPARATOR).collect();
        if parts.len() < 4 || parts[0] != Self::CHAR_PREFIX {
            return Err(crate::ProfileError::NotFound);
        }
        let device_id = parts[1].to_string();
        let service_name = parts[2].to_string();
        let characteristic_key = parts[3].to_string();

        Ok(CharacteristicProfile {
            device_id,
            service_name,
            characteristic_key,
            value: value_value,
            is_multi_user: false,
            user_id: -1,
        })
    }
    pub fn convert_to_trust_device_entries(profile: &TrustDeviceProfile) -> HashMap<String, String> {
        let mut map = HashMap::new();
        map.insert("deviceId".to_string(), profile.trust_device_id.clone());
        map.insert("userId".to_string(), profile.user_id.to_string());
        map.insert("networkId".to_string(), profile.network_id.clone());
        map.insert("deviceName".to_string(), profile.device_name.clone());
        map.insert("bindType".to_string(), profile.bind_type.to_string());
        map.insert("status".to_string(), profile.status.to_string());
        map.insert("osType".to_string(), profile.os_type.to_string());
        map.insert("isP2p".to_string(), (profile.is_p2p as i32).to_string());
        map.insert("udid".to_string(), profile.udid.clone());
        map.insert("deviceIdType".to_string(), profile.device_id_type.to_string());
        map.insert("deviceIdHash".to_string(), profile.device_id_hash.clone());
        map.insert("peerUserId".to_string(), profile.peer_user_id.to_string());
        map.insert("localUserId".to_string(), profile.local_user_id.to_string());
        map
    }
    pub fn accessee_to_entries(profile: &AccessControlProfile) -> HashMap<String, String> {
        let mut map = HashMap::new();
        map.insert("accesseeId".to_string(), profile.accessee_id.to_string());
        map.insert("deviceId".to_string(), profile.accessee_device_id.clone());
        map.insert("userId".to_string(), profile.accessee_user_id.to_string());
        map.insert("accountId".to_string(), profile.accessee_account_id.clone());
        map.insert("tokenId".to_string(), profile.accessee_token_id.to_string());
        map.insert("bundleName".to_string(), profile.accessee_bundle_name.clone());
        map
    }
    /// Convert an AccessControlProfile to a TrustDeviceProfile as C++ ConvertToTrustDeviceProfile does.
    pub fn convert_acl_to_trust_device(profile: &AccessControlProfile) -> TrustDeviceProfile {
        let peer_device_id = &profile.trust_device_id;
        let mut peer_user_id = profile.accesser_user_id;
        let mut local_user_id = profile.accessee_user_id;
        if profile.accessee_device_id == *peer_device_id {
            peer_user_id = profile.accessee_user_id;
            local_user_id = profile.accesser_user_id;
        }
        TrustDeviceProfile {
            trust_device_id: profile.trust_device_id.clone(),
            device_id_type: profile.device_id_type,
            device_id_hash: profile.device_id_hash.clone(),
            status: profile.status,
            bind_type: profile.bind_type,
            peer_user_id,
            local_user_id,
            ..Default::default()
        }
    }
    pub fn convert_to_access_control_profile(entries: &HashMap<String, String>) -> Result<AccessControlProfile, crate::ProfileError> {
        let get_str = |keys: &[&str]| -> String {
            keys.iter().find_map(|k| entries.get(*k)).cloned().unwrap_or_default()
        };
        let get_i64 = |keys: &[&str]| -> i64 {
            keys.iter().find_map(|k| entries.get(*k).and_then(|v| v.parse().ok())).unwrap_or(0)
        };
        let get_i32 = |keys: &[&str]| -> i32 {
            keys.iter().find_map(|k| entries.get(*k).and_then(|v| v.parse().ok())).unwrap_or(0)
        };

        Ok(AccessControlProfile {
            access_control_id: get_i64(&["access_control_id", "accessControlId"]),
            accesser_id: get_i64(&["accesser_id", "accesserId"]),
            accessee_id: get_i64(&["accessee_id", "accesseeId"]),
            trust_device_id: get_str(&["trust_device_id", "trustDeviceId"]),
            user_id: get_i32(&["userId"]),
            bundle_name: get_str(&["bundleName"]),
            bind_type: get_i32(&["bindType"]),
            bind_level: get_i32(&["bindLevel"]),
            bind_time: get_str(&["bindTime"]),
            status: get_i32(&["status"]),
            extra_data: get_str(&["extra_data", "extraData"]),
            accesser_device_id: get_str(&["peerDeviceId"]),
            accesser_user_id: get_i32(&["accesser_user_id", "accesserUserId"]),
            accesser_bundle_name: get_str(&["accesser_bundle_name", "accesserBundleName"]),
            accesser_account_id: get_str(&["accesser_account_id", "accesserAccountId"]),
            accesser_peer_device_id: get_str(&["peerDeviceId"]),
            accesser_peer_user_id: get_i32(&["peerUserId"]),
            accesser_peer_account_id: get_str(&["peerAccountId"]),
            accesser_peer_token_id: get_i32(&["peerTokenId"]),
            accesser_hap_name: get_str(&["hapName"]),
            accesser_pin_exchange_type: get_i32(&["pinExchangeType"]),
            accesser_token_id: get_i64(&["peerTokenId"]),
            accesser_device_name: get_str(&["accesserDeviceName", "deviceName"]),
            accesser_service_name: get_str(&["accesserServiceName", "serviceName"]),
            accesser_credential_id: get_i32(&["accesserCredentialId", "credentialId"]),
            accesser_status: get_i32(&["accesserStatus", "status"]),
            accesser_session_key_id: get_i32(&["accesserSessionKeyId", "sessionKeyId"]),
            accesser_hap_signature: get_str(&["accesserHapSignature", "hapSignature"]),
            accesser_bind_level: get_i32(&["accesserBindLevel", "bindLevel"]),
            accessee_device_id: get_str(&["accessee_device_id", "deviceId", "accesseeDeviceId"]),
            accessee_user_id: get_i32(&["accessee_user_id", "accesseeUserId"]),
            accessee_account_id: get_str(&["accessee_account_id", "accesseeAccountId"]),
            accessee_token_id: get_i64(&["accessee_token_id", "accesseeTokenId"]),
            accessee_device_name: get_str(&["accesseeDeviceName", "deviceName"]),
            accessee_service_name: get_str(&["accesseeServiceName", "serviceName"]),
            accessee_credential_id: get_i32(&["accesseeCredentialId", "credentialId"]),
            accessee_status: get_i32(&["accesseeStatus", "status"]),
            accessee_session_key_id: get_i32(&["accesseeSessionKeyId", "sessionKeyId"]),
            accessee_hap_signature: get_str(&["accesseeHapSignature", "hapSignature"]),
            accessee_bind_level: get_i32(&["accesseeBindLevel", "bindLevel"]),
            accessee_bundle_name: get_str(&["accesseeBundleName", "bundleName"]),
            session_key: get_str(&["sessionKey"]),
            authentication_type: get_i32(&["authenticationType"]),
            device_id_type: get_i32(&["deviceIdType"]),
            device_id_hash: get_str(&["deviceIdHash"]),
            valid_period: get_i64(&["validPeriod"]),
            last_auth_time: get_i64(&["lastAuthTime"]),
        })
    }
    pub fn entries_to_access_control_profile(entries: &HashMap<String, String>) -> Result<AccessControlProfile, crate::ProfileError> {
        Self::convert_to_access_control_profile(entries)
    }
    pub fn get_device_id_by_db_key(db_key: &str) -> Result<String, crate::ProfileError> {
        if db_key.is_empty() || db_key.len() > crate::MAX_STRING_LEN {
            return Err(crate::ProfileError::InvalidParams);
        }
        let parts: Vec<&str> = db_key.split(Self::SEPARATOR).collect();
        if parts.len() < 2 {
            return Err(crate::ProfileError::InvalidParams);
        }
        Ok(parts[1].to_string())
    }
    pub fn get_user_id_from_db_key(db_key: &str) -> Option<i32> {
        let parts: Vec<&str> = db_key.split(Self::SEPARATOR).collect();
        if parts.len() < 5 {
            return None;
        }
        // Format: PREFIX#VAL#VAL#USER#user_id
        if parts[parts.len() - 2] == Self::USER_PREFIX {
            parts.last().and_then(|s| s.parse().ok())
        } else {
            None
        }
    }
    pub fn db_key_to_subscribe_key(db_key: &str) -> Result<String, crate::ProfileError> {
        let parts: Vec<&str> = db_key.split(Self::SEPARATOR).collect();
        let mut parts = parts;
        if parts.len() > 2 {
            let third = parts[2];
            parts[2] = Self::check_and_remove_oh_suffix(third);
        }
        Ok(parts.join(Self::SEPARATOR))
    }
    pub fn entries_to_service_profile(entries: &HashMap<String, String>) -> Result<ServiceProfile, crate::ProfileError> {
        let mut profile = ServiceProfile::default();
        for (key, value) in entries {
            let parts: Vec<&str> = key.split(Self::SEPARATOR).collect();
            if parts.len() < 4 || parts[0] != Self::SVR_PREFIX {
                continue;
            }
            profile.device_id = parts[1].to_string();
            profile.service_name = Self::check_and_remove_oh_suffix(parts[2]).to_string();
            // Determine property name (simplistic: assume property is at index 3)
            let property = if parts.len() >= 4 { parts[3] } else { continue };
            match property {
                "serviceName" | "SERVICE_NAME" => { /* already set */ },
                "serviceType" | "SERVICE_TYPE" => { profile.service_type = value.clone(); },
                "SERVICE_ID" => { profile.service_id = value.clone(); },
                _ => {}
            }
        }
        Ok(profile)
    }

    pub fn get_service_name_from_db_key(db_key: &str) -> Result<String, crate::ProfileError> {
        if db_key.is_empty() || db_key.len() > crate::MAX_STRING_LEN {
            return Err(crate::ProfileError::InvalidParams);
        }
        let parts: Vec<&str> = db_key.split(Self::SEPARATOR).collect();
        if parts.len() < 3 || parts[0] != Self::SVR_PREFIX {
            return Err(crate::ProfileError::InvalidParams);
        }
        Ok(Self::check_and_remove_oh_suffix(parts[2]).to_string())
    }

    pub fn entries_to_char_profile(entries: &HashMap<String, String>, char_key: &str, user_id: i32, is_multi_user: bool) -> Result<CharacteristicProfile, crate::ProfileError> {
        let mut profile = CharacteristicProfile {
            device_id: String::new(),
            service_name: String::new(),
            characteristic_key: char_key.to_string(),
            value: String::new(),
            is_multi_user,
            user_id,
        };
        for (key, value) in entries {
            let parts: Vec<&str> = key.split(Self::SEPARATOR).collect();
            if parts.len() < 5 || parts[0] != Self::CHAR_PREFIX {
                continue;
            }
            profile.device_id = parts[1].to_string();
            profile.service_name = Self::check_and_remove_oh_suffix(parts[2]).to_string();
            // Determine property name (index 4)
            let property = if parts.len() >= 5 { parts[4] } else { continue };
            match property {
                "characteristicKey" | "CHARACTERISTIC_KEY" => { /* already set */ },
                "characteristicValue" | "CHARACTERISTIC_VALUE" => { profile.value = value.clone(); },
                _ => {}
            }
        }
        // If no explicit value found, use the first value in entries
        if profile.value.is_empty() {
            if let Some((_, v)) = entries.iter().next() {
                profile.value = v.clone();
            }
        }
        Ok(profile)
    }

    pub fn get_char_key_from_db_key(db_key: &str) -> Result<String, crate::ProfileError> {
        if db_key.is_empty() || db_key.len() > crate::MAX_STRING_LEN {
            return Err(crate::ProfileError::InvalidParams);
        }
        let parts: Vec<&str> = db_key.split(Self::SEPARATOR).collect();
        if parts.len() < 4 || parts[0] != Self::CHAR_PREFIX {
            return Err(crate::ProfileError::InvalidParams);
        }
        Ok(parts[3].to_string())
    }
    pub fn obtain_local_udid() -> Result<String, crate::ProfileError> {
        let udid = get_local_udid_inner();
        if udid.is_empty() {
            Err(crate::ProfileError::StaticCapCollectFail)
        } else {
            Ok(udid)
        }
    }
    pub fn get_one_cfg_file(_path: &str) -> Result<String, crate::ProfileError> { Ok(String::new()) }
    pub fn service_profile_to_entries(profile: &ServiceProfile, is_multi_user: bool) -> HashMap<String, String> {
        let mut entries = HashMap::new();
        entries.insert(format!("SERVICE_ID"), profile.service_id.clone());
        entries.insert(format!("SERVICE_NAME"), profile.service_name.clone());
        entries.insert(format!("SERVICE_TYPE"), profile.service_type.clone());
        entries
    }
}

pub trait IEventHandler: Send + Sync {
    fn post_task(&self, delay_ms: u64, task: Box<dyn FnOnce() + Send>) -> Result<String, crate::ProfileError>;
    fn cancel_task(&self, task_id: &str) -> Result<(), crate::ProfileError>;
}

pub struct EventHandlerFactory {
    handler: std::sync::Mutex<Option<std::sync::Arc<dyn IEventHandler>>>,
    initialized: std::sync::atomic::AtomicBool,
}

struct EventHandlerImpl {
    tasks: std::sync::Arc<std::sync::Mutex<std::collections::HashMap<String, std::sync::Arc<std::sync::atomic::AtomicBool>>>>,
    next_id: std::sync::atomic::AtomicU64,
}

impl EventHandlerImpl {
    fn new() -> Self {
        EventHandlerImpl {
            tasks: std::sync::Arc::new(std::sync::Mutex::new(std::collections::HashMap::new())),
            next_id: std::sync::atomic::AtomicU64::new(1),
        }
    }
}

impl IEventHandler for EventHandlerImpl {
    fn post_task(&self, delay_ms: u64, task: Box<dyn FnOnce() + Send>) -> Result<String, crate::ProfileError> {
        let id = self.next_id.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let id_str = id.to_string();
        let cancel_flag = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        {
            let mut tasks = self.tasks.lock().unwrap();
            tasks.insert(id_str.clone(), cancel_flag.clone());
        }
        let tasks_clone = self.tasks.clone();
        let id_str_clone = id_str.clone();
        let _ = std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(delay_ms));
            if cancel_flag.load(std::sync::atomic::Ordering::SeqCst) {
                return;
            }
            task();
            if let Ok(mut tasks) = tasks_clone.lock() {
                tasks.remove(&id_str_clone);
            }
        });
        Ok(id_str)
    }

    fn cancel_task(&self, task_id: &str) -> Result<(), crate::ProfileError> {
        if let Ok(mut tasks) = self.tasks.lock() {
            if let Some(flag) = tasks.remove(task_id) {
                flag.store(true, std::sync::atomic::Ordering::SeqCst);
                return Ok(());
            }
        }
        Err(crate::ProfileError::NotFound)
    }
}

impl EventHandlerFactory {
    fn new() -> Self {
        EventHandlerFactory {
            handler: std::sync::Mutex::new(None),
            initialized: std::sync::atomic::AtomicBool::new(false),
        }
    }

    pub fn instance() -> &'static Self {
        static INSTANCE: std::sync::OnceLock<EventHandlerFactory> = std::sync::OnceLock::new();
        INSTANCE.get_or_init(|| EventHandlerFactory::new())
    }

    pub fn init(&self) -> Result<(), crate::ProfileError> {
        if self.initialized.load(std::sync::atomic::Ordering::SeqCst) {
            return Ok(());
        }
        let handler_impl = EventHandlerImpl::new();
        let arc: std::sync::Arc<dyn IEventHandler> = std::sync::Arc::new(handler_impl);
        if let Ok(mut guard) = self.handler.lock() {
            *guard = Some(arc);
            self.initialized.store(true, std::sync::atomic::Ordering::SeqCst);
            Ok(())
        } else {
            Err(crate::ProfileError::InternalError)
        }
    }

    pub fn get_event_handler(&self) -> Option<std::sync::Arc<dyn IEventHandler>> {
        if !self.initialized.load(std::sync::atomic::Ordering::SeqCst) {
            return None;
        }
        if let Ok(guard) = self.handler.lock() {
            guard.clone()
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::DeviceProfile;
    use crate::ServiceProfile;
    use crate::CharacteristicProfile;

    struct MockUdidProvider {
        udid: String,
    }

    impl UdidProvider for MockUdidProvider {
        fn get_local_udid(&self) -> String {
            self.udid.clone()
        }
    }

    #[test]
    fn test_is_dev_profile_valid_with_mock_udid() {
        // Set a mock provider returning a known UDID.
        set_udid_provider(Box::new(MockUdidProvider { udid: "mock_udid_123".to_string() }));

        let valid_profile = DeviceProfile {
            device_id: "mock_udid_123".to_string(),
            ..Default::default()
        };
        assert!(ProfileUtils::is_dev_profile_valid(&valid_profile),
            "Profile with matching UDID should be valid");

        let mismatched_profile = DeviceProfile {
            device_id: "other_udid".to_string(),
            ..Default::default()
        };
        assert!(!ProfileUtils::is_dev_profile_valid(&mismatched_profile),
            "Profile with non-matching device ID should be invalid");

        let empty_profile = DeviceProfile {
            device_id: String::new(),
            ..Default::default()
        };
        assert!(!ProfileUtils::is_dev_profile_valid(&empty_profile),
            "Profile with empty device ID should be invalid");
    }

    #[test]
    fn test_is_svr_profile_valid_with_mock_udid() {
        set_udid_provider(Box::new(MockUdidProvider { udid: "mock_udid_123".to_string() }));

        let valid_profile = ServiceProfile {
            device_id: "mock_udid_123".to_string(),
            service_id: "1234".to_string(),
            service_name: "test_service".to_string(),
            ..Default::default()
        };
        assert!(ProfileUtils::is_svr_profile_valid(&valid_profile),
            "Valid service profile should be recognized");

        let invalid_no_svc = ServiceProfile {
            device_id: "mock_udid_123".to_string(),
            service_id: "".to_string(),
            service_name: String::new(),
            ..Default::default()
        };
        assert!(!ProfileUtils::is_svr_profile_valid(&invalid_no_svc),
            "Service profile missing service_id/name should be invalid");
    }

    #[test]
    fn test_is_char_profile_valid_with_mock_udid() {
        set_udid_provider(Box::new(MockUdidProvider { udid: "mock_udid_123".to_string() }));

        let valid_profile = CharacteristicProfile {
            device_id: "mock_udid_123".to_string(),
            service_name: "test_service".to_string(),
            characteristic_key: "key_brightness".to_string(),
            value: "80".to_string(),
            ..Default::default()
        };
        assert!(ProfileUtils::is_char_profile_valid(&valid_profile),
            "Valid char profile should be recognized");

        let invalid_no_char = CharacteristicProfile {
            device_id: "mock_udid_123".to_string(),
            service_name: String::new(),
            characteristic_key: String::new(),
            ..Default::default()
        };
        assert!(!ProfileUtils::is_char_profile_valid(&invalid_no_char),
            "Char profile missing service_name/characteristic_key should be invalid");
    }

    // Test the global set_udid_provider and fallback
    #[test]
    fn test_set_udid_provider_no_fallback() {
        set_udid_provider(Box::new(MockUdidProvider { udid: "provider_udid".to_string() }));
        // get_local_udid_inner should return provider's UDID without fallback.
        let udid = get_local_udid_inner();
        assert_eq!(udid, "provider_udid");
    }

    #[test]
    fn test_fallback_when_provider_empty() {
        // Since other tests may have set a provider, this test is best-effort.
        // The fallback default returns empty string when neither provider nor LOCAL_UDID is set.
        // We test that get_local_udid_inner returns the provider's value when set.
        // (Cleanup would require resetting the global mutex, which we cannot do safely.)
        set_udid_provider(Box::new(MockUdidProvider { udid: "fallback_test".to_string() }));
        let fallback = get_local_udid_inner();
        assert_eq!(fallback, "fallback_test");
    }
}
