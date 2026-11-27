

use crate::{IKvAdapter, ProfileError, SyncMode};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;
use std::boxed::Box;
use std::fs;
use std::io::{self, Read, Write};
use std::path::PathBuf;

static GLOBAL_KV_STORE: Mutex<Option<HashMap<String, Arc<dyn KvStoreApi>>>> = Mutex::new(None);

fn ensure_global_store() -> &'static Mutex<Option<HashMap<String, Arc<dyn KvStoreApi>>>> {
    &GLOBAL_KV_STORE
}

const KV_DATA_DIR: &str = "kv_data";

/// Maximum number of entries allowed in a single PutBatch call.
pub const MAX_PROFILE_SIZE: usize = 10000;
pub const APP_ID_DEVICE_PROFILE: &str = "distributed_device_profile_service";
pub const DISTRIBUTED_KV_STORE_NAME: &str = "dp_kv_store";
const MAX_INIT_RETRY_TIMES: u32 = 30;
const INIT_RETRY_SLEEP_MS: u64 = 200;

/// Data types matching the C++ KvAdapter::DataType enum.
pub const TYPE_DYNAMICAL: i32 = 0;
pub const TYPE_STATICS: i32 = 1;
pub const TYPE_SWITCH: i32 = 2;
pub const TYPE_BUSINESS: i32 = 3;

fn sanitize_filename(name: &str) -> String {
    name.chars().map(|c| if c.is_alphanumeric() || c == '_' || c == '-' { c } else { '_' }).collect()
}

fn serialize_map(map: &HashMap<String, String>) -> io::Result<Vec<u8>> {
    let mut buf = Vec::new();
    buf.write_all(&(map.len() as u32).to_le_bytes())?;
    for (k, v) in map {
        write_string(&mut buf, k)?;
        write_string(&mut buf, v)?;
    }
    Ok(buf)
}

fn deserialize_map(bytes: &[u8]) -> io::Result<HashMap<String, String>> {
    let mut map = HashMap::new();
    if bytes.len() < 4 {
        return Ok(map);
    }
    let count = u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
    let mut offset = 4;
    for _ in 0..count {
        let (key, new_offset) = read_string(bytes, offset)?;
        offset = new_offset;
        let (value, new_offset) = read_string(bytes, offset)?;
        offset = new_offset;
        map.insert(key, value);
    }
    Ok(map)
}

fn write_string(buf: &mut Vec<u8>, s: &str) -> io::Result<()> {
    let len = s.len() as u32;
    buf.write_all(&len.to_le_bytes())?;
    buf.write_all(s.as_bytes())?;
    Ok(())
}

fn read_string(bytes: &[u8], offset: usize) -> io::Result<(String, usize)> {
    if offset + 4 > bytes.len() {
        return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "truncated string length"));
    }
    let len = u32::from_le_bytes([bytes[offset], bytes[offset+1], bytes[offset+2], bytes[offset+3]]) as usize;
    let start = offset + 4;
    if start + len > bytes.len() {
        return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "truncated string data"));
    }
    let s = String::from_utf8(bytes[start..start+len].to_vec()).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    Ok((s, start + len))
}

#[derive(Clone)]
pub struct KvDataChangeListener {
    callback: Option<Arc<dyn Fn(&str, &str) + Send + Sync + 'static>>,
}

impl KvDataChangeListener {
    pub fn new(_store_id: String) -> Self {
        KvDataChangeListener { callback: None }
    }

    pub fn set_callback(&mut self, cb: Box<dyn Fn(&str, &str) + Send + Sync + 'static>) {
        self.callback = Some(Arc::from(cb));
    }

    fn on_data_change(&self, key: &str, value: &str) {
        if let Some(ref cb) = self.callback {
            cb(key, value);
        }
    }
}

#[derive(Clone)]
pub struct KvSyncCompletedListener {
    callback: Option<Arc<dyn Fn() + Send + Sync + 'static>>,
}

impl KvSyncCompletedListener {
    pub fn new(_store_id: String) -> Self {
        KvSyncCompletedListener { callback: None }
    }

    pub fn set_callback(&mut self, cb: Box<dyn Fn() + Send + Sync + 'static>) {
        self.callback = Some(Arc::from(cb));
    }

    fn on_sync_completed(&self) {
        if let Some(ref cb) = self.callback {
            cb();
        }
    }
}

#[derive(Clone)]
pub struct KvDeathRecipient {
    callback: Option<Arc<dyn Fn() + Send + Sync + 'static>>,
}

impl KvDeathRecipient {
    pub fn new(_store_id: String) -> Self {
        KvDeathRecipient { callback: None }
    }

    pub fn set_callback(&mut self, cb: Box<dyn Fn() + Send + Sync + 'static>) {
        self.callback = Some(Arc::from(cb));
    }

    fn on_death(&self) {
        if let Some(ref cb) = self.callback {
            cb();
        }
    }
}

