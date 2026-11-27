// Copyright (c) 2024-2025 Huawei Device Co., Ltd.
// Translated from: profiledatamanager/profile_data_manager.cpp
// ProfileDataManager singleton — coordinates device profiles, icon info, and product info via DAOs.

use log::{info, error};
use once_cell::sync::OnceCell;

use crate::common::errors::{DpError, DpResult};
use crate::distributed_device_profile::interfaces::*;
use crate::profiledatamanager::device_profile_dao::DeviceProfileDao;
use crate::profiledatamanager::product_info_dao::ProductInfoDao;
use crate::profiledatamanager::device_icon_info_dao::DeviceIconInfoDao;

const MAX_STRING_LEN: usize = 4096;
const DEFAULT_USER_ID: i32 = -1;
const DEFAULT_ID: i32 = -1;
const SEPARATOR: char = ':';
const SLASHES: char = '/';

/// ProfileDataManager coordinates access to device_profile, product_info, and device_icon_info tables.
pub struct ProfileDataManager;

impl ProfileDataManager {
    fn new() -> Self {
        Self
    }

    pub fn instance() -> &'static ProfileDataManager {
        static INSTANCE: OnceCell<ProfileDataManager> = OnceCell::new();
        INSTANCE.get_or_init(|| ProfileDataManager::new())
    }

    /// Initialize all DAOs
    pub fn init(&self) -> DpResult<()> {
        DeviceProfileDao::instance().init()?;
        ProductInfoDao::instance().init()?;
        DeviceIconInfoDao::instance().init()?;
        info!("ProfileDataManager init end");
        Ok(())
    }

    /// Uninitialize all DAOs
    pub fn uninit(&self) -> DpResult<()> {
        DeviceProfileDao::instance().uninit()?;
        ProductInfoDao::instance().uninit()?;
        DeviceIconInfoDao::instance().uninit()?;
        info!("ProfileDataManager uninit end");
        Ok(())
    }

    /// Put a single DeviceProfile (upsert logic — insert if new, update if exists)
    pub fn put_device_profile(&self, device_profile: &mut DeviceProfile) -> DpResult<()> {
        if device_profile.device_id.is_empty() || Self::filter_invalid_symbol(&device_profile.device_id) {
            error!("deviceId invalid");
            return Err(DpError::InvalidDeviceId);
        }

        if device_profile.user_id == DEFAULT_USER_ID {
            // In original C++: MultiUserManager::GetCurrentForegroundUserID()
            // For this Rust translation, we set user_id to 0.
            device_profile.user_id = 0;
        }

        let mut filter_options = DeviceProfileFilterOptions {
            device_ids: vec![device_profile.device_id.clone()],
            user_id: device_profile.user_id,
            ..Default::default()
        };

        let mut old_profiles: Vec<DeviceProfile> = Vec::new();
        let ret = DeviceProfileDao::instance().get_device_profiles(&filter_options, &mut old_profiles);
        if ret.is_err() && ret.as_ref().err() != Some(&DpError::DbNotExist) {
            return ret;
        }

        if old_profiles.is_empty() {
            device_profile.id = DEFAULT_ID;
        } else {
            device_profile.id = old_profiles[0].id;
        }

        if device_profile.id <= 0 {
            DeviceProfileDao::instance().put_device_profile(device_profile)
        } else {
            DeviceProfileDao::instance().update_device_profile(device_profile)
        }
    }

    /// Batch put device profiles
    pub fn put_device_profile_batch(&self, device_profiles: &mut [DeviceProfile]) -> DpResult<()> {
        if device_profiles.is_empty() {
            error!("deviceProfiles is empty");
            return Err(DpError::InvalidParam);
        }

        let mut ret = Ok(());
        for device_profile in device_profiles.iter_mut() {
            let put_ret = self.put_device_profile(device_profile);
            if ret.is_ok() && put_ret.is_err() {
                ret = put_ret;
            }
        }
        ret
    }

    /// Batch delete device profiles
    pub fn delete_device_profile_batch(&self, device_profiles: &mut [DeviceProfile]) -> DpResult<()> {
        if device_profiles.is_empty() {
            error!("deviceProfiles is empty");
            return Err(DpError::InvalidParam);
        }

        let user_id = device_profiles[0].user_id;
        let device_ids: Vec<String> = device_profiles.iter().map(|p| p.device_id.clone()).collect();

        let filter_options = DeviceProfileFilterOptions {
            device_ids,
            user_id,
            ..Default::default()
        };

        let mut old_profiles: Vec<DeviceProfile> = Vec::new();
        let ret = DeviceProfileDao::instance().get_device_profiles(&filter_options, &mut old_profiles);
        if ret.is_err() {
            return ret;
        }

        let mut ret = Ok(());
        for dp in &old_profiles {
            let del_ret = DeviceProfileDao::instance().delete_device_profile(dp);
            if ret.is_ok() && del_ret.is_err() {
                ret = del_ret;
            }
        }
        ret
    }

    /// Get device profiles with filter options
    pub fn get_device_profiles(
        &self,
        options: &DeviceProfileFilterOptions,
        device_profiles: &mut Vec<DeviceProfile>,
    ) -> DpResult<()> {
        let mut options = options.clone();
        if options.user_id == DEFAULT_USER_ID {
            options.user_id = 0; // In original: MultiUserManager::GetCurrentForegroundUserID()
        }

        DeviceProfileDao::instance().get_device_profiles(&options, device_profiles)?;

        if device_profiles.is_empty() {
            return Err(DpError::DbNotExist);
        }
        Ok(())
    }

    /// Get device icon infos with filter options
    pub fn get_device_icon_infos(
        &self,
        filter_options: &DeviceIconInfoFilterOptions,
        device_icon_infos: &mut Vec<DeviceIconInfo>,
    ) -> DpResult<()> {
        if filter_options.product_ids.is_empty()
            || filter_options.image_types.is_empty()
            || filter_options.spec_names.is_empty()
        {
            error!("Invalid parameter");
            return Err(DpError::InvalidParam);
        }

        DeviceIconInfoDao::instance().get_device_icon_infos(filter_options, device_icon_infos)
    }

    /// Batch put device icon infos
    pub fn put_device_icon_info_batch(&self, device_icon_infos: &[DeviceIconInfo]) -> DpResult<()> {
        if device_icon_infos.is_empty() {
            error!("DeviceIconInfos is empty");
            return Err(DpError::InvalidParam);
        }

        for icon_info in device_icon_infos {
            self.put_device_icon_info(icon_info)?;
        }
        Ok(())
    }

    /// Batch put product infos
    pub fn put_product_info_batch(&self, product_infos: &[ProductInfo]) -> DpResult<()> {
        if product_infos.is_empty() {
            error!("ProductInfos is empty");
            return Err(DpError::InvalidParam);
        }

        for product_info in product_infos {
            self.put_product_info(product_info)?;
        }
        Ok(())
    }

    /// Put a single device icon info (upsert)
    pub fn put_device_icon_info(&self, device_icon_info: &DeviceIconInfo) -> DpResult<()> {
        let filter_options = DeviceIconInfoFilterOptions {
            product_ids: vec![device_icon_info.product_id.clone()],
            sub_product_ids: vec![device_icon_info.sub_product_id.clone()],
            image_types: vec![device_icon_info.image_type.clone()],
            spec_names: vec![device_icon_info.spec_name.clone()],
            internal_models: Vec::new(),
        };

        let mut existing_infos: Vec<DeviceIconInfo> = Vec::new();
        let ret = DeviceIconInfoDao::instance().get_device_icon_infos(&filter_options, &mut existing_infos);
        if ret.is_err() && ret.as_ref().err() != Some(&DpError::DbNotExist) {
            return ret;
        }

        if existing_infos.is_empty() {
            DeviceIconInfoDao::instance().put_device_icon_info(device_icon_info)
        } else {
            let mut update_info = device_icon_info.clone();
            update_info.id = existing_infos[0].id;
            DeviceIconInfoDao::instance().update_device_icon_info(&update_info)
        }
    }

    /// Put a single product info (upsert)
    pub fn put_product_info(&self, product_info: &ProductInfo) -> DpResult<()> {
        if product_info.product_id.is_empty() {
            error!("ProductId is empty");
            return Err(DpError::InvalidParam);
        }

        let mut existing_infos: Vec<ProductInfo> = Vec::new();
        let ret = ProductInfoDao::instance().get_product_infos(
            &vec![product_info.product_id.clone()],
            &mut existing_infos,
        );
        if ret.is_err() && ret.as_ref().err() != Some(&DpError::DbNotExist) {
            return ret;
        }

        if existing_infos.is_empty() {
            ProductInfoDao::instance().put_product_info(product_info)
        } else {
            ProductInfoDao::instance().update_product_info(product_info)
        }
    }

    /// Filter strings containing invalid symbols (colons and slashes)
    pub fn filter_invalid_symbol(s: &str) -> bool {
        if s.is_empty() || s.len() > MAX_STRING_LEN {
            return false;
        }
        let has_separator = s.contains(SEPARATOR);
        let has_slashes = s.contains(SLASHES);
        has_separator && has_slashes
    }
}
