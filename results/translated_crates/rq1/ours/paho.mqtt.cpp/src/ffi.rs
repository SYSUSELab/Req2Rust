// FFI bindings for the Paho MQTT C client library (MQTTAsync).
// This module declares the C functions and types used by the async client.
// Linking is expected to be provided by the environment (e.g., -lpaho-mqtt3as).

use std::os::raw::{c_char, c_int, c_void};

// ---------------------------------------------------------------------------
// Constants
// ---------------------------------------------------------------------------
pub const MQTTASYNC_SUCCESS: i32 = 0;
pub const MQTTASYNC_FAILURE: i32 = -1;
pub const MQTTCLIENT_PERSISTENCE_DEFAULT: i32 = 0;
pub const MQTTCLIENT_PERSISTENCE_NONE: i32 = 1;
pub const MQTTCLIENT_PERSISTENCE_USER: i32 = 2;

// ---------------------------------------------------------------------------
// C types mirrors (simplified)
// ---------------------------------------------------------------------------
#[repr(C)]
pub struct MQTTAsync_createOptions {
    pub struct_id: [c_char; 4],
    pub struct_version: c_int,
    pub MQTTVersion: c_int,
    pub maxBufferedMessages: c_int,
    pub sendWhileDisconnected: c_int,
    pub deleteOldestMessages: c_int,
    pub restoreMessages: c_int,
    pub persistQoS0: c_int,
}

#[repr(C)]
pub struct MQTTAsync_connectOptions {
    pub struct_id: [c_char; 4],
    pub struct_version: c_int,
    pub keepAliveInterval: c_int,
    pub cleansession: c_int,
    pub maxInflight: c_int,
    pub will: *mut MQTTAsync_willOptions,
    pub username: *const c_char,
    pub password: *const c_char,
    pub connectTimeout: c_int,
    pub retryInterval: c_int,
    pub ssl: *mut MQTTAsync_SSLOptions,
    pub onSuccess: *mut c_void,
    pub onFailure: *mut c_void,
    pub context: *mut c_void,
    pub serverURIcount: c_int,
    pub serverURIs: *mut *const c_char,
    pub MQTTVersion: c_int,
    pub automaticReconnect: c_int,
    pub minRetryInterval: c_int,
    pub maxRetryInterval: c_int,
    pub binarypwd: MQTTAsync_binary_data,
    pub cleanstart: c_int,
    pub connectProperties: *mut MQTTProperties,
    pub willProperties: *mut MQTTProperties,
    pub onSuccess5: *mut c_void,
    pub onFailure5: *mut c_void,
    pub httpHeaders: *const MQTTAsync_nameValue,
    pub httpProxy: *const c_char,
    pub httpsProxy: *const c_char,
}

#[repr(C)]
pub struct MQTTAsync_binary_data {
    pub len: c_int,
    pub data: *const c_void,
}

#[repr(C)]
pub struct MQTTAsync_nameValue {
    pub name: *const c_char,
    pub value: *const c_char,
}

#[repr(C)]
pub struct MQTTAsync_willOptions {
    pub struct_id: [c_char; 4],
    pub struct_version: c_int,
    pub topicName: *const c_char,
    pub message: *const c_char, // actually payload pointer
    pub retained: c_int,
    pub qos: c_int,
    pub payload: MQTTAsync_binary_data,
}

#[repr(C)]
pub struct MQTTAsync_SSLOptions {
    pub struct_id: [c_char; 4],
    pub struct_version: c_int,
    pub trustStore: *const c_char,
    pub keyStore: *const c_char,
    pub privateKey: *const c_char,
    pub privateKeyPassword: *const c_char,
    pub enabledCipherSuites: *const c_char,
    pub enableServerCertAuth: c_int,
    pub sslVersion: c_int,
    pub verify: c_int,
    pub CApath: *const c_char,
    pub ssl_error_cb: *const c_void,
    pub ssl_error_context: *mut c_void,
    pub ssl_psk_cb: *const c_void,
    pub ssl_psk_context: *mut c_void,
    pub disableDefaultTrustStore: c_int,
    pub protos: *const u8,
    pub protos_len: c_int,
}

#[repr(C)]
pub struct MQTTAsync_disconnectOptions {
    pub struct_id: [c_char; 4],
    pub struct_version: c_int,
    pub timeout: c_int,
    pub onSuccess: *mut c_void,
    pub onFailure: *mut c_void,
    pub context: *mut c_void,
    pub properties: *mut MQTTProperties,
    pub reasonCode: c_int,
    pub onSuccess5: *mut c_void,
    pub onFailure5: *mut c_void,
    pub token: c_int,
}

