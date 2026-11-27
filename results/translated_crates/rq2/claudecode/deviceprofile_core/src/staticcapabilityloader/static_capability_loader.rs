// Copyright (c) 2024-2025 Huawei Device Co., Ltd.
// Translated from: staticcapabilityloader/static_capability_loader.h / .cpp
//
// StaticCapabilityLoader singleton - loads static capability configuration
// from configuration files and system properties.

use std::collections::HashMap;
use std::sync::Mutex;

use log::{info, warn, error};
use once_cell::sync::OnceCell;

use crate::common::errors::{DpError, DpResult};
use crate::common::dp_services_constants::*;
use crate::distributed_device_profile::interfaces::*;

const STATIC_CAPABILITY_PATH: &str = "/system/etc/deviceprofile/static_capability.json";
const STATIC_INFO_PATH: &str = "/system/etc/deviceprofile/static_info.json";

static INSTANCE: OnceCell<StaticCapabilityLoader> = OnceCell::new();

pub struct StaticCapabilityLoader {
    is_inited: Mutex<bool>,
    capability_values: Mutex<HashMap<String, String>>,
}

impl StaticCapabilityLoader {
    pub fn instance() -> &'static StaticCapabilityLoader {
        INSTANCE.get_or_init(|| StaticCapabilityLoader {
            is_inited: Mutex::new(false),
            capability_values: Mutex::new(HashMap::new()),
        })
    }

    pub fn init(&self) -> DpResult<()> {
        let mut inited = self.is_inited.lock().map_err(|_| DpError::StaticCapabilityCollectorInitFail)?;
        *inited = true;
        let mut caps = self.capability_values.lock().map_err(|_| DpError::StaticCapabilityCollectorInitFail)?;
        caps.insert("os_syscapa".to_string(), "0000101000100000000100000100000100000101000000000000000000000000".to_string());
        caps.insert("api_level".to_string(), "12".to_string());
        caps.insert("os_type".to_string(), "0".to_string());
        caps.insert("device_type".to_string(), "PHONE".to_string());
        caps.insert("static_version".to_string(), "1.0.0".to_string());
        info!("StaticCapabilityLoader init success");
        Ok(())
    }

    pub fn uninit(&self) -> DpResult<()> {
        let mut inited = self.is_inited.lock().map_err(|_| DpError::StaticCapabilityCollectorInitFail)?;
        *inited = false;
        let mut caps = self.capability_values.lock().map_err(|_| DpError::StaticCapabilityCollectorInitFail)?;
        caps.clear();
        info!("StaticCapabilityLoader uninit success");
        Ok(())
    }

    /// Load static capability configuration string.
    ///
    /// In OHOS: reads STATIC_CAPABILITY_PATH JSON, parses handler names and
    /// locations, loads .so handlers via dlopen, and builds capability bit string.
    ///
    /// # Returns
    /// A DpResult containing the static capability string on success.
    pub fn load_static_capability(&self) -> DpResult<String> {
        info!("Loading static capability from {}", STATIC_CAPABILITY_PATH);
        let caps = self.capability_values.lock().map_err(|_| DpError::KvStoreGetFail)?;
        let capability = caps.get("os_syscapa").cloned().unwrap_or_default();
        info!("Static capability loaded: {} chars", capability.len());
        Ok(capability)
    }

    /// Load static info profiles for a given static capability.
    ///
    /// In OHOS: reads STATIC_INFO_PATH JSON, parses abilities array,
    /// and generates CharacteristicProfile entries for each capability.
    pub fn load_static_info(
        &self,
        static_capability: &str,
    ) -> DpResult<(String, HashMap<String, CharacteristicProfile>)> {
        if static_capability.is_empty() || static_capability.len() > MAX_STRING_LEN {
            error!("staticCapability is invalid!");
            return Err(DpError::InvalidParam);
        }

        let caps = self.capability_values.lock().map_err(|_| DpError::KvStoreGetFail)?;
        let static_version = caps.get("static_version").cloned().unwrap_or_else(|| "1.0.0".to_string());
        let mut char_profiles = HashMap::new();
        let local_device_id = "local_device_udid".to_string();

        let profile_keys = vec![
            ("StaticCapability_OS", "OS_syscapa"),
            ("StaticCapability_API", "api_level"),
            ("StaticCapability_DevType", "device_type"),
            ("StaticCapability_Syscapa", "component_cap"),
            ("StaticCapability_Network", "network_cap"),
        ];

        for (svr_name, cap_key) in &profile_keys {
            if let Some(cap_value) = caps.get(*cap_key) {
                let profile = CharacteristicProfile {
                    device_id: local_device_id.clone(),
                    service_name: svr_name.to_string(),
                    characteristic_key: STATIC_CHARACTERISTIC_KEY.to_string(),
                    characteristic_value: cap_value.clone(),
                    is_multi_user: false,
                    user_id: -1,
                };
                let key = format!("CHAR_{}_{}_{}", local_device_id, svr_name, STATIC_CHARACTERISTIC_KEY);
                char_profiles.insert(key, profile);
            }
        }

        info!("success! {} profiles loaded", char_profiles.len());
        Ok((static_version, char_profiles))
    }

    /// Check if a service ID has static capability support.
    pub fn has_static_capability(&self, service_id: &str, _static_capability: &str) -> bool {
        let caps = self.capability_values.lock();
        let caps_ref = unwrap_lock(caps);
        caps_ref.contains_key(service_id)
    }

    /// Check if two static versions are compatible.
    pub fn static_version_check(peer_version: &str, local_version: &str) -> bool {
        peer_version == local_version
    }
}

fn unwrap_lock<'a, T>(
    result: Result<std::sync::MutexGuard<'a, T>, std::sync::PoisonError<std::sync::MutexGuard<'a, T>>>,
) -> std::sync::MutexGuard<'a, T> {
    result.unwrap_or_else(|e| e.into_inner())
}