// KvStoreApi trait: abstraction for distributed KV store implementations.
pub trait KvStoreApi: Send + Sync {
    fn put(&self, key: &str, value: &str) -> Result<(), ProfileError>;
    fn get(&self, key: &str) -> Result<String, ProfileError>;
    fn delete(&self, key: &str) -> Result<(), ProfileError>;
    fn put_batch(&self, batch: &HashMap<String, String>) -> Result<(), ProfileError>;
    fn get_by_prefix(&self, prefix: &str, out: &mut HashMap<String, String>) -> Result<(), ProfileError>;
    fn delete_by_prefix(&self, prefix: &str) -> Result<(), ProfileError>;
    fn register_data_change_listener(&self, listener: KvDataChangeListener) -> Result<(), ProfileError>;
    fn register_sync_completed_listener(&self, listener: KvSyncCompletedListener) -> Result<(), ProfileError>;
    fn register_death_listener(&self, listener: KvDeathRecipient) -> Result<(), ProfileError>;
    fn register_switch_data_callback(&self, cb: Box<dyn Fn(&str, &str) + Send + Sync>);
    fn sync(&self, devices: &[String], mode: SyncMode) -> Result<(), ProfileError>;
    fn fire_data_change_listeners(&self, _key: &str, _value: &str) {}
    fn fire_sync_completed_listeners(&self) {}
    fn fire_death_listeners(&self) {}
}

struct FileKvStore {
    service_name: String,
    store_id: String,
    path: PathBuf,
    data: Mutex<HashMap<String, String>>,
    data_change_listeners: Mutex<Vec<KvDataChangeListener>>,
    sync_listeners: Mutex<Vec<KvSyncCompletedListener>>,
    death_listeners: Mutex<Vec<KvDeathRecipient>>,
    switch_data_callbacks: Mutex<Vec<Box<dyn Fn(&str, &str) + Send + Sync>>>,
}

impl FileKvStore {
    fn new(service_name: &str, store_id: &str) -> io::Result<Self> {
        fs::create_dir_all(KV_DATA_DIR)?;
        let mut path = PathBuf::from(KV_DATA_DIR);
        path.push(format!("{}_{}.kv", sanitize_filename(service_name), sanitize_filename(store_id)));
        let mut store = FileKvStore {
            service_name: service_name.to_owned(),
            store_id: store_id.to_owned(),
            path,
            data: Mutex::new(HashMap::new()),
            data_change_listeners: Mutex::new(Vec::new()),
            sync_listeners: Mutex::new(Vec::new()),
            death_listeners: Mutex::new(Vec::new()),
            switch_data_callbacks: Mutex::new(Vec::new()),
        };
        if store.path.exists() {
            let bytes = fs::read(&store.path).map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;
            let map = deserialize_map(&bytes)?;
            *store.data.lock().unwrap() = map;
        }
        Ok(store)
    }

    fn save_map(&self, map: &HashMap<String, String>) -> Result<(), ProfileError> {
        let bytes = serialize_map(map).map_err(|_| ProfileError::InternalError)?;
        fs::write(&self.path, bytes).map_err(|_| ProfileError::InternalError)?;
        Ok(())
    }
}

impl KvStoreApi for FileKvStore {
    fn put(&self, key: &str, value: &str) -> Result<(), ProfileError> {
        let (inserted_key, inserted_value) = {
            let mut map = self.data.lock().map_err(|_| ProfileError::InternalError)?;
            map.insert(key.to_string(), value.to_string());
            self.save_map(&map)?;
            let callbacks = self.switch_data_callbacks.lock().map_err(|_| ProfileError::InternalError)?;
            for cb in callbacks.iter() {
                cb(key, value);
            }
            (key.to_string(), value.to_string())
        };
        self.fire_data_change_listeners(&inserted_key, &inserted_value);
        Ok(())
    }

    fn get(&self, key: &str) -> Result<String, ProfileError> {
        let map = self.data.lock().map_err(|_| ProfileError::InternalError)?;
        map.get(key).cloned().ok_or(ProfileError::KvGetFail)
    }

    fn delete(&self, key: &str) -> Result<(), ProfileError> {
        let mut map = self.data.lock().map_err(|_| ProfileError::InternalError)?;
        map.remove(key);
        self.save_map(&map)?;
        Ok(())
    }

    fn put_batch(&self, batch: &HashMap<String, String>) -> Result<(), ProfileError> {
        if batch.is_empty() || batch.len() > MAX_PROFILE_SIZE {
            return Err(ProfileError::InvalidParams);
        }
        let changed_keys: Vec<String> = {
            let mut map = self.data.lock().map_err(|_| ProfileError::InternalError)?;
            for (k, v) in batch {
                map.insert(k.clone(), v.clone());
            }
            self.save_map(&map)?;
            batch.keys().cloned().collect()
        };
        for key in &changed_keys {
            if let Some(value) = batch.get(key) {
                self.fire_data_change_listeners(key, value);
            }
        }
        Ok(())
    }

    fn get_by_prefix(&self, prefix: &str, out: &mut HashMap<String, String>) -> Result<(), ProfileError> {
        let map = self.data.lock().map_err(|_| ProfileError::InternalError)?;
        for (k, v) in map.iter() {
            if k.starts_with(prefix) {
                out.insert(k.clone(), v.clone());
            }
        }
        Ok(())
    }

    fn delete_by_prefix(&self, prefix: &str) -> Result<(), ProfileError> {
        let mut map = self.data.lock().map_err(|_| ProfileError::InternalError)?;
        let keys: Vec<String> = map.keys().filter(|k| k.starts_with(prefix)).cloned().collect();
        for k in keys {
            map.remove(&k);
        }
        self.save_map(&map)?;
        Ok(())
    }

    fn register_data_change_listener(&self, listener: KvDataChangeListener) -> Result<(), ProfileError> {
        self.data_change_listeners.lock().map_err(|_| ProfileError::InternalError)?.push(listener);
        Ok(())
    }