#[repr(C)]
pub struct MQTTAsync_responseOptions {
    pub struct_id: [c_char; 4],
    pub struct_version: c_int,
    pub onSuccess: *mut c_void,
    pub onFailure: *mut c_void,
    pub context: *mut c_void,
    pub token: c_int,
    pub properties: *mut MQTTProperties,
    pub subscribeOptions: *mut MQTTSubscribe_options,
    pub subscribeOptionsCount: c_int,
    pub onSuccess5: *mut c_void,
    pub onFailure5: *mut c_void,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct MQTTAsync_message {
    pub struct_id: [c_char; 4],
    pub struct_version: c_int,
    pub payloadlen: c_int,
    pub payload: *mut c_void,
    pub qos: c_int,
    pub retained: c_int,
    pub dup: c_int,
    pub msgid: c_int,
    pub properties: MQTTProperties,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct MQTTProperties {
    pub count: c_int,
    pub max_count: c_int,
    pub length: c_int,
    pub array: *mut MQTTProperty,
}

impl Default for MQTTProperties {
    fn default() -> Self {
        MQTTProperties {
            count: 0,
            max_count: 0,
            length: 0,
            array: std::ptr::null_mut(),
        }
    }
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct MQTTLenString {
    pub len: c_int,
    pub data: *mut u8,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct MQTTPropertyStringPair {
    pub data: MQTTLenString,
    pub value: MQTTLenString,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub union MQTTPropertyValue {
    pub byte: u8,
    pub short_integer: u16,
    pub integer: u32,
    pub string_pair: MQTTPropertyStringPair,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct MQTTProperty {
    pub identifier: c_int,
    pub value: MQTTPropertyValue,
}

#[repr(C)]
pub struct MQTTSubscribe_options {
    pub noLocal: c_int,
    pub retainAsPublished: c_int,
    pub retainHandling: c_int,
}

// Success/Failure data for operation callbacks
#[repr(C)]
pub struct MQTTAsync_successData {
    pub token: c_int,
    pub alt: MQTTAsync_successDataAlt,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub union MQTTAsync_successDataAlt {
    pub qos: c_int,
    pub qosList: *mut c_int,
    pub pub_: MQTTAsync_successPubData,
    pub connect: MQTTAsync_successConnectData,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct MQTTAsync_successPubData {
    pub message: MQTTAsync_message,
    pub destinationName: *mut c_char,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct MQTTAsync_successConnectData {
    pub serverURI: *mut c_char,
    pub MQTTVersion: c_int,
    pub sessionPresent: c_int,
}

#[repr(C)]
pub struct MQTTAsync_successData5 {
    pub struct_id: [c_char; 4],
    pub struct_version: c_int,
    pub token: c_int,
    pub reasonCode: c_int,
    pub properties: MQTTProperties,
    pub alt: MQTTAsync_successData5Alt,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub union MQTTAsync_successData5Alt {
    pub sub: MQTTAsync_successSubData5,
    pub pub_: MQTTAsync_successPubData,
    pub connect: MQTTAsync_successConnectData,
    pub unsub: MQTTAsync_successSubData5,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct MQTTAsync_successSubData5 {
    pub reasonCodeCount: c_int,
    pub reasonCodes: *mut c_int,
    pub propertiesCount: c_int,
    pub properties: *mut MQTTProperties,
}

#[repr(C)]
pub struct MQTTAsync_failureData {
    pub token: c_int,
    pub code: c_int,
    pub message: *const c_char,
}

#[repr(C)]
pub struct MQTTAsync_failureData5 {
    pub struct_id: [c_char; 4],
    pub struct_version: c_int,
    pub token: c_int,
    pub reasonCode: c_int,
    pub properties: MQTTProperties,
    pub code: c_int,
    pub message: *const c_char,
    pub packet_type: c_int,
}

#[repr(C)]
pub struct MQTTClient_persistence {
    pub context: *mut c_void,
    pub popen: Option<unsafe extern "C" fn(*mut *mut c_void, *const c_char, *const c_char, *mut c_void) -> c_int>,
    pub pclose: Option<unsafe extern "C" fn(*mut c_void) -> c_int>,
    pub pput: Option<unsafe extern "C" fn(*mut c_void, *const c_char, c_int, *const *const c_char, *const c_int) -> c_int>,
    pub pget: Option<unsafe extern "C" fn(*mut c_void, *const c_char, *mut *mut c_char, *mut c_int) -> c_int>,
    pub premove: Option<unsafe extern "C" fn(*mut c_void, *const c_char) -> c_int>,
    pub pkeys: Option<unsafe extern "C" fn(*mut c_void, *mut *mut *mut c_char, *mut c_int) -> c_int>,
    pub pclear: Option<unsafe extern "C" fn(*mut c_void) -> c_int>,
    pub pcontainskey: Option<unsafe extern "C" fn(*mut c_void, *const c_char) -> c_int>,
}

// ---------------------------------------------------------------------------
// C API declarations
// ---------------------------------------------------------------------------
extern "C" {
    pub fn MQTTAsync_createWithOptions(
        handle: *mut *mut c_void,
        serverURI: *const c_char,
        clientId: *const c_char,
        persistence_type: c_int,
        persistence_context: *mut c_void,
        options: *const MQTTAsync_createOptions,
    ) -> c_int;

    pub fn MQTTAsync_destroy(handle: *mut *mut c_void) -> c_int;

    pub fn MQTTAsync_connect(
        handle: *mut c_void,
        options: *const MQTTAsync_connectOptions,
    ) -> c_int;

    pub fn MQTTAsync_disconnect(
        handle: *mut c_void,
        options: *const MQTTAsync_disconnectOptions,
    ) -> c_int;

    pub fn MQTTAsync_reconnect(handle: *mut c_void) -> c_int;

    pub fn MQTTAsync_sendMessage(
        handle: *mut c_void,
        destinationName: *const c_char,
        msg: *const MQTTAsync_message,
        response: *mut MQTTAsync_responseOptions,
    ) -> c_int;

    pub fn MQTTAsync_subscribe(
        handle: *mut c_void,
        topic: *const c_char,
        qos: c_int,
        response: *mut MQTTAsync_responseOptions,
    ) -> c_int;

    pub fn MQTTAsync_subscribeMany(
        handle: *mut c_void,
        count: c_int,
        topic: *mut *const c_char,
        qos: *const c_int,
        response: *mut MQTTAsync_responseOptions,
    ) -> c_int;

    pub fn MQTTAsync_unsubscribe(
        handle: *mut c_void,
        topic: *const c_char,
        response: *mut MQTTAsync_responseOptions,
    ) -> c_int;

    pub fn MQTTAsync_unsubscribeMany(
        handle: *mut c_void,
        count: c_int,
        topic: *mut *const c_char,
        response: *mut MQTTAsync_responseOptions,
    ) -> c_int;

    pub fn MQTTAsync_setCallbacks(
        handle: *mut c_void,
        context: *mut c_void,
        onConnectionLost: Option<unsafe extern "C" fn(*mut c_void, *mut c_char)>,
        onMessageArrived: Option<unsafe extern "C" fn(*mut c_void, *mut c_char, c_int, *mut MQTTAsync_message) -> c_int>,
        onDeliveryComplete: Option<unsafe extern "C" fn(*mut c_void, c_int)>,
    ) -> c_int;

    pub fn MQTTAsync_setConnected(
        handle: *mut c_void,
        context: *mut c_void,
        onConnected: Option<unsafe extern "C" fn(*mut c_void, *mut c_char)>,
    ) -> c_int;

    pub fn MQTTAsync_setDisconnected(
        handle: *mut c_void,
        context: *mut c_void,
        onDisconnected: Option<unsafe extern "C" fn(*mut c_void, *mut MQTTProperties, c_int)>,
    ) -> c_int;

    pub fn MQTTAsync_setMessageArrivedCallback(
        handle: *mut c_void,
        context: *mut c_void,
        onMessageArrived: Option<unsafe extern "C" fn(*mut c_void, *mut c_char, c_int, *mut MQTTAsync_message) -> c_int>,
    ) -> c_int;

    pub fn MQTTAsync_setConnectionLostCallback(
        handle: *mut c_void,
        context: *mut c_void,
        onConnectionLost: Option<unsafe extern "C" fn(*mut c_void, *mut c_char)>,
    ) -> c_int;

    pub fn MQTTAsync_strerror(rc: c_int) -> *const c_char;
    pub fn MQTTAsync_malloc(size: usize) -> *mut c_void;
    pub fn MQTTAsync_free(ptr: *mut c_void);
    pub fn MQTTAsync_freeMessage(msg: *mut *mut MQTTAsync_message);
    pub fn MQTTProperties_free(props: *mut MQTTProperties);
    pub fn MQTTProperties_add(props: *mut MQTTProperties, prop: *const MQTTProperty) -> c_int;
    pub fn MQTTReasonCode_toString(reason_code: i32) -> *const c_char;
}

// -- safe wrappers for FFI calls --
// These functions encapsulate the `unsafe` internals, allowing callers to use them safely.

pub fn strerror(rc: c_int) -> String {
    unsafe {
        let c_str = MQTTAsync_strerror(rc);
        if c_str.is_null() {
            String::new()
        } else {
            std::ffi::CStr::from_ptr(c_str).to_string_lossy().into_owned()
        }
    }
}

pub fn reason_code_to_string(code: i32) -> String {
    unsafe {
        let ptr = MQTTReasonCode_toString(code);
        if !ptr.is_null() {
            let cstr = std::ffi::CStr::from_ptr(ptr);
            if let Ok(s) = cstr.to_str() {
                if !s.is_empty() {
                    return s.to_string();
                }
            }
        }
        String::new()
    }
}

pub fn create_with_options(handle: *mut *mut c_void, server_uri: *const c_char, client_id: *const c_char,
    persistence_type: c_int, persistence_context: *mut c_void,
    options: *const MQTTAsync_createOptions) -> i32 {
    unsafe { MQTTAsync_createWithOptions(handle, server_uri, client_id, persistence_type, persistence_context, options) }
}

pub fn connect(handle: *mut c_void, options: *const MQTTAsync_connectOptions) -> i32 {
    unsafe { MQTTAsync_connect(handle, options) }
}

pub fn reconnect(handle: *mut c_void) -> i32 {
    unsafe { MQTTAsync_reconnect(handle) }
}

pub fn disconnect(handle: *mut c_void, options: *const MQTTAsync_disconnectOptions) -> i32 {
    unsafe { MQTTAsync_disconnect(handle, options) }
}

pub fn send_message(handle: *mut c_void, destination: *const c_char, msg: *const MQTTAsync_message,
    response: *mut MQTTAsync_responseOptions) -> i32 {
    unsafe { MQTTAsync_sendMessage(handle, destination, msg, response) }
}

pub fn subscribe(handle: *mut c_void, topic: *const c_char, qos: c_int,
    response: *mut MQTTAsync_responseOptions) -> i32 {
    unsafe { MQTTAsync_subscribe(handle, topic, qos, response) }
}

pub fn subscribe_many(handle: *mut c_void, count: c_int, topics: *mut *const c_char, qos: *const c_int,
    response: *mut MQTTAsync_responseOptions) -> i32 {
    unsafe { MQTTAsync_subscribeMany(handle, count, topics, qos, response) }
}

pub fn unsubscribe(handle: *mut c_void, topic: *const c_char,
    response: *mut MQTTAsync_responseOptions) -> i32 {
    unsafe { MQTTAsync_unsubscribe(handle, topic, response) }
}

pub fn unsubscribe_many(handle: *mut c_void, count: c_int, topics: *mut *const c_char,
    response: *mut MQTTAsync_responseOptions) -> i32 {
    unsafe { MQTTAsync_unsubscribeMany(handle, count, topics, response) }
}

pub fn set_callbacks(handle: *mut c_void, context: *mut c_void,
    on_connection_lost: Option<unsafe extern "C" fn(*mut c_void, *mut c_char)>,
    on_message_arrived: Option<unsafe extern "C" fn(*mut c_void, *mut c_char, c_int, *mut MQTTAsync_message) -> c_int>,
    on_delivery_complete: Option<unsafe extern "C" fn(*mut c_void, c_int)>) -> i32 {
    unsafe { MQTTAsync_setCallbacks(handle, context, on_connection_lost, on_message_arrived, on_delivery_complete) }
}

pub fn set_connected(handle: *mut c_void, context: *mut c_void,
    on_connected: Option<unsafe extern "C" fn(*mut c_void, *mut c_char)>) -> i32 {
    unsafe { MQTTAsync_setConnected(handle, context, on_connected) }
}

pub fn set_disconnected(handle: *mut c_void, context: *mut c_void,
    on_disconnected: Option<unsafe extern "C" fn(*mut c_void, *mut MQTTProperties, c_int)>) -> i32 {
    unsafe { MQTTAsync_setDisconnected(handle, context, on_disconnected) }
}

pub fn set_message_arrived_callback(handle: *mut c_void, context: *mut c_void,
    on_message_arrived: Option<unsafe extern "C" fn(*mut c_void, *mut c_char, c_int, *mut MQTTAsync_message) -> c_int>) -> i32 {
    unsafe { MQTTAsync_setMessageArrivedCallback(handle, context, on_message_arrived) }
}

pub fn set_connection_lost_callback(handle: *mut c_void, context: *mut c_void,
    on_connection_lost: Option<unsafe extern "C" fn(*mut c_void, *mut c_char)>) -> i32 {
    unsafe { MQTTAsync_setConnectionLostCallback(handle, context, on_connection_lost) }
}

pub fn free_message(msg: *mut *mut MQTTAsync_message) {
    unsafe { MQTTAsync_freeMessage(msg); }
}

pub fn free(ptr: *mut c_void) {
    unsafe { MQTTAsync_free(ptr); }
}

pub fn destroy(handle: *mut *mut c_void) -> i32 {
    unsafe { MQTTAsync_destroy(handle) }
}

pub fn free_boxed<T>(ptr: *mut T) {
    unsafe {
        let _ = Box::from_raw(ptr);
    }
}

