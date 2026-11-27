// Copyright (c) 2024-2025 Huawei Device Co., Ltd.
// Translated from: src/deviceprofilemanager/switch_profile_manager.cpp
//
// SwitchProfileManager singleton. Manages switch capability profiles.
// Uses a SwitchAdapter for KV-based switch data storage and subscription.
// Lifecycle: init / uninit / reinit.

use std::sync::Mutex;

use log::{debug, error, info};
use once_cell::sync::OnceCell;

use crate::common::errors::{DpError, DpResult};
use crate::distributed_device_profile::interfaces::*;

// ---------------------------------------------------------------------------
// Constants (from the C++ anon namespace)
// ---------------------------------------------------------------------------

const TAG: &str = "SwitchProfileManager";
const APP_ID: &str = "distributed_device_profile_service";

// ---------------------------------------------------------------------------
// SwitchAdapter stub (the real C++ class is a singleton in switch_adapter.h)
// ---------------------------------------------------------------------------

mod switch_adapter_stub {
    use std::sync::Mutex;
    use once_cell::sync::OnceCell;

    use crate::common::errors::{DpError, DpResult};

    static INSTANCE: OnceCell<SwitchAdapter> = OnceCell::new();

    pub struct SwitchAdapter {
        inited: Mutex<bool>,
    }

    impl SwitchAdapter {
        pub fn get_instance() -> &'static SwitchAdapter {
            INSTANCE.get_or_init(|| SwitchAdapter {
                inited: Mutex::new(false),
            })
        }

        pub fn init(&self) {
            let mut flag = self.inited.lock().unwrap();
            *flag = true;
        }

        pub fn subscribe_switch_data(&self, _app_id: &str) -> DpResult<()> {
            // Stub: in C++ this subscribes to KV data change for switch entries.
            Ok(())
        }

        pub fn unsubscribe_switch_data(&self, _app_id: &str) -> DpResult<()> {
            Ok(())
        }

        pub fn put_switch(
            &self,
            _app_id: &str,
            _value: u32,
            _length: u16,
        ) -> DpResult<()> {
            Ok(())
        }

        pub fn get_switch(
            &self,
            _app_id: &str,
            _network_id: &str,
            value: &mut u32,
            switch_length: &mut u32,
        ) -> DpResult<()> {
            *value = 0;
            *switch_length = 0;
            Ok(())
        }
    }
}

// ---------------------------------------------------------------------------
// ProfileControlUtils switch stubs
// ---------------------------------------------------------------------------

mod profile_control_utils_stub {
    use crate::common::errors::DpResult;
    use crate::distributed_device_profile::interfaces::CharacteristicProfile;

    pub fn put_switch_characteristic_profile(
        _app_id: &str,
        _profile: &CharacteristicProfile,
    ) -> DpResult<()> {
        Err(crate::common::errors::DpError::DbPutFail)
    }

    pub fn put_switch_characteristic_profile_batch(
        _app_id: &str,
        _profiles: &[CharacteristicProfile],
    ) -> DpResult<()> {
        Err(crate::common::errors::DpError::DbPutFail)
    }

    pub fn get_switch_characteristic_profile(
        _app_id: &str,
        _device_id: &str,
        _service_name: &str,
        _characteristic_key: &str,
        _char_profile: &mut CharacteristicProfile,
    ) -> DpResult<()> {
        Err(crate::common::errors::DpError::DbGetFail)
    }

    pub fn refresh_local_switch_profile(_app_id: &str) -> DpResult<()> {
        Err(crate::common::errors::DpError::DbGetFail)
    }
}

mod profile_cache_stub {
    use once_cell::sync::OnceCell;
    use std::sync::Mutex;

    static INSTANCE: OnceCell<ProfileCacheInner> = OnceCell::new();

    struct ProfileCacheInner {
        local_network_id: Mutex<String>,
    }

    pub struct ProfileCache;

    impl ProfileCache {
        fn inner() -> &'static ProfileCacheInner {
            INSTANCE.get_or_init(|| ProfileCacheInner {
                local_network_id: Mutex::new(String::new()),
            })
        }

        pub fn get_instance() -> &'static ProfileCache {
            &ProfileCache
        }

        pub fn get_local_network_id(&self) -> String {
            Self::inner()
                .local_network_id
                .lock()
                .ok()
                .map(|g| g.clone())
                .unwrap_or_default()
        }
    }
}

// ---------------------------------------------------------------------------
// SwitchProfileManager singleton
// ---------------------------------------------------------------------------

static INSTANCE: OnceCell<SwitchProfileManager> = OnceCell::new();

pub struct SwitchProfileManager {
    /// Mutex serialising access to switch profile store
    /// (replaces C++ switchProfileMutex_).
    switch_profile_mutex: Mutex<()>,
}