    fn register_sync_completed_listener(&self, listener: KvSyncCompletedListener) -> Result<(), ProfileError> {
        self.sync_listeners.lock().map_err(|_| ProfileError::InternalError)?.push(listener);
        Ok(())
    }

    fn register_death_listener(&self, listener: KvDeathRecipient) -> Result<(), ProfileError> {
        self.death_listeners.lock().map_err(|_| ProfileError::InternalError)?.push(listener);
        Ok(())
    }

    fn register_switch_data_callback(&self, cb: Box<dyn Fn(&str, &str) + Send + Sync>) {
        self.switch_data_callbacks.lock().unwrap().push(cb);
    }

    fn sync(&self, devices: &[String], mode: SyncMode) -> Result<(), ProfileError> {
        // Mock sync: copy data between local file stores.
        for device_id in devices {
            let device_handle = KvStoreHandle::get_store(&self.service_name, device_id, TYPE_DYNAMICAL)?;
            let mut current_entries = HashMap::new();
            self.get_by_prefix("", &mut current_entries)?;
            let mut device_entries = HashMap::new();
            device_handle.get_by_prefix("", &mut device_entries)?;
            if !current_entries.is_empty() {
                device_handle.put_batch(&current_entries)?;
            }
            if !device_entries.is_empty() {
                // Put batch into self (this store) using the trait method.
                // Since self is &FileKvStore, we can call put_batch directly.
                self.put_batch(&device_entries)?;
            }
        }
        self.fire_sync_completed_listeners();
        Ok(())
    }

    fn fire_data_change_listeners(&self, key: &str, value: &str) {
        let listeners = self.data_change_listeners.lock().unwrap();
        for listener in listeners.iter() {
            listener.on_data_change(key, value);
        }
    }

    fn fire_sync_completed_listeners(&self) {
        let listeners = self.sync_listeners.lock().unwrap();
        for listener in listeners.iter() {
            listener.on_sync_completed();
        }
    }

    fn fire_death_listeners(&self) {
        let listeners = self.death_listeners.lock().unwrap();
        for listener in listeners.iter() {
            listener.on_death();
        }
    }
}

/// A handle to a specific distributed KV store.
#[derive(Clone)]
pub struct KvStoreHandle {
    store_id: String,
    store: Arc<dyn KvStoreApi>,
}

#[cfg(feature = "ohos")]
mod ohos_impl {
    use super::*;

    #[cfg(ohos_kv_real)]
    extern "C" {
        fn OhosKV_GetKVStore(
            appId: *const std::os::raw::c_char,
            storeId: *const std::os::raw::c_char,
            type_: i32,
            errorCode: *mut i32,
        ) -> *mut std::ffi::c_void;

        fn OhosKV_Put(
            store: *mut std::ffi::c_void,
            key: *const std::os::raw::c_char,
            value: *const std::os::raw::c_char,
        ) -> i32;

        fn OhosKV_Get(
            store: *mut std::ffi::c_void,
            key: *const std::os::raw::c_char,
            value: *mut std::os::raw::c_char,
            maxLen: u32,
        ) -> i32;

        fn OhosKV_Delete(
            store: *mut std::ffi::c_void,
            key: *const std::os::raw::c_char,
        ) -> i32;

        fn OhosKV_GetByPrefix(
            store: *mut std::ffi::c_void,
            prefix: *const std::os::raw::c_char,
            callback: Option<
                unsafe extern "C" fn(
                    key: *const std::os::raw::c_char,
                    value: *const std::os::raw::c_char,
                    context: *mut std::ffi::c_void,
                ),
            >,
            context: *mut std::ffi::c_void,
        ) -> i32;

        fn OhosKV_DeleteByPrefix(
            store: *mut std::ffi::c_void,
            prefix: *const std::os::raw::c_char,
        ) -> i32;

        fn OhosKV_RegisterDataChangeListener(
            store: *mut std::ffi::c_void,
            callback: Option<
                unsafe extern "C" fn(
                    key: *const std::os::raw::c_char,
                    value: *const std::os::raw::c_char,
                    context: *mut std::ffi::c_void,
                ),
            >,
            context: *mut std::ffi::c_void,
        ) -> i32;

        fn OhosKV_RegisterSyncCompletedListener(
            store: *mut std::ffi::c_void,
            callback: Option<unsafe extern "C" fn(context: *mut std::ffi::c_void)>,
            context: *mut std::ffi::c_void,
        ) -> i32;

        fn OhosKV_RegisterDeathListener(
            store: *mut std::ffi::c_void,
            callback: Option<unsafe extern "C" fn(context: *mut std::ffi::c_void)>,
            context: *mut std::ffi::c_void,
        ) -> i32;

        fn OhosKV_Sync(
            store: *mut std::ffi::c_void,
            devices: *const *const std::os::raw::c_char,
            devCount: u32,
            mode: i32,
        ) -> i32;

        fn OhosKV_CloseStore(store: *mut std::ffi::c_void);
    }

    #[cfg(ohos_kv_real)]
    use std::sync::atomic::{AtomicBool, Ordering};

    #[cfg(ohos_kv_real)]
    pub struct OhosDistributedKvStore {
        store: std::sync::atomic::AtomicPtr<std::ffi::c_void>,
        alive: AtomicBool,
        data_change_listeners: Mutex<Vec<KvDataChangeListener>>,
        sync_listeners: Mutex<Vec<KvSyncCompletedListener>>,
        death_listeners: Mutex<Vec<KvDeathRecipient>>,
        switch_data_callbacks: Mutex<Vec<Box<dyn Fn(&str, &str) + Send + Sync>>>,
    }

