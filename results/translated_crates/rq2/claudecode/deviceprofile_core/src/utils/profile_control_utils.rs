// Copyright (c) 2024-2025 Huawei Device Co., Ltd.
// Translated from: utils/profile_utils.h / profile_control_utils.h

use std::collections::HashMap;
use crate::common::errors::{DpError, DpResult};
use crate::distributed_device_profile::interfaces::*;
use log::warn;

pub struct ProfileControlUtils;

impl ProfileControlUtils {
    pub fn generate_device_profile_key(device_id: &str, user_id: i32) -> String {
        format!("{}{}_{}", DEV_PREFIX, device_id, user_id)
    }

    pub fn generate_service_profile_key(device_id: &str, service_name: &str) -> String {
        format!("{}{}_{}", SVR_PREFIX, device_id, service_name)
    }

    pub fn generate_char_profile_key(device_id: &str, service_name: &str, characteristic_key: &str) -> String {
        format!("{}{}_{}_{}", CHAR_PREFIX, device_id, service_name, characteristic_key)
    }

    pub fn generate_db_key(prefix: &str, device_id: &str) -> String {
        format!("{}{}", prefix, device_id)
    }

    pub fn get_device_id_by_db_key(db_key: &str) -> Option<String> {
        if let Some(pos) = db_key.find('_') {
            Some(db_key[pos + 1..].to_string())
        } else {
            None
        }
    }

    pub fn get_service_name_by_db_key(db_key: &str) -> Option<String> {
        let parts: Vec<&str> = db_key.splitn(4, '_').collect();
        if parts.len() >= 3 {
            Some(parts[2].to_string())
        } else {
            None
        }
    }

    pub fn is_dev_profile_valid(profile: &DeviceProfile) -> bool {
        !profile.device_id.is_empty()
    }

    pub fn is_svr_profile_valid(profile: &ServiceProfile) -> bool {
        !profile.device_id.is_empty() && !profile.service_name.is_empty()
    }

    pub fn is_char_profile_valid(profile: &CharacteristicProfile) -> bool {
        !profile.device_id.is_empty() && !profile.service_name.is_empty() && !profile.characteristic_key.is_empty()
    }

    pub fn is_key_valid(key: &str) -> bool {
        !key.is_empty() && key.len() <= MAX_STRING_LEN
    }

    pub fn is_local_udid(device_id: &str) -> bool {
        device_id == "local_udid"
    }

    pub fn service_profile_to_entries(profile: &ServiceProfile, entries: &mut HashMap<String, String>) {
        let key = Self::generate_service_profile_key(&profile.device_id, &profile.service_name);
        entries.insert(key, profile.service_type.clone());
    }

    pub fn characteristic_profile_to_entries(profile: &CharacteristicProfile, entries: &mut HashMap<String, String>) {
        let key = Self::generate_char_profile_key(&profile.device_id, &profile.service_name, &profile.characteristic_key);
        entries.insert(key, profile.characteristic_value.clone());
    }

    pub fn device_profile_to_entries(profile: &DeviceProfile) -> HashMap<String, String> {
        let mut entries = HashMap::new();
        entries.insert("deviceId".to_string(), profile.device_id.clone());
        entries.insert("userId".to_string(), profile.user_id.to_string());
        entries.insert("deviceName".to_string(), profile.device_name.clone());
        entries.insert("deviceModel".to_string(), profile.device_model.clone());
        entries.insert("devType".to_string(), profile.dev_type.clone());
        entries.insert("manu".to_string(), profile.manu.clone());
        entries.insert("sn".to_string(), profile.sn.clone());
        entries.insert("hiv".to_string(), profile.hiv.clone());
        entries.insert("mac".to_string(), profile.mac.clone());
        entries.insert("bleMac".to_string(), profile.ble_mac.clone());
        entries.insert("brMac".to_string(), profile.br_mac.clone());
        entries.insert("sleMac".to_string(), profile.sle_mac.clone());
        entries.insert("fwv".to_string(), profile.fwv.clone());
        entries.insert("hwv".to_string(), profile.hwv.clone());
        entries.insert("swv".to_string(), profile.swv.clone());
        entries.insert("protType".to_string(), profile.prot_type.to_string());
        entries.insert("setupType".to_string(), profile.setup_type.to_string());
        entries.insert("wiseUserId".to_string(), profile.wise_user_id.clone());
        entries.insert("wiseDeviceId".to_string(), profile.wise_device_id.clone());
        entries.insert("registerTime".to_string(), profile.register_time.clone());
        entries.insert("modifyTime".to_string(), profile.modify_time.clone());
        entries.insert("shareTime".to_string(), profile.share_time.clone());
        entries.insert("accountId".to_string(), profile.account_id.clone());
        entries.insert("productId".to_string(), profile.product_id.clone());
        entries.insert("productName".to_string(), profile.product_name.clone());
        entries.insert("subProductId".to_string(), profile.sub_product_id.clone());
        entries.insert("internalModel".to_string(), profile.internal_model.clone());
        entries
    }

    pub fn entries_to_device_profile(entries: &HashMap<String, String>) -> DpResult<DeviceProfile> {
        let get_str = |key: &str| -> String {
            entries.get(key).cloned().unwrap_or_default()
        };
        let get_i32 = |key: &str| -> i32 {
            entries.get(key).and_then(|v| v.parse().ok()).unwrap_or(DEFAULT_USER_ID)
        };
        Ok(DeviceProfile {
            device_id: get_str("deviceId"),
            user_id: get_i32("userId"),
            device_name: get_str("deviceName"),
            device_model: get_str("deviceModel"),
            dev_type: get_str("devType"),
            manu: get_str("manu"),
            sn: get_str("sn"),
            hiv: get_str("hiv"),
            mac: get_str("mac"),
            ble_mac: get_str("bleMac"),
            br_mac: get_str("brMac"),
            sle_mac: get_str("sleMac"),
            fwv: get_str("fwv"),
            hwv: get_str("hwv"),
            swv: get_str("swv"),
            prot_type: get_i32("protType"),
            setup_type: get_i32("setupType"),
            wise_user_id: get_str("wiseUserId"),
            wise_device_id: get_str("wiseDeviceId"),
            register_time: get_str("registerTime"),
            modify_time: get_str("modifyTime"),
            share_time: get_str("shareTime"),
            account_id: get_str("accountId"),
            product_id: get_str("productId"),
            product_name: get_str("productName"),
            sub_product_id: get_str("subProductId"),
            internal_model: get_str("internalModel"),
            ..Default::default()
        })
    }

    pub fn entries_to_service_profile(entries: &HashMap<String, String>) -> DpResult<ServiceProfile> {
        Ok(ServiceProfile {
            device_id: entries.get("deviceId").cloned().unwrap_or_default(),
            service_name: entries.get("serviceName").cloned().unwrap_or_default(),
            service_type: entries.get("serviceType").cloned().unwrap_or_default(),
            ..Default::default()
        })
    }

    pub fn entries_to_char_profile(entries: &HashMap<String, String>) -> DpResult<CharacteristicProfile> {
        Ok(CharacteristicProfile {
            device_id: entries.get("deviceId").cloned().unwrap_or_default(),
            service_name: entries.get("serviceName").cloned().unwrap_or_default(),
            characteristic_key: entries.get("characteristicKey").cloned().unwrap_or_default(),
            characteristic_value: entries.get("characteristicValue").cloned().unwrap_or_default(),
            ..Default::default()
        })
    }

    pub fn is_exist_column(_table_name: &str, _column_name: &str) -> bool {
        false
    }
}
