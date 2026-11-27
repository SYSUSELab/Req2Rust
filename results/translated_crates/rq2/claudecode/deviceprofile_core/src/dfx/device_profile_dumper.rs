// Copyright (c) 2024-2025 Huawei Device Co., Ltd.
// Translated from: dfx/device_profile_dumper.h / device_profile_dumper.cpp

use crate::trustprofilemanager::TrustProfileManager;
use crate::profiledatamanager::ProfileDataManager;
use crate::deviceprofilemanager::DeviceProfileManager;
use crate::distributed_device_profile::interfaces::*;
use log::info;

pub struct DeviceProfileDumper;

impl DeviceProfileDumper {
    pub fn dump(args: &[String], result: &mut String) {
        info!("DeviceProfileDumper dump called with {} args", args.len());
        result.push_str("========== DeviceProfile Dumper ==========\n");

        // Dump trust device profiles
        if let Ok(mut profiles) = TrustProfileManager::instance().get_all_trust_device_profile_vec() {
            result.push_str(&format!("TrustDeviceProfiles count: {}\n", profiles.len()));
            for p in &profiles {
                result.push_str(&format!("  deviceId:{}, status:{}\n", p.device_id, p.status));
            }
        }

        // Dump device profiles
        let filter = DeviceProfileFilterOptions::default();
        if let Ok(mut device_profiles) = ProfileDataManager::instance().get_device_profiles_vec(&filter) {
            result.push_str(&format!("DeviceProfiles count: {}\n", device_profiles.len()));
            for p in &device_profiles {
                result.push_str(&format!("  deviceId:{}, name:{}\n", p.device_id, p.device_name));
            }
        }

        result.push_str("========== End ==========\n");
    }
}

impl TrustProfileManager {
    fn get_all_trust_device_profile_vec(&self) -> Result<Vec<TrustDeviceProfile>, crate::common::errors::DpError> {
        let mut profiles = Vec::new();
        self.get_all_trust_device_profile(&mut profiles)?;
        Ok(profiles)
    }
}

impl ProfileDataManager {
    fn get_device_profiles_vec(&self, options: &DeviceProfileFilterOptions) -> Result<Vec<DeviceProfile>, crate::common::errors::DpError> {
        let mut profiles = Vec::new();
        self.get_device_profiles(options, &mut profiles)?;
        Ok(profiles)
    }
}