    #[cfg(ohos_kv_real)]
    const MAX_VALUE_SIZE: usize = 4096;

    #[cfg(ohos_kv_real)]
    extern "C" fn data_change_callback(
        key: *const std::os::raw::c_char,
        value: *const std::os::raw::c_char,
        context: *mut std::ffi::c_void,
    ) {
        let store = unsafe { &*(context as *const OhosDistributedKvStore) };
        if !store.alive.load(Ordering::Acquire) {
            return;
        }
        let k = unsafe { std::ffi::CStr::from_ptr(key) }.to_string_lossy();
        let v = unsafe { std::ffi::CStr::from_ptr(value) }.to_string_lossy();
        store.fire_data_change_listeners(&k, &v);
    }

    #[cfg(ohos_kv_real)]
    extern "C" fn sync_completed_callback(context: *mut std::ffi::c_void) {
        let store = unsafe { &*(context as *const OhosDistributedKvStore) };
        if store.alive.load(Ordering::Acquire) {
            store.fire_sync_completed_listeners();
        }
    }

    #[cfg(ohos_kv_real)]
    extern "C" fn death_callback(context: *mut std::ffi::c_void) {
        let store = unsafe { &*(context as *const OhosDistributedKvStore) };
        if store.alive.load(Ordering::Acquire) {
            store.fire_death_listeners();
        }
    }

    #[cfg(ohos_kv_real)]
    impl OhosDistributedKvStore {
        pub fn new(
            service_name: &str,
            store_id: &str,
            data_type: i32,
        ) -> Result<Self, ProfileError> {
            let c_app = std::ffi::CString::new(service_name)
                .map_err(|_| ProfileError::InvalidParams)?;
            let c_store = std::ffi::CString::new(store_id)
                .map_err(|_| ProfileError::InvalidParams)?;
            let mut error_code: i32 = 0;
            let ptr = unsafe {
                OhosKV_GetKVStore(
                    c_app.as_ptr() as *const std::os::raw::c_char,
                    c_store.as_ptr() as *const std::os::raw::c_char,
                    data_type,
                    &mut error_code,
                )
            };
            if ptr.is_null() || error_code != 0 {
                return Err(ProfileError::KvInitFail);
            }
            let store = std::sync::atomic::AtomicPtr::new(ptr);
            Ok(Self {
                store,
                alive: AtomicBool::new(true),
                data_change_listeners: Mutex::new(Vec::new()),
                sync_listeners: Mutex::new(Vec::new()),
                death_listeners: Mutex::new(Vec::new()),
                switch_data_callbacks: Mutex::new(Vec::new()),
            })
        }
    }

    #[cfg(ohos_kv_real)]
    impl Drop for OhosDistributedKvStore {
        fn drop(&mut self) {
            self.alive.store(false, Ordering::Release);
            let ptr = self.store.swap(std::ptr::null_mut(), Ordering::Release);
            if !ptr.is_null() {
                unsafe { OhosKV_CloseStore(ptr); }
            }
        }
    }

    #[cfg(ohos_kv_real)]
    impl KvStoreApi for OhosDistributedKvStore {
        fn put(&self, key: &str, value: &str) -> Result<(), ProfileError> {
            let ptr = self.store.load(Ordering::Acquire);
            if ptr.is_null() {
                return Err(ProfileError::KvInitFail);
            }
            let c_key = std::ffi::CString::new(key).map_err(|_| ProfileError::InvalidParams)?;
            let c_val = std::ffi::CString::new(value).map_err(|_| ProfileError::InvalidParams)?;
            let ret = unsafe {
                OhosKV_Put(ptr, c_key.as_ptr() as *const std::os::raw::c_char, c_val.as_ptr() as *const std::os::raw::c_char)
            };
            if ret == 0 {
                Ok(())
            } else {
                Err(ProfileError::KvPutFail)
            }
        }

        fn get(&self, key: &str) -> Result<String, ProfileError> {
            let ptr = self.store.load(Ordering::Acquire);
            if ptr.is_null() {
                return Err(ProfileError::KvInitFail);
            }
            let c_key = std::ffi::CString::new(key).map_err(|_| ProfileError::InvalidParams)?;
            let mut buf = vec![0u8; MAX_VALUE_SIZE];
            let ret = unsafe {
                OhosKV_Get(
                    ptr,
                    c_key.as_ptr() as *const std::os::raw::c_char,
                    buf.as_mut_ptr() as *mut std::os::raw::c_char,
                    MAX_VALUE_SIZE as u32,
                )
            };
            if ret != 0 {
                return Err(ProfileError::KvGetFail);
            }
            let res = unsafe {
                std::ffi::CStr::from_ptr(buf.as_ptr() as *const std::os::raw::c_char)
                    .to_string_lossy()
                    .into_owned()
            };
            Ok(res)
        }

        fn delete(&self, key: &str) -> Result<(), ProfileError> {
            let ptr = self.store.load(Ordering::Acquire);
            if ptr.is_null() {
                return Err(ProfileError::KvInitFail);
            }
            let c_key = std::ffi::CString::new(key).map_err(|_| ProfileError::InvalidParams)?;
            let ret = unsafe {
                OhosKV_Delete(ptr, c_key.as_ptr() as *const std::os::raw::c_char)
            };
            if ret == 0 {
                Ok(())
            } else {
                Err(ProfileError::KvDeleteFail)
            }
        }

