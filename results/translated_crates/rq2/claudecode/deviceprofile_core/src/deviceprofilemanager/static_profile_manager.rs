// Copyright (c) 2024-2025 Huawei Device Co., Ltd.
// Translated from: src/deviceprofilemanager/static_profile_manager.cpp
//
// StaticProfileManager singleton. Manages static capability profiles.
// Uses an AssetAdapter for secure storage and a ProfileCache for
// in-memory caching. Lifecycle: init / uninit / reinit.

use std::collections::HashMap;
use std::sync::Mutex;

use log::{debug, error, info, warn};
use once_cell::sync::OnceCell;

use crate::common::errors::{DpError, DpResult};
use crate::distributed_device_profile::interfaces::*;

use super::device_profile_manager::KvStoreTrait;

// ---------------------------------------------------------------------------
// Constants (from the C++ anon namespace)
// ---------------------------------------------------------------------------

const TAG: &str = "StaticProfileManager";
const _APP_ID: &str = "distributed_device_profile_service";
const _STORE_ID: &str = "dp_kv_static_store";

// From C++ StaticProfileManager header
const _STATIC_CAPABILITY_SVR_ID: &str = "static_capability";
const _STATIC_CAPABILITY_CHAR_ID: &str = "static_capability";

// ---------------------------------------------------------------------------
// ProfileCache / ProfileControlUtils stubs — see device_profile_manager.rs
// for the full KvStoreTrait-based stubs; here we import stubs needed locally.
// ---------------------------------------------------------------------------

mod profile_cache_stub {
    use std::collections::HashMap;
    use std::sync::Mutex;
    use once_cell::sync::OnceCell;

    use crate::common::errors::DpResult;
    use crate::distributed_device_profile::interfaces::CharacteristicProfile;

    static INSTANCE: OnceCell<ProfileCacheInner> = OnceCell::new();

    struct ProfileCacheInner {
        static_char_profiles: Mutex<HashMap<String, CharacteristicProfile>>,
    }

    pub struct ProfileCache;

    impl ProfileCache {
        fn inner() -> &'static ProfileCacheInner {
            INSTANCE.get_or_init(|| ProfileCacheInner {
                static_char_profiles: Mutex::new(HashMap::new()),
            })
        }

        pub fn get_instance() -> &'static ProfileCache {
            &ProfileCache
        }

        pub fn get_static_characteristic_profile(
            &self,
            _device_id: &str,
            _service_name: &str,
            _char_key: &str,
            _char_profile: &mut CharacteristicProfile,
        ) -> DpResult<()> {
            Err(crate::common::errors::DpError::DbNotFound)
        }

        pub fn add_static_char_profile_batch(
            &self,
            _profiles: &HashMap<String, CharacteristicProfile>,
        ) {
        }
    }
}

mod static_capability_loader_stub {
    use std::collections::HashMap;
    use crate::distributed_device_profile::interfaces::CharacteristicProfile;
    use once_cell::sync::OnceCell;

    static INSTANCE: OnceCell<StaticCapabilityLoader> = OnceCell::new();
    pub struct StaticCapabilityLoader;

    impl StaticCapabilityLoader {
        pub fn get_instance() -> &'static StaticCapabilityLoader {
            INSTANCE.get_or_init(|| StaticCapabilityLoader)
        }

        /// Load static capability profiles from a parsed capability value.
        pub fn load_static_profiles(
            &self,
            _device_id: &str,
            _capability_value: &str,
            _version: &str,
            _profiles: &mut HashMap<String, CharacteristicProfile>,
        ) {
            // In C++ this parses the JSON capability value and extracts
            // individual characteristic profiles. Stubbed for compilation.
        }
    }
}

mod profile_control_utils_stub {
    use crate::common::errors::DpResult;
    use crate::distributed_device_profile::interfaces::CharacteristicProfile;
    use super::KvStoreTrait;

    pub fn put_characteristic_profile(
        _kv: &dyn KvStoreTrait,
        _profile: &CharacteristicProfile,
    ) -> DpResult<()> {
        Err(crate::common::errors::DpError::DbPutFail)
    }

    pub fn get_characteristic_profile(
        _kv: &dyn KvStoreTrait,
        _device_id: &str,
        _service_name: &str,
        _characteristic_key: &str,
        _char_profile: &mut CharacteristicProfile,
    ) -> DpResult<()> {
        Err(crate::common::errors::DpError::DbGetFail)
    }

