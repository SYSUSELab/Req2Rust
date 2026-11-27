// 定义用户持久化接口 trait Persistence，以及 C 库回调桥接。

use std::os::raw::{c_char, c_int, c_void};
use std::sync::Mutex;
use std::ptr;
use crate::ffi;

// Constants for persistence error
const MQTTASYNC_SUCCESS: c_int = 0;
const MQTTCLIENT_PERSISTENCE_ERROR: c_int = -1;

// unit_id: unit.rust.persistence.interface
// description: 定义用户持久化抽象接口，供 MQTT 客户端在 QoS 1/2 消息发送过程中保存和恢复数据。所有写操作必须原子化，失败时不得部分写入；读操作在数据缺失或存储不可用时返回错误。
// requirements_refs: requirements://paho.mqtt.cpp/files/include_mqtt_iclient_persistence_h, requirements://paho.mqtt.cpp/files/src_iclient_persistence_cpp
// BEGIN GENERATED BODY unit.rust.persistence.interface
pub trait Persistence: Send {
    fn open(&mut self, client_id: &str, server_uri: &str) -> Result<(), crate::Error>;
    fn close(&mut self) -> Result<(), crate::Error>;
    fn put(&mut self, key: &str, buffers: Vec<&[u8]>) -> Result<(), crate::Error>;
    fn get(&mut self, key: &str) -> Result<Vec<u8>, crate::Error>;
    fn remove(&mut self, key: &str) -> Result<(), crate::Error>;
    fn keys(&self) -> Result<Vec<String>, crate::Error>;
    fn clear(&mut self) -> Result<(), crate::Error>;
    fn contains_key(&self, key: &str) -> bool;
}
// END GENERATED BODY unit.rust.persistence.interface

// Wrapper to provide interior mutability for the trait object.
pub(crate) struct PersistenceWrapper {
    inner: Mutex<Option<Box<dyn Persistence>>>,
}

impl PersistenceWrapper {
    pub(crate) fn new(p: Box<dyn Persistence>) -> Self {
        PersistenceWrapper { inner: Mutex::new(Some(p)) }
    }
}

// Static C callbacks that match the MQTTClient_persistence function pointers.
// We use unsafe extern "C" functions that receive the context (a *mut PersistenceWrapper).
pub(crate) unsafe extern "C" fn persistence_open_callback(
    handle: *mut *mut c_void,
    client_id: *const c_char,
    server_uri: *const c_char,
    context: *mut c_void,
) -> c_int {
    if context.is_null() || handle.is_null() { return MQTTCLIENT_PERSISTENCE_ERROR; }
    let wrapper: &PersistenceWrapper = unsafe { &*(context as *const PersistenceWrapper) };
    let mut guard = wrapper.inner.lock().unwrap();
    if let Some(ref mut pers) = *guard {
        let cid = if client_id.is_null() { "" } else { unsafe { std::ffi::CStr::from_ptr(client_id) }.to_str().unwrap_or("") };
        let suri = if server_uri.is_null() { "" } else { unsafe { std::ffi::CStr::from_ptr(server_uri) }.to_str().unwrap_or("") };
        match pers.open(cid, suri) {
            Ok(_) => {
                // set the handle to the context pointer, as expected by the C library.
                unsafe { *handle = context; }
                MQTTASYNC_SUCCESS
            }
            Err(_) => MQTTCLIENT_PERSISTENCE_ERROR,
        }
    } else {
        MQTTCLIENT_PERSISTENCE_ERROR
    }
}

pub(crate) unsafe extern "C" fn persistence_close_callback(
    context: *mut c_void,
) -> c_int {
    if context.is_null() { return MQTTCLIENT_PERSISTENCE_ERROR; }
    let wrapper: &PersistenceWrapper = unsafe { &*(context as *const PersistenceWrapper) };
    let mut guard = wrapper.inner.lock().unwrap();
    if let Some(ref mut pers) = *guard {
        match pers.close() {
            Ok(_) => MQTTASYNC_SUCCESS,
            Err(_) => MQTTCLIENT_PERSISTENCE_ERROR,
        }
    } else {
        MQTTCLIENT_PERSISTENCE_ERROR
    }
}