        fn put_batch(&self, batch: &HashMap<String, String>) -> Result<(), ProfileError> {
            if batch.len() > MAX_PROFILE_SIZE {
                return Err(ProfileError::InvalidParams);
            }
            for (k, v) in batch {
                self.put(k, v)?;
            }
            Ok(())
        }

        fn get_by_prefix(&self, prefix: &str, out: &mut HashMap<String, String>) -> Result<(), ProfileError> {
            let ptr = self.store.load(Ordering::Acquire);
            if ptr.is_null() {
                return Err(ProfileError::KvInitFail);
            }
            let c_prefix = std::ffi::CString::new(prefix).map_err(|_| ProfileError::InvalidParams)?;
            let pairs: Mutex<Vec<(String, String)>> = Mutex::new(Vec::new());
            let context = &pairs as *const Mutex<Vec<(String, String)>> as *mut std::ffi::c_void;
            extern "C" fn entry_callback(
                key: *const std::os::raw::c_char,
                value: *const std::os::raw::c_char,
                context: *mut std::ffi::c_void,
            ) {
                let pairs = unsafe { &*(context as *const Mutex<Vec<(String, String)>>) };
                let k = unsafe { std::ffi::CStr::from_ptr(key) }.to_string_lossy().into_owned();
                let v = unsafe { std::ffi::CStr::from_ptr(value) }.to_string_lossy().into_owned();
                pairs.lock().unwrap().push((k, v));
            }
            let ret = unsafe {
                OhosKV_GetByPrefix(
                    ptr,
                    c_prefix.as_ptr() as *const std::os::raw::c_char,
                    Some(entry_callback),
                    context,
                )
            };
            if ret != 0 {
                return Err(ProfileError::KvGetFail);
            }
            for (k, v) in pairs.lock().unwrap().drain(..) {
                out.insert(k, v);
            }
            Ok(())
        }

        fn delete_by_prefix(&self, prefix: &str) -> Result<(), ProfileError> {
            let ptr = self.store.load(Ordering::Acquire);
            if ptr.is_null() {
                return Err(ProfileError::KvInitFail);
            }
            let c_prefix = std::ffi::CString::new(prefix).map_err(|_| ProfileError::InvalidParams)?;
            let ret = unsafe {
                OhosKV_DeleteByPrefix(ptr, c_prefix.as_ptr() as *const std::os::raw::c_char)
            };
            if ret == 0 {
                Ok(())
            } else {
                Err(ProfileError::KvDeleteFail)
            }
        }

        fn register_data_change_listener(&self, listener: KvDataChangeListener) -> Result<(), ProfileError> {
            let mut listeners = self.data_change_listeners.lock().map_err(|_| ProfileError::InternalError)?;
            if listeners.is_empty() {
                let ptr = self.store.load(Ordering::Acquire);
                if ptr.is_null() {
                    return Err(ProfileError::KvInitFail);
                }
                let raw = self as *const Self as *mut std::ffi::c_void;
                let ret = unsafe {
                    OhosKV_RegisterDataChangeListener(ptr, Some(data_change_callback), raw)
                };
                if ret != 0 {
                    return Err(ProfileError::InternalError);
                }
            }
            listeners.push(listener);
            Ok(())
        }

        fn register_sync_completed_listener(&self, listener: KvSyncCompletedListener) -> Result<(), ProfileError> {
            let mut listeners = self.sync_listeners.lock().map_err(|_| ProfileError::InternalError)?;
            if listeners.is_empty() {
                let ptr = self.store.load(Ordering::Acquire);
                if ptr.is_null() {
                    return Err(ProfileError::KvInitFail);
                }
                let raw = self as *const Self as *mut std::ffi::c_void;
                let ret = unsafe {
                    OhosKV_RegisterSyncCompletedListener(ptr, Some(sync_completed_callback), raw)
                };
                if ret != 0 {
                    return Err(ProfileError::InternalError);
                }
            }
            listeners.push(listener);
            Ok(())
        }

        fn register_death_listener(&self, listener: KvDeathRecipient) -> Result<(), ProfileError> {
            let mut listeners = self.death_listeners.lock().map_err(|_| ProfileError::InternalError)?;
            if listeners.is_empty() {
                let ptr = self.store.load(Ordering::Acquire);
                if ptr.is_null() {
                    return Err(ProfileError::KvInitFail);
                }
                let raw = self as *const Self as *mut std::ffi::c_void;
                let ret = unsafe {
                    OhosKV_RegisterDeathListener(ptr, Some(death_callback), raw)
                };
                if ret != 0 {
                    return Err(ProfileError::InternalError);
                }
            }
            listeners.push(listener);
            Ok(())
        }

        fn register_switch_data_callback(&self, cb: Box<dyn Fn(&str, &str) + Send + Sync>) {
            self.switch_data_callbacks.lock().unwrap().push(cb);
        }

        fn sync(&self, devices: &[String], mode: SyncMode) -> Result<(), ProfileError> {
            let ptr = self.store.load(Ordering::Acquire);
            if ptr.is_null() {
                return Err(ProfileError::KvSyncFail);
            }
            let c_devices: Vec<std::ffi::CString> = devices
                .iter()
                .map(|s| std::ffi::CString::new(s.as_str()).map_err(|_| ProfileError::InvalidParams))
                .collect::<Result<_, _>>()?;
            let ptrs: Vec<*const std::os::raw::c_char> = c_devices
                .iter()
                .map(|s| s.as_ptr() as *const std::os::raw::c_char)
                .collect();
            let mode_int = match mode {
                SyncMode::Push => 1,
                SyncMode::Pull => 2,
                SyncMode::PushPull => 3,
            };
            let ret = unsafe {
                OhosKV_Sync(ptr, ptrs.as_ptr(), ptrs.len() as u32, mode_int)
            };
            if ret == 0 {
                Ok(())
            } else {
                Err(ProfileError::KvSyncFail)
            }
        }