    pub fn get_all_characteristic_profile(
        _kv: &dyn KvStoreTrait,
        _char_profiles: &mut Vec<CharacteristicProfile>,
    ) -> DpResult<()> {
        Err(crate::common::errors::DpError::DbGetFail)
    }
}

mod profile_utils_stub {
    pub fn is_key_valid(key: &str) -> bool {
        !key.is_empty() && key.len() <= 4096
    }
    pub fn get_anony_string(s: &str) -> String {
        if s.len() <= 4 {
            return "****".to_string();
        }
        format!("{}{}", &s[..2], "***")
    }
    pub fn generate_char_profile_key(
        device_id: &str,
        service_name: &str,
        char_key: &str,
    ) -> String {
        format!(
            "CHAR_#{}#{}#{}",
            device_id, service_name, char_key
        )
    }
}

// ---------------------------------------------------------------------------
// StaticProfileManager singleton
// ---------------------------------------------------------------------------

static INSTANCE: OnceCell<StaticProfileManager> = OnceCell::new();

pub struct StaticProfileManager {
    /// Mutex serialising access to the static store (replaces C++ staticStoreMutex_).
    static_store_mutex: Mutex<()>,

    /// Underlying KV store for static profiles (wraps DistributedKv).
    static_profile_store: Mutex<Option<Box<dyn KvStoreTrait>>>,
}