pub(crate) unsafe extern "C" fn persistence_put_callback(
    context: *mut c_void,
    key: *const c_char,
    bufcount: c_int,
    buffers: *const *const c_char,
    buflens: *const c_int,
) -> c_int {
    if context.is_null() { return MQTTCLIENT_PERSISTENCE_ERROR; }
    let wrapper: &PersistenceWrapper = unsafe { &*(context as *const PersistenceWrapper) };
    let mut guard = wrapper.inner.lock().unwrap();
    if let Some(ref mut pers) = *guard {
        let key_str = if key.is_null() { "" } else { unsafe { std::ffi::CStr::from_ptr(key) }.to_str().unwrap_or("") };
        let n = bufcount as usize;
        let mut bufs: Vec<&[u8]> = Vec::with_capacity(n);
        for i in 0..n {
            let buf_ptr = unsafe { *buffers.add(i) };
            let buf_len = unsafe { *buflens.add(i) as usize };
            if buf_ptr.is_null() { bufs.push(&[]); }
            else { bufs.push(unsafe { std::slice::from_raw_parts(buf_ptr as *const u8, buf_len) }); }
        }
        match pers.put(key_str, bufs) {
            Ok(_) => MQTTASYNC_SUCCESS,
            Err(_) => MQTTCLIENT_PERSISTENCE_ERROR,
        }
    } else {
        MQTTCLIENT_PERSISTENCE_ERROR
    }
}

pub(crate) unsafe extern "C" fn persistence_get_callback(
    context: *mut c_void,
    key: *const c_char,
    buffer: *mut *mut c_char,
    buflen: *mut c_int,
) -> c_int {
    if context.is_null() || buffer.is_null() || buflen.is_null() { return MQTTCLIENT_PERSISTENCE_ERROR; }
    let wrapper: &PersistenceWrapper = unsafe { &*(context as *const PersistenceWrapper) };
    let mut guard = wrapper.inner.lock().unwrap();
    if let Some(ref mut pers) = *guard {
        let key_str = if key.is_null() { "" } else { unsafe { std::ffi::CStr::from_ptr(key) }.to_str().unwrap_or("") };
        match pers.get(key_str) {
            Ok(data) => {
                let len = data.len();
                let buf = unsafe { ffi::MQTTAsync_malloc(len) as *mut u8 };
                if buf.is_null() { return MQTTCLIENT_PERSISTENCE_ERROR; }
                unsafe { ptr::copy_nonoverlapping(data.as_ptr(), buf, len); }
                unsafe { *buffer = buf as *mut c_char; }
                unsafe { *buflen = len as c_int; }
                MQTTASYNC_SUCCESS
            }
            Err(_) => MQTTCLIENT_PERSISTENCE_ERROR,
        }
    } else {
        MQTTCLIENT_PERSISTENCE_ERROR
    }
}

pub(crate) unsafe extern "C" fn persistence_remove_callback(
    context: *mut c_void,
    key: *const c_char,
) -> c_int {
    if context.is_null() { return MQTTCLIENT_PERSISTENCE_ERROR; }
    let wrapper: &PersistenceWrapper = unsafe { &*(context as *const PersistenceWrapper) };
    let mut guard = wrapper.inner.lock().unwrap();
    if let Some(ref mut pers) = *guard {
        let key_str = if key.is_null() { "" } else { unsafe { std::ffi::CStr::from_ptr(key) }.to_str().unwrap_or("") };
        match pers.remove(key_str) {
            Ok(_) => MQTTASYNC_SUCCESS,
            Err(_) => MQTTCLIENT_PERSISTENCE_ERROR,
        }
    } else {
        MQTTCLIENT_PERSISTENCE_ERROR
    }
}