        fn fire_data_change_listeners(&self, key: &str, value: &str) {
            let listeners = self.data_change_listeners.lock().unwrap();
            for listener in listeners.iter() {
                listener.on_data_change(key, value);
            }
        }

        fn fire_sync_completed_listeners(&self) {
            let listeners = self.sync_listeners.lock().unwrap();
            for listener in listeners.iter() {
                listener.on_sync_completed();
            }
        }

        fn fire_death_listeners(&self) {
            let listeners = self.death_listeners.lock().unwrap();
            for listener in listeners.iter() {
                listener.on_death();
            }
        }
    }

    pub fn try_create_ohos_store(
        service_name: &str,
        store_id: &str,
        data_type: i32,
    ) -> Option<Arc<dyn KvStoreApi>> {
        #[cfg(ohos_kv_real)]
        {
            match OhosDistributedKvStore::new(service_name, store_id, data_type) {
                Ok(store) => return Some(Arc::new(store)),
                Err(_) => return None,
            }
        }
        #[cfg(not(ohos_kv_real))]
        {
            None
        }
    }
}

#[cfg(not(feature = "ohos"))]
mod ohos_impl {
    use super::*;
    pub fn try_create_ohos_store(
        _service_name: &str,
        _store_id: &str,
        _data_type: i32,
    ) -> Option<Arc<dyn KvStoreApi>> {
        None
    }
}

fn create_kv_store(service_name: &str, store_id: &str, _data_type: i32) -> Result<Arc<dyn KvStoreApi>, ProfileError> {
    // Only the real OHOS distributed KV store is used; no fallback to local FileKvStore.
    // If the real store is not available (e.g., ohos feature disabled or OHOS adapter missing),
    // the creation must fail to preserve the C++ semantics.
    if let Some(store) = ohos_impl::try_create_ohos_store(service_name, store_id, _data_type) {
        return Ok(store);
    }
    Err(ProfileError::KvInitFail)
}

impl KvStoreHandle {
    pub fn get_store(service_name: &str, store_id: &str, store_type: i32) -> Result<Self, ProfileError> {
        let key = format!("{}::{}", service_name, store_id);
        let mut global = ensure_global_store().lock().map_err(|_| ProfileError::InternalError)?;
        if global.is_none() {
            *global = Some(HashMap::new());
        }
        let map = global.as_mut().unwrap();
        if !map.contains_key(&key) {
            let store = create_kv_store(service_name, store_id, store_type)?;
            map.insert(key.clone(), store);
        }
        let store = Arc::clone(map.get(&key).unwrap());
        Ok(KvStoreHandle {
            store_id: store_id.to_string(),
            store,
        })
    }

    pub fn put(&self, key: &str, value: &str) -> Result<(), ProfileError> {
        self.store.put(key, value)
    }

    pub fn get(&self, key: &str) -> Result<String, ProfileError> {
        self.store.get(key)
    }

    pub fn delete(&self, key: &str) -> Result<(), ProfileError> {
        self.store.delete(key)
    }

    pub fn put_batch(&self, batch: &HashMap<String, String>) -> Result<(), ProfileError> {
        self.store.put_batch(batch)
    }

    pub fn get_by_prefix(&self, prefix: &str, out: &mut HashMap<String, String>) -> Result<(), ProfileError> {
        self.store.get_by_prefix(prefix, out)
    }

    pub fn delete_by_prefix(&self, prefix: &str) -> Result<(), ProfileError> {
        self.store.delete_by_prefix(prefix)
    }

    pub fn register_data_change_listener(&self, listener: KvDataChangeListener) -> Result<(), ProfileError> {
        self.store.register_data_change_listener(listener)
    }

    pub fn register_switch_data_callback(&self, cb: Box<dyn Fn(&str, &str) + Send + Sync>) {
        self.store.register_switch_data_callback(cb);
    }

    pub fn register_sync_completed_listener(&self, listener: KvSyncCompletedListener) -> Result<(), ProfileError> {
        self.store.register_sync_completed_listener(listener)
    }

    pub fn register_death_listener(&self, listener: KvDeathRecipient) -> Result<(), ProfileError> {
        self.store.register_death_listener(listener)
    }

    pub fn sync(&self, devices: &[String], mode: SyncMode) -> Result<(), ProfileError> {
        self.store.sync(devices, mode)
    }

    /// Register a death callback with the underlying store.
    pub fn register_death_callback(&self, cb: Arc<dyn Fn() + Send + Sync + 'static>) -> Result<(), ProfileError> {
        let mut listener = KvDeathRecipient::new(self.store_id.clone());
        listener.set_callback(Box::new(move || cb()));
        self.register_death_listener(listener)
    }

    /// Trigger all registered death listeners. For testing purposes.
    pub fn trigger_death(&self) {
        self.store.fire_death_listeners();
    }

    /// Test utility: fire all registered data change listeners.
    pub fn fire_data_change_listeners(&self, key: &str, value: &str) {
        self.store.fire_data_change_listeners(key, value);
    }

    /// Test utility: fire all registered sync completed listeners.
    pub fn fire_sync_completed_listeners(&self) {
        self.store.fire_sync_completed_listeners();
    }