impl SwitchProfileManager {
    /// Get the singleton instance (legacy name).
    pub fn get_instance() -> &'static SwitchProfileManager {
        INSTANCE.get_or_init(|| SwitchProfileManager {
            switch_profile_mutex: Mutex::new(()),
        })
    }

    /// Get the singleton instance.
    pub fn instance() -> &'static SwitchProfileManager {
        Self::get_instance()
    }

    // ------------------------------------------------------------------
    // Lifecycle
    // ------------------------------------------------------------------

    pub fn init(&self) -> DpResult<()> {
        info!("{}: init called", TAG);

        switch_adapter_stub::SwitchAdapter::get_instance().init();

        let res = switch_adapter_stub::SwitchAdapter::get_instance()
            .subscribe_switch_data(APP_ID);
        if res.is_err() {
            error!(
                "{}: SubscribeSwitchData failed, err={:?}",
                TAG, res
            );
            return Err(DpError::DeviceProfileManagerInitFail);
        }

        Ok(())
    }

    pub fn uninit(&self) -> DpResult<()> {
        info!("{}: uninit called", TAG);

        let res = switch_adapter_stub::SwitchAdapter::get_instance()
            .unsubscribe_switch_data(APP_ID);
        if res.is_err() {
            error!(
                "{}: UnsubscribeSwitchData failed, err={:?}",
                TAG, res
            );
            return Err(DpError::DeviceProfileManagerUninitFail);
        }

        Ok(())
    }

    pub fn reinit(&self) -> DpResult<()> {
        info!("{}: reinit called", TAG);
        self.uninit()?;
        self.init()
    }

    // ------------------------------------------------------------------
    // PutCharacteristicProfile
    // ------------------------------------------------------------------

    pub fn put_characteristic_profile(
        &self,
        char_profile: &CharacteristicProfile,
    ) -> DpResult<()> {
        debug!("{}: put_characteristic_profile", TAG);
        let res;
        {
            let _lock = self.switch_profile_mutex.lock().map_err(|_| {
                DpError::DeviceProfileManagerPutFail
            })?;
            res = profile_control_utils_stub::put_switch_characteristic_profile(
                APP_ID,
                char_profile,
            );
        }
        if res.is_err() {
            error!(
                "{}: PutCharacteristicProfile fail, err={:?}",
                TAG, res
            );
            return res;
        }
        debug!("{}: PutCharacteristicProfile success", TAG);
        Ok(())
    }

    // ------------------------------------------------------------------
    // PutCharacteristicProfileBatch
    // ------------------------------------------------------------------

    pub fn put_characteristic_profile_batch(
        &self,
        char_profiles: &[CharacteristicProfile],
    ) -> DpResult<()> {
        info!(
            "{}: put_characteristic_profile_batch size={}",
            TAG,
            char_profiles.len()
        );
        let res;
        {
            let _lock = self.switch_profile_mutex.lock().map_err(|_| {
                DpError::DeviceProfileManagerPutFail
            })?;
            res =
                profile_control_utils_stub::put_switch_characteristic_profile_batch(
                    APP_ID,
                    char_profiles,
                );
        }
        if res.is_err() {
            error!(
                "{}: PutCharacteristicProfileBatch fail, err={:?}",
                TAG, res
            );
            return res;
        }
        debug!("{}: PutCharacteristicProfileBatch success", TAG);
        Ok(())
    }

    // ------------------------------------------------------------------
    // GetCharacteristicProfile
    // ------------------------------------------------------------------

    pub fn get_characteristic_profile(
        &self,
        device_id: &str,
        service_name: &str,
        characteristic_key: &str,
        char_profile: &mut CharacteristicProfile,
    ) -> DpResult<()> {
        let res;
        {
            let _lock = self.switch_profile_mutex.lock().map_err(|_| {
                DpError::DeviceProfileManagerGetFail
            })?;
            res =
                profile_control_utils_stub::get_switch_characteristic_profile(
                    APP_ID,
                    device_id,
                    service_name,
                    characteristic_key,
                    char_profile,
                );
        }
        if res.is_err() {
            error!(
                "{}: GetCharacteristicProfile fail, err={:?}",
                TAG, res
            );
            return res;
        }
        Ok(())
    }

    // ------------------------------------------------------------------
    // GetSwitchData
    // ------------------------------------------------------------------

    /// Retrieve the switch data for the local device.
    pub fn get_switch_data(
        &self,
        local_switch: &mut u32,
        switch_length: &mut u32,
    ) -> DpResult<()> {
        info!("{}: get_switch_data", TAG);

        let net_id =
            profile_cache_stub::ProfileCache::get_instance()
                .get_local_network_id();

        switch_adapter_stub::SwitchAdapter::get_instance().get_switch(
            APP_ID,
            &net_id,
            local_switch,
            switch_length,
        )
    }

    // ------------------------------------------------------------------
    // SubscribeSwitchData / UnsubscribeSwitchData
    // ------------------------------------------------------------------

    /// Subscribe to switch data changes.
    pub fn subscribe_switch_data(&self, app_id: &str) -> DpResult<()> {
        info!("{}: subscribe_switch_data app_id={}", TAG, app_id);
        switch_adapter_stub::SwitchAdapter::get_instance()
            .subscribe_switch_data(app_id)
    }

    /// Unsubscribe from switch data changes.
    pub fn unsubscribe_switch_data(&self, app_id: &str) -> DpResult<()> {
        info!(
            "{}: unsubscribe_switch_data app_id={}",
            TAG, app_id
        );
        switch_adapter_stub::SwitchAdapter::get_instance()
            .unsubscribe_switch_data(app_id)
    }

    // ------------------------------------------------------------------
    // RefreshLocalSwitchProfile
    // ------------------------------------------------------------------

    /// Refresh the local switch profile from the underlying store.
    pub fn refresh_local_switch_profile(&self) -> DpResult<()> {
        debug!("{}: refresh_local_switch_profile", TAG);
        let res =
            profile_control_utils_stub::refresh_local_switch_profile(APP_ID);
        if res.is_err() {
            error!(
                "{}: RefreshLocalSwitchProfile fail, err={:?}",
                TAG, res
            );
            return res;
        }
        debug!(
            "{}: RefreshLocalSwitchProfile success",
            TAG
        );
        Ok(())
    }

    /// Retrieve local switch value from the DB (C++: GetLocalSwitchFromDB).
    pub fn get_local_switch_from_db(
        &self,
        local_switch: &mut u32,
        switch_length: &mut u32,
    ) -> DpResult<()> {
        info!("{}: get_local_switch_from_db", TAG);
        self.get_switch_data(local_switch, switch_length)
    }
}