pub(crate) unsafe extern "C" fn persistence_keys_callback(
    context: *mut c_void,
    keys: *mut *mut *mut c_char,
    nkeys: *mut c_int,
) -> c_int {
    if context.is_null() || keys.is_null() || nkeys.is_null() { return MQTTCLIENT_PERSISTENCE_ERROR; }
    let wrapper: &PersistenceWrapper = unsafe { &*(context as *const PersistenceWrapper) };
    let guard = wrapper.inner.lock().unwrap();
    if let Some(ref pers) = *guard {
        match pers.keys() {
            Ok(key_vec) => {
                let count = key_vec.len();
                if count == 0 {
                    unsafe { *keys = ptr::null_mut(); }
                    unsafe { *nkeys = 0; }
                    return MQTTASYNC_SUCCESS;
                }
                let key_ptr_arr = unsafe { ffi::MQTTAsync_malloc(count * std::mem::size_of::<*const c_char>()) as *mut *const c_char };
                if key_ptr_arr.is_null() { return MQTTCLIENT_PERSISTENCE_ERROR; }
                for (i, k) in key_vec.iter().enumerate() {
                    let key_bytes = k.as_bytes();
                    let len = key_bytes.len();
                    let buf = unsafe { ffi::MQTTAsync_malloc(len + 1) as *mut u8 };
                    if buf.is_null() {
                        // Free previously allocated strings to avoid leak; though this path is unlikely.
                        for j in 0..i {
                            unsafe { ffi::MQTTAsync_free(*key_ptr_arr.add(j) as *mut c_void); }
                        }
                        unsafe { ffi::MQTTAsync_free(key_ptr_arr as *mut c_void); }
                        return MQTTCLIENT_PERSISTENCE_ERROR;
                    }
                    unsafe {
                        ptr::copy_nonoverlapping(key_bytes.as_ptr(), buf, len);
                        *buf.add(len) = 0;
                    }
                    unsafe { *key_ptr_arr.add(i) = buf as *const c_char; }
                }
                unsafe { *keys = key_ptr_arr as *mut *mut c_char; }
                unsafe { *nkeys = count as c_int; }
                MQTTASYNC_SUCCESS
            }
            Err(_) => MQTTCLIENT_PERSISTENCE_ERROR,
        }
    } else {
        MQTTCLIENT_PERSISTENCE_ERROR
    }
}

pub(crate) unsafe extern "C" fn persistence_clear_callback(
    context: *mut c_void,
) -> c_int {
    if context.is_null() { return MQTTCLIENT_PERSISTENCE_ERROR; }
    let wrapper: &PersistenceWrapper = unsafe { &*(context as *const PersistenceWrapper) };
    let mut guard = wrapper.inner.lock().unwrap();
    if let Some(ref mut pers) = *guard {
        match pers.clear() {
            Ok(_) => MQTTASYNC_SUCCESS,
            Err(_) => MQTTCLIENT_PERSISTENCE_ERROR,
        }
    } else {
        MQTTCLIENT_PERSISTENCE_ERROR
    }
}

pub(crate) unsafe extern "C" fn persistence_containskey_callback(
    context: *mut c_void,
    key: *const c_char,
) -> c_int {
    if context.is_null() || key.is_null() { return MQTTCLIENT_PERSISTENCE_ERROR; }
    let wrapper: &PersistenceWrapper = unsafe { &*(context as *const PersistenceWrapper) };
    let guard = wrapper.inner.lock().unwrap();
    if let Some(ref pers) = *guard {
        let key_str = if key.is_null() { "" } else { unsafe { std::ffi::CStr::from_ptr(key) }.to_str().unwrap_or("") };
        if pers.contains_key(key_str) {
            MQTTASYNC_SUCCESS
        } else {
            MQTTCLIENT_PERSISTENCE_ERROR
        }
    } else {
        MQTTCLIENT_PERSISTENCE_ERROR
    }
}