    /// Test utility: fire all registered death listeners.
    pub fn fire_death_listeners(&self) {
        self.store.fire_death_listeners();
    }
}

/// Test utility: fire data change listeners for the store identified by store_id.
pub fn trigger_kv_data_change(store_id: &str, key: &str, value: &str) {
    let global = ensure_global_store().lock().unwrap();
    if let Some(ref map) = *global {
        for (k, store) in map.iter() {
            if let Some((_, sid)) = k.rsplit_once("::") {
                if sid == store_id {
                    store.fire_data_change_listeners(key, value);
                    return;
                }
            }
        }
    }
    panic!("store with id '{}' not found", store_id);
}

/// Test utility: fire sync completed listeners for the store identified by store_id.
pub fn trigger_kv_sync_completed(store_id: &str) {
    let global = ensure_global_store().lock().unwrap();
    if let Some(ref map) = *global {
        for (k, store) in map.iter() {
            if let Some((_, sid)) = k.rsplit_once("::") {
                if sid == store_id {
                    store.fire_sync_completed_listeners();
                    return;
                }
            }
        }
    }
    panic!("store with id '{}' not found", store_id);
}

/// Test utility: fire death listeners for the store identified by store_id.
pub fn trigger_kv_death(store_id: &str) {
    let global = ensure_global_store().lock().unwrap();
    if let Some(ref map) = *global {
        for (k, store) in map.iter() {
            if let Some((_, sid)) = k.rsplit_once("::") {
                if sid == store_id {
                    store.fire_death_listeners();
                    return;
                }
            }
        }
    }
    panic!("store with id '{}' not found", store_id);
}

pub struct KVAdapter {
    service_name: String,
    store_id: String,
    store_type: i32,
    data_listener: KvDataChangeListener,
    sync_listener: KvSyncCompletedListener,
    death_listener: KvDeathRecipient,
    store_handle: Option<KvStoreHandle>,
}

impl KVAdapter {
    pub fn new(
        service_name: String,
        store_id: String,
        store_type: i32,
        data_listener: KvDataChangeListener,
        sync_listener: KvSyncCompletedListener,
        death_listener: KvDeathRecipient,
    ) -> Self {
        KVAdapter {
            service_name,
            store_id,
            store_type,
            data_listener,
            sync_listener,
            death_listener,
            store_handle: None,
        }
    }

    fn retry_get_store(&self) -> Result<KvStoreHandle, ProfileError> {
        let mut retries = MAX_INIT_RETRY_TIMES;
        while retries > 0 {
            match KvStoreHandle::get_store(&self.service_name, &self.store_id, self.store_type) {
                Ok(handle) => return Ok(handle),
                Err(_) => {
                    if retries == 1 {
                        return Err(ProfileError::KvInitFail);
                    }
                }
            }
            thread::sleep(Duration::from_millis(INIT_RETRY_SLEEP_MS));
            retries -= 1;
        }
        Err(ProfileError::KvInitFail)
    }
}

impl IKvAdapter for KVAdapter {
    fn init(&mut self) -> Result<(), ProfileError> {
        let handle = self.retry_get_store()?;
        self.store_handle = Some(handle.clone());
        // C++ init ignores listener registration errors; register best-effort.
        let _ = handle.register_sync_completed_listener(self.sync_listener.clone());
        let _ = handle.register_death_listener(self.death_listener.clone());
        let _ = handle.register_data_change_listener(self.data_listener.clone());
        Ok(())
    }

    fn uninit(&mut self) {
        self.store_handle = None;
    }

    fn put(&self, key: &str, value: &str) -> Result<(), ProfileError> {
        let handle = self.store_handle.as_ref().ok_or(ProfileError::KvInitFail)?;
        handle.put(key, value)
    }

    fn put_batch(&self, batch: &HashMap<String, String>) -> Result<(), ProfileError> {
        let handle = self.store_handle.as_ref().ok_or(ProfileError::KvInitFail)?;
        handle.put_batch(batch)
    }

    fn get(&self, key: &str) -> Result<String, ProfileError> {
        let handle = self.store_handle.as_ref().ok_or(ProfileError::KvInitFail)?;
        handle.get(key)
    }

    fn get_by_prefix(&self, prefix: &str, out: &mut HashMap<String, String>) -> Result<(), ProfileError> {
        let handle = self.store_handle.as_ref().ok_or(ProfileError::KvInitFail)?;
        handle.get_by_prefix(prefix, out)
    }

    fn delete(&self, key: &str) -> Result<(), ProfileError> {
        let handle = self.store_handle.as_ref().ok_or(ProfileError::KvInitFail)?;
        handle.delete(key)
    }

    fn delete_by_prefix(&self, prefix: &str) -> Result<(), ProfileError> {
        let handle = self.store_handle.as_ref().ok_or(ProfileError::KvInitFail)?;
        handle.delete_by_prefix(prefix)
    }

    fn sync(&self, devices: &[String], mode: crate::SyncMode) -> Result<(), ProfileError> {
        let handle = self.store_handle.as_ref().ok_or(ProfileError::KvInitFail)?;
        handle.sync(devices, mode)
    }

    fn register_data_change_listener(&self) -> Result<(), ProfileError> {
        // already registered in init; keep as no-op for backward compat
        Ok(())
    }

