// Copyright (c) 2024-2025 Huawei Device Co., Ltd.
// Translated from: utils/profile_cache.h / profile_cache.cpp

use std::collections::{HashMap, HashSet};
use std::sync::Mutex;

use log::info;

use crate::common::errors::{DpError, DpResult};
use crate::distributed_device_profile::interfaces::*;
use once_cell::sync::OnceCell;

static INSTANCE: OnceCell<ProfileCache> = OnceCell::new();

pub struct ProfileCache {
    device_trust_info_map: Mutex<HashMap<String, TrustedDeviceInfo>>,
    svc_profile_set: Mutex<HashSet<String>>,
    char_profile_set: Mutex<HashSet<String>>,
    device_online_set: Mutex<HashSet<String>>,
}

impl ProfileCache {
    pub fn instance() -> &'static ProfileCache {
        INSTANCE.get_or_init(|| ProfileCache {
            device_trust_info_map: Mutex::new(HashMap::new()),
            svc_profile_set: Mutex::new(HashSet::new()),
            char_profile_set: Mutex::new(HashSet::new()),
            device_online_set: Mutex::new(HashSet::new()),
        })
    }

    pub fn init(&self) -> DpResult<()> {
        info!("ProfileCache init success");
        Ok(())
    }

    pub fn uninit(&self) -> DpResult<()> {
        let mut trust_map = self.device_trust_info_map.lock().map_err(|_| DpError::CacheUninitFail)?;
        trust_map.clear();
        let mut svc = self.svc_profile_set.lock().map_err(|_| DpError::CacheUninitFail)?;
        svc.clear();
        let mut char_set = self.char_profile_set.lock().map_err(|_| DpError::CacheUninitFail)?;
        char_set.clear();
        let mut online = self.device_online_set.lock().map_err(|_| DpError::CacheUninitFail)?;
        online.clear();
        info!("ProfileCache uninit success");
        Ok(())
    }

    pub fn add_device_profile(&self, profile: &DeviceProfile) -> DpResult<()> {
        let mut online = self.device_online_set.lock().map_err(|_| DpError::CachePutFail)?;
        online.insert(profile.device_id.clone());
        Ok(())
    }

    pub fn add_service_profile(&self, profile: &ServiceProfile) -> DpResult<()> {
        let key = format!("{}_{}", profile.device_id, profile.service_name);
        let mut svc = self.svc_profile_set.lock().map_err(|_| DpError::CachePutFail)?;
        svc.insert(key);
        Ok(())
    }

    pub fn add_char_profile(&self, profile: &CharacteristicProfile) -> DpResult<()> {
        let key = format!("{}_{}_{}", profile.device_id, profile.service_name, profile.characteristic_key);
        let mut char_set = self.char_profile_set.lock().map_err(|_| DpError::CachePutFail)?;
        char_set.insert(key);
        Ok(())
    }

    pub fn is_device_online(&self) -> bool {
        if let Ok(online) = self.device_online_set.lock() {
            !online.is_empty()
        } else {
            false
        }
    }

    pub fn is_service_profile_exist(&self, profile: &ServiceProfile) -> bool {
        let key = format!("{}_{}", profile.device_id, profile.service_name);
        if let Ok(svc) = self.svc_profile_set.lock() {
            svc.contains(&key)
        } else {
            false
        }
    }

    pub fn is_char_profile_exist(&self, profile: &CharacteristicProfile) -> bool {
        let key = format!("{}_{}_{}", profile.device_id, profile.service_name, profile.characteristic_key);
        if let Ok(char_set) = self.char_profile_set.lock() {
            char_set.contains(&key)
        } else {
            false
        }
    }

    pub fn add_all_trusted_devices(&self, device_infos: &[TrustedDeviceInfo]) -> DpResult<()> {
        let mut trust_map = self.device_trust_info_map.lock().map_err(|_| DpError::CachePutFail)?;
        let mut online = self.device_online_set.lock().map_err(|_| DpError::CachePutFail)?;
        for info in device_infos {
            let device_id = if !info.udid.is_empty() { info.udid.clone() } else { info.device_id.clone() };
            trust_map.insert(device_id.clone(), info.clone());
            if info.is_online {
                online.insert(device_id);
            }
        }
        info!("Added {} trusted devices", device_infos.len());
        Ok(())
    }

    pub fn get_device_ids(&self) -> DpResult<Vec<String>> {
        let trust_map = self.device_trust_info_map.lock().map_err(|_| DpError::CacheGetFail)?;
        Ok(trust_map.keys().cloned().collect())
    }

    pub fn remove_device(&self, device_id: &str) -> DpResult<()> {
        let mut trust_map = self.device_trust_info_map.lock().map_err(|_| DpError::CacheDeleteFail)?;
        trust_map.remove(device_id);
        let mut online = self.device_online_set.lock().map_err(|_| DpError::CacheDeleteFail)?;
        online.remove(device_id);
        Ok(())
    }

    pub fn set_device_online(&self, device_id: &str, online_state: bool) -> DpResult<()> {
        let mut online_set = self.device_online_set.lock().map_err(|_| DpError::CachePutFail)?;
        if online_state {
            online_set.insert(device_id.to_string());
        } else {
            online_set.remove(device_id);
        }
        Ok(())
    }
}