impl StaticProfileManager {
    /// Get the singleton instance (legacy name).
    pub fn get_instance() -> &'static StaticProfileManager {
        INSTANCE.get_or_init(|| StaticProfileManager {
            static_store_mutex: Mutex::new(()),
            static_profile_store: Mutex::new(None),
        })
    }

    /// Get the singleton instance.
    pub fn instance() -> &'static StaticProfileManager {
        Self::get_instance()
    }

    /// Set the static KV store (called before init by higher layers).
    pub fn set_kv_store(&self, store: Box<dyn KvStoreTrait>) {
        let mut guard = self.static_profile_store.lock().unwrap();
        *guard = Some(store);
    }

    // ------------------------------------------------------------------
    // Lifecycle
    // ------------------------------------------------------------------

    pub fn init(&self) -> DpResult<()> {
        info!("{}: init called", TAG);

        let init_result;
        {
            let _lock = self.static_store_mutex.lock().map_err(|_| {
                DpError::DeviceProfileManagerInitFail
            })?;
            let mut store_guard = self.static_profile_store.lock().map_err(|_| {
                DpError::DeviceProfileManagerInitFail
            })?;

            if store_guard.is_none() {
                error!(
                    "{}: static_profile_store not registered; call set_kv_store() first",
                    TAG
                );
                return Err(DpError::KvStoreInitFail);
            }

            init_result = store_guard.as_mut().unwrap().init();
        }

        info!(
            "{}: Init finish, res: {:?}",
            TAG, init_result
        );
        init_result
    }

    pub fn uninit(&self) -> DpResult<()> {
        info!("{}: uninit called", TAG);

        {
            let _lock = self.static_store_mutex.lock().map_err(|_| {
                DpError::DeviceProfileManagerUninitFail
            })?;
            let mut store_guard = self.static_profile_store.lock().map_err(|_| {
                DpError::DeviceProfileManagerUninitFail
            })?;

            match *store_guard {
                Some(ref mut store) => {
                    store.uninit()?;
                }
                None => {
                    error!(
                        "{}: staticProfileStore_ is nullptr!",
                        TAG
                    );
                    return Err(DpError::NullPtr);
                }
            }
            *store_guard = None;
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
        let put_result;
        {
            let _lock = self.static_store_mutex.lock().map_err(|_| {
                DpError::DbPutFail
            })?;
            let store_guard = self.static_profile_store.lock().map_err(|_| {
                DpError::DbPutFail
            })?;
            match *store_guard {
                Some(ref store) => {
                    put_result =
                        profile_control_utils_stub::put_characteristic_profile(
                            store.as_ref(),
                            char_profile,
                        );
                }
                None => {
                    error!(
                        "{}: staticProfileStore is nullptr",
                        TAG
                    );
                    return Err(DpError::KvStoreGetFail);
                }
            }
        }
        info!(
            "{}: PutCharacteristicProfile result: {:?}!",
            TAG, put_result
        );
        put_result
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
        debug!("{}: get_characteristic_profile", TAG);

        if !profile_utils_stub::is_key_valid(device_id)
            || !profile_utils_stub::is_key_valid(service_name)
            || !profile_utils_stub::is_key_valid(characteristic_key)
        {
            error!("{}: Params are invalid!", TAG);
            return Err(DpError::InvalidParams);
        }

        debug!(
            "{}: deviceId={}, serviceName={}, charKey={}",
            TAG,
            profile_utils_stub::get_anony_string(device_id),
            service_name,
            characteristic_key
        );

        // Check cache first
        if profile_cache_stub::ProfileCache::get_instance()
            .get_static_characteristic_profile(
                device_id,
                service_name,
                characteristic_key,
                char_profile,
            )
            .is_ok()
        {
            debug!("{}: found in cache", TAG);
            return Ok(());
        }

        // Not in cache — load from KV store
        let mut static_capability_profile = CharacteristicProfile::default();
        let get_result;
        {
            let _lock = self.static_store_mutex.lock().map_err(|_| {
                DpError::DbGetFail
            })?;
            let store_guard = self.static_profile_store.lock().map_err(|_| {
                DpError::DbGetFail
            })?;
            match *store_guard {
                Some(ref store) => {
                    get_result =
                        profile_control_utils_stub::get_characteristic_profile(
                            store.as_ref(),
                            device_id,
                            _STATIC_CAPABILITY_SVR_ID,
                            _STATIC_CAPABILITY_CHAR_ID,
                            &mut static_capability_profile,
                        );
                }
                None => {
                    error!(
                        "{}: staticProfileStore is nullptr",
                        TAG
                    );
                    return Err(DpError::KvStoreGetFail);
                }
            }
        }

        if get_result.is_err() {
            error!(
                "{}: GetCharacteristicProfile fail, err={:?}",
                TAG, get_result
            );
            return get_result;
        }

        debug!(
            "{}: profile loaded from store",
            TAG
        );

        let mut static_info_profiles: HashMap<String, CharacteristicProfile> =
            HashMap::new();
        let gen_result = self.generate_static_info_profile(
            &static_capability_profile,
            &mut static_info_profiles,
        );
        if gen_result.is_err() {
            error!(
                "{}: GenerateStaticInfoProfile fail, err={:?}",
                TAG, gen_result
            );
            return gen_result;
        }

        let char_profile_key = profile_utils_stub::generate_char_profile_key(
            device_id,
            service_name,
            characteristic_key,
        );

        match static_info_profiles.get(&char_profile_key) {
            Some(profile) => {
                *char_profile = profile.clone();
            }
            None => {
                error!(
                    "{}: charKey not exist, deviceId={}, serviceName={}, characteristicKey={}",
                    TAG,
                    profile_utils_stub::get_anony_string(device_id),
                    service_name,
                    characteristic_key
                );
                return Err(DpError::DbNotFound);
            }
        }

        // Add all parsed profiles to cache
        profile_cache_stub::ProfileCache::get_instance()
            .add_static_char_profile_batch(&static_info_profiles);
        Ok(())
    }

    // ------------------------------------------------------------------
    // GetAllCharacteristicProfile (get_all_static_profiles)
    // ------------------------------------------------------------------

    pub fn get_all_static_profiles(
        &self,
        static_capability_profiles: &mut Vec<CharacteristicProfile>,
    ) -> DpResult<()> {
        debug!("{}: get_all_static_profiles", TAG);
        let get_all_result;
        {
            let _lock = self.static_store_mutex.lock().map_err(|_| {
                DpError::DbGetFail
            })?;
            let store_guard = self.static_profile_store.lock().map_err(|_| {
                DpError::DbGetFail
            })?;
            match *store_guard {
                Some(ref store) => {
                    get_all_result =
                        profile_control_utils_stub::get_all_characteristic_profile(
                            store.as_ref(),
                            static_capability_profiles,
                        );
                }
                None => {
                    error!(
                        "{}: staticProfileStore is nullptr",
                        TAG
                    );
                    return Err(DpError::KvStoreGetFail);
                }
            }
        }

        if get_all_result.is_err() {
            error!(
                "{}: GetAllCharacteristicProfile fail, err={:?}",
                TAG, get_all_result
            );
            return get_all_result;
        }
        Ok(())
    }

    /// Alias for get_all_static_profiles (used in C++ as GetAllCharacteristicProfile)
    pub fn get_all_characteristic_profile(
        &self,
        profiles: &mut Vec<CharacteristicProfile>,
    ) -> DpResult<()> {
        self.get_all_static_profiles(profiles)
    }

    /// Get all static capability as a single profile (compatibility with C++ api).
    pub fn get_static_capability(
        &self,
        device_id: &str,
        static_capability_profile: &mut CharacteristicProfile,
    ) -> DpResult<()> {
        debug!("{}: get_static_capability", TAG);

        if !profile_utils_stub::is_key_valid(device_id) {
            error!("{}: invalid device_id", TAG);
            return Err(DpError::InvalidParams);
        }

        {
            let _lock = self.static_store_mutex.lock().map_err(|_| {
                DpError::DbGetFail
            })?;
            let store_guard = self.static_profile_store.lock().map_err(|_| {
                DpError::DbGetFail
            })?;
            match *store_guard {
                Some(ref store) => {
                    profile_control_utils_stub::get_characteristic_profile(
                        store.as_ref(),
                        device_id,
                        _STATIC_CAPABILITY_SVR_ID,
                        _STATIC_CAPABILITY_CHAR_ID,
                        static_capability_profile,
                    )?;
                }
                None => {
                    error!(
                        "{}: staticProfileStore is nullptr",
                        TAG
                    );
                    return Err(DpError::KvStoreGetFail);
                }
            }
        }

        Ok(())
    }

    // ------------------------------------------------------------------
    // E2ESyncStaticProfile
    // ------------------------------------------------------------------

    /// Trigger end-to-end sync of static profiles for an online device.
    pub fn e2e_sync_static_profile(
        &self,
        device_info: &TrustedDeviceInfo,
    ) {
        info!("{}: e2e_sync_static_profile", TAG);

        if device_info.network_id.is_empty() {
            error!("{}: networkId is empty!", TAG);
            return;
        }

        if device_info.device_type != "OHOS" {
            info!(
                "{}: device is not ohbase. remoteNetworkId={}",
                TAG,
                profile_utils_stub::get_anony_string(
                    &device_info.network_id
                )
            );
            return;
        }

        {
            let _lock = self.static_store_mutex.lock();
            let store_guard = self.static_profile_store.lock();
            if let (Ok(_lock), Ok(store_guard)) = (_lock, store_guard) {
                if let Some(ref store) = *store_guard {
                    let sync_result = store.sync(
                        &[device_info.network_id.clone()],
                        SyncMode::PushPull,
                    );
                    if sync_result.is_err() {
                        error!(
                            "{}: E2ESyncStaticProfile fail, err={:?}",
                            TAG, sync_result
                        );
                        return;
                    }
                    info!("{}: E2ESyncStaticProfile success!", TAG);
                } else {
                    error!(
                        "{}: staticProfileStore is nullptr",
                        TAG
                    );
                }
            }
        }
    }

    // ------------------------------------------------------------------
    // Private helpers
    // ------------------------------------------------------------------

    /// Parse the static capability profile and expand into individual
    /// characteristic profiles (one per static feature).
    fn generate_static_info_profile(
        &self,
        static_capability_profile: &CharacteristicProfile,
        static_info_profiles: &mut HashMap<String, CharacteristicProfile>,
    ) -> DpResult<()> {
        debug!("{}: generate_static_info_profile", TAG);

        let char_value = &static_capability_profile.characteristic_value;

        // In C++ this parses the JSON with cJSON:
        //   { "StaticCapabilityVersion": "...", "StaticCapabilityValue": "..." }
        // For Rust we do a simple JSON parse via a stub.

        // Attempt to find the static_capability_version and value fields
        let (cap_version, cap_value) =
            self.parse_static_capability_json(char_value)?;

        static_capability_loader_stub::StaticCapabilityLoader::get_instance()
            .load_static_profiles(
                &static_capability_profile.device_id,
                &cap_value,
                &cap_version,
                static_info_profiles,
            );

        Ok(())
    }

    /// Parse the JSON content of a static capability profile.
    /// Returns (version, value) on success.
    fn parse_static_capability_json(
        &self,
        json_str: &str,
    ) -> DpResult<(String, String)> {
        if json_str.is_empty() {
            error!("{}: empty char value", TAG);
            return Err(DpError::AssetParseFail);
        }

        // Simple stub: in a real implementation we would use serde_json.
        // For now, return defaults to allow compilation.
        warn!(
            "{}: parse_static_capability_json is a stub; using defaults",
            TAG
        );
        Ok(("1.0.0".to_string(), json_str.to_string()))
    }
}