    fn register_switch_data_callback(&self, cb: Box<dyn Fn(&str, &str) + Send + Sync>) -> Result<(), ProfileError> {
        let handle = self.store_handle.as_ref().ok_or(ProfileError::KvInitFail)?;
        handle.register_switch_data_callback(cb);
        Ok(())
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    use crate::IKvAdapter;
    use std::collections::HashMap;
    use std::sync::atomic::AtomicU32;

    static TEST_COUNTER: AtomicU32 = AtomicU32::new(0);

    fn unique_store_id() -> String {
        let id = TEST_COUNTER.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        format!("test_store_{}", id)
    }

    fn create_adapter() -> KVAdapter {
        let store_id = unique_store_id();
        KVAdapter::new(
            "test_service".to_string(),
            store_id.clone(),
            TYPE_DYNAMICAL,
            KvDataChangeListener::new(store_id.clone()),
            KvSyncCompletedListener::new(store_id.clone()),
            KvDeathRecipient::new(store_id.clone()),
        )
    }

    #[test]
    fn test_init_and_put_get() {
        let mut adapter = create_adapter();
        adapter.init().unwrap();

        adapter.put("key1", "val1").unwrap();
        let val = adapter.get("key1").unwrap();
        assert_eq!(val, "val1");

        let err = adapter.get("missing").unwrap_err();
        assert_eq!(err, ProfileError::KvGetFail);
    }

    #[test]
    fn test_put_batch_size_limit() {
        let mut adapter = create_adapter();
        adapter.init().unwrap();

        // batch size less than or equal to MAX_PROFILE_SIZE should succeed
        let mut batch = HashMap::new();
        for i in 0..100 {
            batch.insert(format!("k{}", i), format!("v{}", i));
        }
        let res = adapter.put_batch(&batch);
        assert!(res.is_ok(), "put_batch with 100 entries should succeed");

        // batch size exceeding MAX_PROFILE_SIZE should still fail
        let mut oversized_batch = HashMap::new();
        for i in 0..(MAX_PROFILE_SIZE + 1) {
            oversized_batch.insert(format!("big{}", i), format!("v{}", i));
        }
        let res2 = adapter.put_batch(&oversized_batch);
        assert_eq!(res2, Err(ProfileError::InvalidParams));
    }

    #[test]
    fn test_put_batch_empty() {
        let mut adapter = create_adapter();
        adapter.init().unwrap();

        let res = adapter.put_batch(&HashMap::new());
        assert_eq!(res, Err(ProfileError::InvalidParams));
    }

    #[test]
    fn test_put_batch_duplicate_skip() {
        let mut adapter = create_adapter();
        adapter.init().unwrap();

        let mut batch = HashMap::new();
        batch.insert("k1".to_string(), "old".to_string());
        batch.insert("k2".to_string(), "val2".to_string());
        adapter.put_batch(&batch).unwrap();

        let mut batch2 = HashMap::new();
        batch2.insert("k1".to_string(), "old".to_string());
        batch2.insert("k3".to_string(), "val3".to_string());
        adapter.put_batch(&batch2).unwrap();

        assert_eq!(adapter.get("k1").unwrap(), "old");
        assert_eq!(adapter.get("k3").unwrap(), "val3");
    }

    #[test]
    fn test_get_by_prefix() {
        let mut adapter = create_adapter();
        adapter.init().unwrap();

        adapter.put("prefix_a", "1").unwrap();
        adapter.put("prefix_b", "2").unwrap();
        adapter.put("other_c", "3").unwrap();

        let mut out = HashMap::new();
        adapter.get_by_prefix("prefix_", &mut out).unwrap();
        assert_eq!(out.len(), 2);
        assert_eq!(out.get("prefix_a"), Some(&"1".to_string()));
        assert_eq!(out.get("prefix_b"), Some(&"2".to_string()));
    }

    #[test]
    fn test_delete() {
        let mut adapter = create_adapter();
        adapter.init().unwrap();

        adapter.put("key", "val").unwrap();
        adapter.delete("key").unwrap();
        assert_eq!(adapter.get("key").unwrap_err(), ProfileError::KvGetFail);
    }

    #[test]
    fn test_delete_by_prefix() {
        let mut adapter = create_adapter();
        adapter.init().unwrap();

        adapter.put("pref1", "v1").unwrap();
        adapter.put("pref2", "v2").unwrap();
        adapter.put("other", "v3").unwrap();

        adapter.delete_by_prefix("pref").unwrap();
        assert_eq!(adapter.get("pref1").unwrap_err(), ProfileError::KvGetFail);
        assert_eq!(adapter.get("pref2").unwrap_err(), ProfileError::KvGetFail);
        assert_eq!(adapter.get("other").unwrap(), "v3");
    }

    #[test]
    fn test_init_retries() {
        let mut adapter = create_adapter();
        adapter.init().unwrap();
        assert!(adapter.store_handle.is_some());
    }

    #[test]
    fn test_sync_noop() {
        let mut adapter1 = create_adapter();
        adapter1.init().unwrap();
        adapter1.put("key1", "value1").unwrap();

        let store_id2 = "device2";
        let mut adapter2 = KVAdapter::new(
            "test_service".to_string(),
            store_id2.to_string(),
            TYPE_DYNAMICAL,
            KvDataChangeListener::new(store_id2.to_string()),
            KvSyncCompletedListener::new(store_id2.to_string()),
            KvDeathRecipient::new(store_id2.to_string()),
        );
        adapter2.init().unwrap();

        adapter1.sync(&[store_id2.to_string()], crate::SyncMode::PushPull).unwrap();

        let val = adapter2.get("key1").unwrap();
        assert_eq!(val, "value1");
    }


}