use std::os::raw::{c_char, c_int, c_void};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use std::ffi::CString;

use crate::ffi::*;
use crate::Error;
use crate::ReasonCode;
use crate::token::{Token, CommandType};
use crate::token::OperationContext;
use crate::persistence::PersistenceWrapper;

pub enum Event {
    Message(crate::Message),
    Connected(String),
    ConnectionLost(String),
    Disconnected(crate::Properties, crate::ReasonCode),
    Shutdown,
}

#[derive(Clone, Copy)]
pub struct CClient(pub(crate) *mut c_void);
unsafe impl Send for CClient {}

#[derive(Default)]
pub struct ClientState {
    pub(crate) handle: Option<CClient>,
    pub(crate) pending_tokens: Vec<Arc<Token>>,
    pub(crate) callback: Option<Box<dyn crate::Callback>>,
    pub(crate) conn_token: Option<Arc<Token>>,
    pub(crate) consumer_queue: Option<Arc<crate::threading::ThreadQueue<Event>>>,
    pub(crate) persistence: Option<Box<dyn crate::Persistence>>,
    pub(crate) max_buffered_msgs: u32,
    pub(crate) mqtt_version: u32,
    pub(crate) message_handler: Option<Box<dyn Fn(crate::Message) + Send + Sync + 'static>>,
    pub(crate) connected_handler: Option<Box<dyn Fn(String) + Send + Sync + 'static>>,
    pub(crate) connection_lost_handler: Option<Box<dyn Fn(String) + Send + Sync + 'static>>,
    pub(crate) disconnected_handler: Option<Box<dyn Fn(crate::Properties, crate::ReasonCode) + Send + Sync + 'static>>,
    pub(crate) next_msg_id: u16,
    pub(crate) persistence_dir_cstr: Option<CString>,
    pub(crate) persistence_context: Option<*mut c_void>,
}

impl ClientState {
    pub fn add_token(&mut self, token: Arc<Token>) { self.pending_tokens.push(token); }
    pub fn remove_token(&mut self, token: &Token) {
        let token_ptr = token as *const Token;
        self.pending_tokens.retain(|t| !std::ptr::eq(Arc::as_ptr(t), token_ptr));
    }
    pub fn set_callback(&mut self, cb: Box<dyn crate::Callback>) { self.callback = Some(cb); }
    pub fn set_consumer_queue(&mut self, queue: Option<Arc<crate::threading::ThreadQueue<Event>>>) {
        if queue.is_none() { if let Some(old) = self.consumer_queue.take() { old.close(); } }
        self.consumer_queue = queue;
    }
    pub fn set_conn_token(&mut self, token: Arc<Token>) { self.conn_token = Some(token); }
}

pub struct Client {
    state: Arc<Mutex<ClientState>>,
    c_context: *mut c_void,
}

unsafe impl Send for Client {}
unsafe impl Sync for Client {}

struct ConnectCtx {
    connect_opts: MQTTAsync_connectOptions,
    _will_opts: Option<Box<MQTTAsync_willOptions>>,
    _ssl_opts: Option<Box<MQTTAsync_SSLOptions>>,
    _username_cstr: Option<CString>,
    _password_cstr: Option<CString>,
    op_ctx: *mut c_void,
    _will_topic_cstr: Option<CString>,
    _will_props: Option<MQTTProperties>,
    _ssl_trust_store: Option<CString>,
    _ssl_key_store: Option<CString>,
    _ssl_private_key: Option<CString>,
    _ssl_private_key_password: Option<CString>,
    _ssl_enabled_cipher_suites: Option<CString>,
    _ssl_ca_path: Option<CString>,
}

impl Drop for ConnectCtx {
    fn drop(&mut self) {
        if let Some(ref mut props) = self._will_props {
            crate::properties::mqtt_properties_free(props);
        }
    }
}

struct DisconnectCtx {
    disconnect_opts: MQTTAsync_disconnectOptions,
    _properties: MQTTProperties,
    op_ctx: *mut c_void,
}

struct PublishCtx {
    response_opts: MQTTAsync_responseOptions,
    _destination_cstr: CString,
    _msg: MQTTAsync_message,
    _payload_owned: Vec<u8>,
    op_ctx: *mut c_void,
}

#[repr(C)]
struct SubCtx {
    op_ctx: *mut c_void,
    response_opts: MQTTAsync_responseOptions,
    _topic_cstr: CString,
    _sub_opts: MQTTSubscribe_options,
}

#[repr(C)]
struct SubManyCtx {
    op_ctx: *mut c_void,
    response_opts: MQTTAsync_responseOptions,
    _topic_cstrs: Vec<CString>,
    _topic_ptrs: Vec<*const c_char>,
    _qos_vals: Vec<c_int>,
    _sub_opts_vec: Vec<MQTTSubscribe_options>,
}

#[repr(C)]
struct UnsubCtx {
    op_ctx: *mut c_void,
    response_opts: MQTTAsync_responseOptions,
    _topic_cstr: CString,
}

#[repr(C)]
struct UnsubManyCtx {
    op_ctx: *mut c_void,
    response_opts: MQTTAsync_responseOptions,
    _topic_cstrs: Vec<CString>,
    _topic_ptrs: Vec<*const c_char>,
}

fn get_op_ctx(ptr: *mut c_void) -> *mut OperationContext {
    unsafe { *(ptr as *mut *mut OperationContext) }
}

extern "C" fn on_connect_success(context: *mut c_void, response: *mut MQTTAsync_successData) {
    if context.is_null() || response.is_null() { return; }
    let ctx_box = unsafe { Box::from_raw(context as *mut ConnectCtx) };
    let op_ctx_ptr = ctx_box.op_ctx;
    if !op_ctx_ptr.is_null() {
        let op_ctx = unsafe { &*(op_ctx_ptr as *mut OperationContext) };
        let rsp = unsafe { &*response };
        let connect_info = unsafe { rsp.alt.connect };
        let server_uri = if connect_info.serverURI.is_null() { String::new() } else {
            unsafe { std::ffi::CStr::from_ptr(connect_info.serverURI).to_string_lossy().into_owned() }
        };
        let resp = crate::ConnectResponse {
            server_uri,
            mqtt_version: connect_info.MQTTVersion as u32,
            session_present: connect_info.sessionPresent != 0,
            reason_code: ReasonCode(MQTTASYNC_SUCCESS),
            properties: crate::Properties::new(),
        };
        op_ctx.token.on_success(crate::TokenResponse::Connect(resp), 0);
        // free operation context? The token drop will consume it. But after this, the token is completed; the op_ctx will be freed by token drop.
        // However the ConnectCtx is dropped here, but op_ctx still holds a reference? No, token already consumed listener.
        // The OperationContext will be freed when token is dropped. That's fine.
    }
}

extern "C" fn on_connect_failure(context: *mut c_void, response: *mut MQTTAsync_failureData) {
    if context.is_null() || response.is_null() { return; }
    let ctx_box = unsafe { Box::from_raw(context as *mut ConnectCtx) };
    let op_ctx_ptr = ctx_box.op_ctx;
    if !op_ctx_ptr.is_null() {
        let op_ctx = unsafe { &*(op_ctx_ptr as *mut OperationContext) };
        let rsp = unsafe { &*response };
        let err_msg = if rsp.message.is_null() { String::new() } else {
            unsafe { std::ffi::CStr::from_ptr(rsp.message).to_string_lossy().into_owned() }
        };
        op_ctx.token.on_failure(rsp.code, ReasonCode(rsp.code), err_msg);
    }
}

extern "C" fn on_disconnect_success(context: *mut c_void, response: *mut MQTTAsync_successData) {
    if context.is_null() || response.is_null() { return; }
    let ctx_box = unsafe { Box::from_raw(context as *mut DisconnectCtx) };
    let op_ctx_ptr = ctx_box.op_ctx;
    if !op_ctx_ptr.is_null() {
        let op_ctx = unsafe { &*(op_ctx_ptr as *mut OperationContext) };
        op_ctx.token.on_success(crate::TokenResponse::Disconnect, 0);
    }
}

extern "C" fn on_disconnect_failure(context: *mut c_void, response: *mut MQTTAsync_failureData) {
    if context.is_null() || response.is_null() { return; }
    let ctx_box = unsafe { Box::from_raw(context as *mut DisconnectCtx) };
    let op_ctx_ptr = ctx_box.op_ctx;
    if !op_ctx_ptr.is_null() {
        let op_ctx = unsafe { &*(op_ctx_ptr as *mut OperationContext) };
        let rsp = unsafe { &*response };
        let err_msg = if rsp.message.is_null() { String::new() } else {
            unsafe { std::ffi::CStr::from_ptr(rsp.message).to_string_lossy().into_owned() }
        };
        op_ctx.token.on_failure(rsp.code, ReasonCode(rsp.code), err_msg);
    }
}

extern "C" fn on_publish_success(context: *mut c_void, response: *mut MQTTAsync_successData) {
    if context.is_null() || response.is_null() { return; }
    let ctx_box = unsafe { Box::from_raw(context as *mut PublishCtx) };
    let op_ctx_ptr = ctx_box.op_ctx;
    if !op_ctx_ptr.is_null() {
        let op_ctx = unsafe { &*(op_ctx_ptr as *mut OperationContext) };
        let rsp = unsafe { &*response };
        op_ctx.token.set_message_id(rsp.token);
        op_ctx.token.on_success(crate::TokenResponse::Publish, 0);
    }
}

extern "C" fn on_publish_failure(context: *mut c_void, response: *mut MQTTAsync_failureData) {
    if context.is_null() || response.is_null() { return; }
    let ctx_box = unsafe { Box::from_raw(context as *mut PublishCtx) };
    let op_ctx_ptr = ctx_box.op_ctx;
    if !op_ctx_ptr.is_null() {
        let op_ctx = unsafe { &*(op_ctx_ptr as *mut OperationContext) };
        let rsp = unsafe { &*response };
        let err_msg = if rsp.message.is_null() { String::new() } else {
            unsafe { std::ffi::CStr::from_ptr(rsp.message).to_string_lossy().into_owned() }
        };
        op_ctx.token.on_failure(rsp.code, ReasonCode(rsp.code), err_msg);
    }
}

extern "C" fn on_subscribe_success(context: *mut c_void, response: *mut MQTTAsync_successData) {
    if context.is_null() || response.is_null() { return; }
    let op_ctx = get_op_ctx(context);
    if !op_ctx.is_null() {
        let op_ctx = unsafe { &*op_ctx };
        let rsp = unsafe { &*response };
        let expected = op_ctx.token.inner.lock().unwrap().expected_count;
        let response_type = if expected <= 1 {
            let qos = unsafe { rsp.alt.qos } as i32;
            crate::TokenResponse::Subscribe(crate::SubscribeResponse {
                reason_codes: vec![ReasonCode(qos)],
                properties: crate::Properties::new(),
            })
        } else {
            let qos_list = unsafe { rsp.alt.qosList };
            if qos_list.is_null() {
                crate::TokenResponse::Subscribe(crate::SubscribeResponse {
                    reason_codes: vec![],
                    properties: crate::Properties::new(),
                })
            } else {
                let count = expected as usize;
                let codes = unsafe { std::slice::from_raw_parts(qos_list, count) };
                let reason_codes: Vec<ReasonCode> = codes.iter().map(|&c| ReasonCode(c)).collect();
                crate::TokenResponse::Subscribe(crate::SubscribeResponse {
                    reason_codes,
                    properties: crate::Properties::new(),
                })
            }
        };
        op_ctx.token.on_success(response_type, 0);
    }
    // Free the context: we need to free SubCtx or SubManyCtx based on type. For now, leak.
}

extern "C" fn on_subscribe_failure(context: *mut c_void, response: *mut MQTTAsync_failureData) {
    if context.is_null() || response.is_null() { return; }
    let op_ctx = get_op_ctx(context);
    if !op_ctx.is_null() {
        let op_ctx = unsafe { &*op_ctx };
        let rsp = unsafe { &*response };
        let err_msg = if rsp.message.is_null() { String::new() } else {
            unsafe { std::ffi::CStr::from_ptr(rsp.message).to_string_lossy().into_owned() }
        };
        op_ctx.token.on_failure(rsp.code, ReasonCode(rsp.code), err_msg);
    }
}

extern "C" fn on_unsubscribe_success(context: *mut c_void, response: *mut MQTTAsync_successData) {
    if context.is_null() || response.is_null() { return; }
    let op_ctx = get_op_ctx(context);
    if !op_ctx.is_null() {
        let op_ctx = unsafe { &*op_ctx };
        let expected = {
            let inner = op_ctx.token.inner.lock().unwrap();
            inner.expected_count
        };
        let rsp = unsafe { &*response };
        let codes: Vec<crate::ReasonCode> = if expected == 0 {
            let qos = unsafe { rsp.alt.qos };
            vec![crate::ReasonCode(qos)]
        } else {
            let qos_ptr = unsafe { rsp.alt.qosList };
            if qos_ptr.is_null() {
                vec![]
            } else {
                let codes_slice = unsafe { std::slice::from_raw_parts(qos_ptr, expected as usize) };
                codes_slice.iter().map(|&c| crate::ReasonCode(c)).collect()
            }
        };
        let unsub_resp = crate::UnsubscribeResponse {
            reason_codes: codes,
            properties: crate::Properties::new(),
        };
        op_ctx.token.on_success(crate::TokenResponse::Unsubscribe(unsub_resp), 0);
    }
}

extern "C" fn on_unsubscribe_failure(context: *mut c_void, response: *mut MQTTAsync_failureData) {
    if context.is_null() || response.is_null() { return; }
    let op_ctx = get_op_ctx(context);
    if !op_ctx.is_null() {
        let op_ctx = unsafe { &*op_ctx };
        let rsp = unsafe { &*response };
        let err_msg = if rsp.message.is_null() { String::new() } else {
            unsafe { std::ffi::CStr::from_ptr(rsp.message).to_string_lossy().into_owned() }
        };
        op_ctx.token.on_failure(rsp.code, ReasonCode(rsp.code), err_msg);
    }
}

impl Client {
    pub fn new(opts: crate::CreateOptions, persistence: Option<Box<dyn crate::Persistence>>) -> Result<Self, Error> {
        let server_uri = CString::new(opts.server_uri.as_str()).map_err(|_| Error::Mqtt {
            rc: -1, reason_code: ReasonCode::UNSPECIFIED_ERROR, msg: "Invalid server URI".to_string(),
        })?;
        let client_id = CString::new(opts.client_id.as_str()).map_err(|_| Error::Mqtt {
            rc: -1, reason_code: ReasonCode::UNSPECIFIED_ERROR, msg: "Invalid client ID".to_string(),
        })?;
        let send_while_disconnected = if opts.max_buffered_messages > 0 { 1 } else { opts.send_while_disconnected as c_int };
        let create_opts = MQTTAsync_createOptions {
            struct_id: [b'M' as c_char, b'Q' as c_char, b'T' as c_char, b'C' as c_char],
            struct_version: 0,
            MQTTVersion: opts.mqtt_version as c_int,
            maxBufferedMessages: opts.max_buffered_messages as c_int,
            sendWhileDisconnected: send_while_disconnected,
            deleteOldestMessages: opts.delete_oldest_messages as c_int,
            restoreMessages: 1,
            persistQoS0: 1,
        };
        let (persistence_type, persistence_context, persistence_dir_cstr): (c_int, *mut c_void, Option<CString>) = match (&persistence, &opts.persistence_dir) {
            (Some(_), _) => {
                let wrapper = Box::new(PersistenceWrapper::new(persistence.unwrap()));
                let raw = Box::into_raw(wrapper);
                let persist_struct = MQTTClient_persistence {
                    context: raw as *mut c_void,
                    popen: Some(crate::persistence::persistence_open_callback),
                    pclose: Some(crate::persistence::persistence_close_callback),
                    pput: Some(crate::persistence::persistence_put_callback),
                    pget: Some(crate::persistence::persistence_get_callback),
                    premove: Some(crate::persistence::persistence_remove_callback),
                    pkeys: Some(crate::persistence::persistence_keys_callback),
                    pclear: Some(crate::persistence::persistence_clear_callback),
                    pcontainskey: Some(crate::persistence::persistence_containskey_callback),
                };
                let persist_box = Box::new(persist_struct);
                let persist_ptr = Box::into_raw(persist_box);
                (MQTTCLIENT_PERSISTENCE_USER as c_int, persist_ptr as *mut c_void, None)
            },
            (None, Some(dir)) => {
                let dir_cstr = CString::new(dir.as_str()).map_err(|_| Error::Mqtt {
                    rc: -1, reason_code: ReasonCode::UNSPECIFIED_ERROR, msg: "Invalid persistence directory".to_string(),
                })?;
                let dir_raw = dir_cstr.as_ptr() as *mut c_void;
                (MQTTCLIENT_PERSISTENCE_DEFAULT as c_int, dir_raw, Some(dir_cstr))
            },
            (None, None) => (MQTTCLIENT_PERSISTENCE_NONE as c_int, std::ptr::null_mut(), None),
        };
        let mut handle: *mut c_void = std::ptr::null_mut();
        let rc = create_with_options(&mut handle, server_uri.as_ptr() as *const c_char, client_id.as_ptr() as *const c_char,
            persistence_type, persistence_context, &create_opts);
        if rc != MQTTASYNC_SUCCESS {
            if persistence_context != std::ptr::null_mut() && persistence_type == MQTTCLIENT_PERSISTENCE_USER as c_int {
                free_boxed(persistence_context as *mut MQTTClient_persistence);
            }
            return Err(Error::from_rc(rc));
        }
        let mut state: ClientState = Default::default();
        state.handle = Some(CClient(handle));
        state.mqtt_version = opts.mqtt_version as u32;
        state.max_buffered_msgs = opts.max_buffered_messages;
        state.persistence_dir_cstr = persistence_dir_cstr;
        state.persistence_context = Some(persistence_context);
        let state_arc = Arc::new(Mutex::new(state));
        let boxed_arc = Box::new(Arc::clone(&state_arc));
        let arc_ptr = Box::into_raw(boxed_arc);
        let c_context = arc_ptr as *mut c_void;
        Ok(Client { state: state_arc, c_context })
    }
}

impl Client {
    fn build_connect_opts(&self, opts: &crate::ConnectOptions) -> Result<ConnectCtx, Error> {
        let mut will_topic_cstr: Option<CString> = None;
        let mut will_props: Option<MQTTProperties> = None;
        let will_box: Option<Box<MQTTAsync_willOptions>> = if let Some(ref will) = opts.will {
            let topic = CString::new(will.topic.as_str()).map_err(|_| Error::Mqtt {
                rc: -1, reason_code: ReasonCode::UNSPECIFIED_ERROR, msg: "Invalid will topic".into(),
            })?;
            let will_opts = MQTTAsync_willOptions {
                struct_id: [b'M' as c_char, b'Q' as c_char, b'T' as c_char, b'W' as c_char],
                struct_version: 1,
                topicName: topic.as_ptr(),
                message: will.payload.as_ptr() as *const c_char,
                retained: will.retained as c_int,
                qos: will.qos as c_int,
                payload: MQTTAsync_binary_data { len: will.payload.len() as c_int, data: will.payload.as_ptr() as *const c_void },
            };
            will_topic_cstr = Some(topic);
            if !will.properties.empty() {
                will_props = Some(will.properties.to_c_struct());
            }
            Some(Box::new(will_opts))
        } else { None };

        let mut ssl_trust_store: Option<CString> = None;
        let mut ssl_key_store: Option<CString> = None;
        let mut ssl_private_key: Option<CString> = None;
        let mut ssl_private_key_password: Option<CString> = None;
        let mut ssl_enabled_cipher_suites: Option<CString> = None;
        let mut ssl_ca_path: Option<CString> = None;
        let ssl_box: Option<Box<MQTTAsync_SSLOptions>> = if let Some(ref ssl) = opts.ssl {
            let trust = CString::new(ssl.trust_store.clone()).unwrap_or_default();
            let key_store = CString::new(ssl.key_store.clone()).unwrap_or_default();
            let private_key = CString::new(ssl.private_key.clone()).unwrap_or_default();
            let private_key_password = CString::new(ssl.private_key_password.clone()).unwrap_or_default();
            let cipher = CString::new(ssl.enabled_cipher_suites.clone()).unwrap_or_default();
            let ca_path = CString::new(ssl.ca_path.clone()).unwrap_or_default();
            let ssl_opts = MQTTAsync_SSLOptions {
                struct_id: [b'M' as c_char, b'Q' as c_char, b'T' as c_char, b'S' as c_char],
                struct_version: 5,
                trustStore: trust.as_ptr(), keyStore: key_store.as_ptr(), privateKey: private_key.as_ptr(),
                privateKeyPassword: private_key_password.as_ptr(), enabledCipherSuites: cipher.as_ptr(),
                enableServerCertAuth: 1, sslVersion: 0, verify: 0, CApath: ca_path.as_ptr(),
                ssl_error_cb: std::ptr::null(), ssl_error_context: std::ptr::null_mut(),
                ssl_psk_cb: std::ptr::null(), ssl_psk_context: std::ptr::null_mut(),
                disableDefaultTrustStore: 0, protos: std::ptr::null(), protos_len: 0,
            };
            ssl_trust_store = Some(trust);
            ssl_key_store = Some(key_store);
            ssl_private_key = Some(private_key);
            ssl_private_key_password = Some(private_key_password);
            ssl_enabled_cipher_suites = Some(cipher);
            ssl_ca_path = Some(ca_path);
            Some(Box::new(ssl_opts))
        } else { None };

        let username_cstr = opts.username.as_ref().map(|u| CString::new(u.as_str()).unwrap_or_default());
        let password_cstr = opts.password.as_ref().map(|p| CString::new(p.as_str()).unwrap_or_default());
        let mut connect_opts = MQTTAsync_connectOptions {
            struct_id: [b'M' as c_char, b'Q' as c_char, b'T' as c_char, b'C' as c_char],
            struct_version: 8,
            keepAliveInterval: opts.keep_alive_interval.as_secs() as c_int,
            cleansession: opts.clean_session as c_int,
            maxInflight: 65535,
            will: if let Some(ref w) = will_box { w.as_ref() as *const _ as *mut _ } else { std::ptr::null_mut() },
            username: username_cstr.as_ref().map_or(std::ptr::null(), |cs| cs.as_ptr()),
            password: password_cstr.as_ref().map_or(std::ptr::null(), |cs| cs.as_ptr()),
            connectTimeout: crate::to_milliseconds_count(opts.connect_timeout) as c_int,
            retryInterval: 0,
            ssl: if let Some(ref s) = ssl_box { s.as_ref() as *const _ as *mut _ } else { std::ptr::null_mut() },
            onSuccess: std::ptr::null_mut(),
            onFailure: std::ptr::null_mut(),
            context: std::ptr::null_mut(),
            serverURIcount: 0,
            serverURIs: std::ptr::null_mut(),
            MQTTVersion: opts.mqtt_version as c_int,
            automaticReconnect: opts.automatic_reconnect as c_int,
            minRetryInterval: 1,
            maxRetryInterval: 60,
            binarypwd: MQTTAsync_binary_data { len: 0, data: std::ptr::null() },
            cleanstart: opts.clean_start as c_int,
            connectProperties: std::ptr::null_mut(),
            willProperties: std::ptr::null_mut(),
            onSuccess5: std::ptr::null_mut(),
            onFailure5: std::ptr::null_mut(),
            httpHeaders: std::ptr::null(),
            httpProxy: std::ptr::null(),
            httpsProxy: std::ptr::null(),
        };
        let mut ctx = ConnectCtx {
            connect_opts,
            _will_opts: will_box,
            _ssl_opts: ssl_box,
            _username_cstr: username_cstr,
            _password_cstr: password_cstr,
            op_ctx: std::ptr::null_mut(),
            _will_topic_cstr: will_topic_cstr,
            _will_props: will_props,
            _ssl_trust_store: ssl_trust_store,
            _ssl_key_store: ssl_key_store,
            _ssl_private_key: ssl_private_key,
            _ssl_private_key_password: ssl_private_key_password,
            _ssl_enabled_cipher_suites: ssl_enabled_cipher_suites,
            _ssl_ca_path: ssl_ca_path,
        };
        if let Some(ref mut props) = ctx._will_props {
            ctx.connect_opts.willProperties = props as *mut MQTTProperties;
        }
        Ok(ctx)
    }

    pub fn connect(&self, opts: &crate::ConnectOptions) -> Result<Arc<Token>, Error> {
        let state = self.state.lock().map_err(|e| Error::Mqtt { rc: -1, reason_code: ReasonCode::UNSPECIFIED_ERROR, msg: e.to_string() })?;
        let handle = state.handle.ok_or(Error::Mqtt { rc: -1, reason_code: ReasonCode::UNSPECIFIED_ERROR, msg: "client not created".to_string() })?;
        let (token, op_ctx_ptr) = Token::new(0, 1, CommandType::Connect, Arc::downgrade(&self.state), None, std::ptr::null_mut());
        let mut ctx = self.build_connect_opts(opts)?;
        ctx.op_ctx = op_ctx_ptr;
        if opts.mqtt_version >= 5 {
            ctx.connect_opts.onSuccess5 = on_connect_success as *mut c_void;
            ctx.connect_opts.onFailure5 = on_connect_failure as *mut c_void;
            ctx.connect_opts.onSuccess = std::ptr::null_mut();
            ctx.connect_opts.onFailure = std::ptr::null_mut();
        } else {
            ctx.connect_opts.onSuccess = on_connect_success as *mut c_void;
            ctx.connect_opts.onFailure = on_connect_failure as *mut c_void;
            ctx.connect_opts.onSuccess5 = std::ptr::null_mut();
            ctx.connect_opts.onFailure5 = std::ptr::null_mut();
        }
        let mut boxed = Box::new(ctx);
        let connect_opts_ptr = &boxed.connect_opts as *const MQTTAsync_connectOptions;
        let ctx_raw = Box::into_raw(boxed);
        {
            let mut state = self.state.lock().unwrap();
            state.mqtt_version = opts.mqtt_version;
            state.add_token(Arc::clone(&token));
            state.set_conn_token(Arc::clone(&token));
        }
        let rc = connect(handle.0, connect_opts_ptr);
        if rc != MQTTASYNC_SUCCESS {
            free_boxed(ctx_raw);
            let mut state = self.state.lock().unwrap();
            state.remove_token(&*token);
            state.conn_token = None;
            return Err(Error::from_rc(rc));
        }
        Ok(token)
    }

    pub fn connect_default(&self) -> Result<Arc<Token>, Error> {
        self.connect(&crate::ConnectOptions::builder().build())
    }

    pub fn connect_with_listener(&self, opts: &crate::ConnectOptions, user_context: *mut c_void, listener: Box<dyn crate::ActionListener>) -> Result<Arc<Token>, Error> {
        let state = self.state.lock().map_err(|e| Error::Mqtt { rc: -1, reason_code: ReasonCode::UNSPECIFIED_ERROR, msg: e.to_string() })?;
        let handle = state.handle.ok_or(Error::Mqtt { rc: -1, reason_code: ReasonCode::UNSPECIFIED_ERROR, msg: "client not created".to_string() })?;
        let (token, op_ctx_ptr) = Token::new(0, 1, CommandType::Connect, Arc::downgrade(&self.state), Some(listener), user_context);
        let mut ctx = self.build_connect_opts(opts)?;
        ctx.op_ctx = op_ctx_ptr;
        if opts.mqtt_version >= 5 {
            ctx.connect_opts.onSuccess5 = on_connect_success as *mut c_void;
            ctx.connect_opts.onFailure5 = on_connect_failure as *mut c_void;
            ctx.connect_opts.onSuccess = std::ptr::null_mut();
            ctx.connect_opts.onFailure = std::ptr::null_mut();
        } else {
            ctx.connect_opts.onSuccess = on_connect_success as *mut c_void;
            ctx.connect_opts.onFailure = on_connect_failure as *mut c_void;
            ctx.connect_opts.onSuccess5 = std::ptr::null_mut();
            ctx.connect_opts.onFailure5 = std::ptr::null_mut();
        }
        let mut boxed = Box::new(ctx);
        let connect_opts_ptr = &boxed.connect_opts as *const MQTTAsync_connectOptions;
        let ctx_raw = Box::into_raw(boxed);
        {
            let mut state = self.state.lock().unwrap();
            state.mqtt_version = opts.mqtt_version;
            state.add_token(Arc::clone(&token));
            state.set_conn_token(Arc::clone(&token));
        }
        let rc = connect(handle.0, connect_opts_ptr);
        if rc != MQTTASYNC_SUCCESS {
            free_boxed(ctx_raw);
            let mut state = self.state.lock().unwrap();
            state.remove_token(&*token);
            state.conn_token = None;
            return Err(Error::from_rc(rc));
        }
        Ok(token)
    }

    pub fn reconnect(&self) -> Result<Arc<Token>, Error> {
        let mut state = self.state.lock().unwrap();
        let token = state.conn_token.as_ref().ok_or(Error::Mqtt { rc: MQTTASYNC_FAILURE, reason_code: ReasonCode::UNSPECIFIED_ERROR, msg: "Can't reconnect before a successful connect".to_string() })?.clone();
        token.reset();
        state.add_token(Arc::clone(&token));
        let handle = state.handle.ok_or(Error::Mqtt { rc: MQTTASYNC_FAILURE, reason_code: ReasonCode::UNSPECIFIED_ERROR, msg: "client not created".to_string() })?;
        drop(state);
        let rc = set_connected(handle.0, self.c_context, Some(on_connected_callback));
        if rc != MQTTASYNC_SUCCESS {
            let mut state = self.state.lock().unwrap();
            state.remove_token(&*token);
            return Err(Error::from_rc(rc));
        }
        let rc = reconnect(handle.0);
        if rc != MQTTASYNC_SUCCESS {
            let mut state = self.state.lock().unwrap();
            state.remove_token(&*token);
            return Err(Error::from_rc(rc));
        }
        Ok(token)
    }
}

impl Client {
    pub fn disconnect(&self, opts: &crate::DisconnectOptions) -> Result<Arc<Token>, Error> {
        let state = self.state.lock().map_err(|e| Error::Mqtt { rc: -1, reason_code: ReasonCode::UNSPECIFIED_ERROR, msg: e.to_string() })?;
        let handle = state.handle.ok_or(Error::Mqtt { rc: -1, reason_code: ReasonCode::UNSPECIFIED_ERROR, msg: "not connected".to_string() })?;
        let mqtt_version = state.mqtt_version;
        drop(state);
        let (token, op_ctx_ptr) = Token::new(0, 1, CommandType::Disconnect, Arc::downgrade(&self.state), None, std::ptr::null_mut());
        let mut d_opts = MQTTAsync_disconnectOptions {
            struct_id: [b'M' as c_char, b'Q' as c_char, b'T' as c_char, b'D' as c_char],
            struct_version: 1,
            timeout: crate::to_milliseconds_count(opts.timeout) as c_int,
            onSuccess: std::ptr::null_mut(),
            onFailure: std::ptr::null_mut(),
            context: std::ptr::null_mut(),
            properties: std::ptr::null_mut(),
            reasonCode: opts.reason_code.0 as c_int,
            onSuccess5: std::ptr::null_mut(),
            onFailure5: std::ptr::null_mut(),
            token: 0,
        };
        if mqtt_version >= 5 {
            d_opts.onSuccess5 = on_disconnect_success as *mut c_void;
            d_opts.onFailure5 = on_disconnect_failure as *mut c_void;
        } else {
            d_opts.onSuccess = on_disconnect_success as *mut c_void;
            d_opts.onFailure = on_disconnect_failure as *mut c_void;
        }
        let mut ctx = DisconnectCtx {
            disconnect_opts: d_opts,
            _properties: MQTTProperties::default(),
            op_ctx: op_ctx_ptr,
        };
        let mut boxed = Box::new(ctx);
        let raw_self_ptr = &*boxed as *const DisconnectCtx as *mut c_void;
        boxed.disconnect_opts.context = raw_self_ptr;
        let d_opts_ptr = &boxed.disconnect_opts as *const MQTTAsync_disconnectOptions;
        let ctx_raw = Box::into_raw(boxed);
        {
            let mut state = self.state.lock().unwrap();
            state.add_token(Arc::clone(&token));
        }
        let rc = disconnect(handle.0, d_opts_ptr);
        if rc != MQTTASYNC_SUCCESS {
            free_boxed(ctx_raw);
            let mut state = self.state.lock().unwrap();
            state.remove_token(&*token);
            return Err(Error::from_rc(rc));
        }
        Ok(token)
    }

    pub fn disconnect_with_listener(&self, opts: &crate::DisconnectOptions, user_context: *mut c_void, listener: Box<dyn crate::ActionListener>) -> Result<Arc<Token>, Error> {
        let state = self.state.lock().map_err(|e| Error::Mqtt { rc: -1, reason_code: ReasonCode::UNSPECIFIED_ERROR, msg: e.to_string() })?;
        let handle = state.handle.ok_or(Error::Mqtt { rc: -1, reason_code: ReasonCode::UNSPECIFIED_ERROR, msg: "not connected".to_string() })?;
        let mqtt_version = state.mqtt_version;
        drop(state);
        let (token, op_ctx_ptr) = Token::new(0, 1, CommandType::Disconnect, Arc::downgrade(&self.state), Some(listener), user_context);
        let mut d_opts = MQTTAsync_disconnectOptions {
            struct_id: [b'M' as c_char, b'Q' as c_char, b'T' as c_char, b'D' as c_char],
            struct_version: 1,
            timeout: crate::to_milliseconds_count(opts.timeout) as c_int,
            onSuccess: std::ptr::null_mut(),
            onFailure: std::ptr::null_mut(),
            context: std::ptr::null_mut(),
            properties: std::ptr::null_mut(),
            reasonCode: opts.reason_code.0 as c_int,
            onSuccess5: std::ptr::null_mut(),
            onFailure5: std::ptr::null_mut(),
            token: 0,
        };
        if mqtt_version >= 5 {
            d_opts.onSuccess5 = on_disconnect_success as *mut c_void;
            d_opts.onFailure5 = on_disconnect_failure as *mut c_void;
        } else {
            d_opts.onSuccess = on_disconnect_success as *mut c_void;
            d_opts.onFailure = on_disconnect_failure as *mut c_void;
        }
        let mut ctx = DisconnectCtx {
            disconnect_opts: d_opts,
            _properties: MQTTProperties::default(),
            op_ctx: op_ctx_ptr,
        };
        let mut boxed = Box::new(ctx);
        let raw_self_ptr = &*boxed as *const DisconnectCtx as *mut c_void;
        boxed.disconnect_opts.context = raw_self_ptr;
        let d_opts_ptr = &boxed.disconnect_opts as *const MQTTAsync_disconnectOptions;
        let ctx_raw = Box::into_raw(boxed);
        {
            let mut state = self.state.lock().unwrap();
            state.add_token(Arc::clone(&token));
        }
        let rc = disconnect(handle.0, d_opts_ptr);
        if rc != MQTTASYNC_SUCCESS {
            free_boxed(ctx_raw);
            let mut state = self.state.lock().unwrap();
            state.remove_token(&*token);
            return Err(Error::from_rc(rc));
        }
        Ok(token)
    }
}

impl Client {
    fn publish_internal(&self, msg: crate::Message, user_context: *mut c_void, listener: Option<Box<dyn crate::ActionListener>>) -> Result<Arc<Token>, Error> {
        let state = self.state.lock().map_err(|e| Error::Mqtt { rc: -1, reason_code: ReasonCode::UNSPECIFIED_ERROR, msg: e.to_string() })?;
        let handle = state.handle.ok_or(Error::Mqtt { rc: -1, reason_code: ReasonCode::UNSPECIFIED_ERROR, msg: "client not created".to_string() })?;
        let (token, op_ctx_ptr) = Token::new(0, 0, CommandType::Publish, Arc::downgrade(&self.state), listener, user_context);
        token.inner.lock().unwrap().message = Some(msg.clone());
        let topic_cstr = CString::new(&*msg.topic).unwrap_or_default();
        let payload_vec: Vec<u8> = msg.payload.to_vec();
        let mqtt_msg = MQTTAsync_message {
            struct_id: [b'M' as c_char, b'Q' as c_char, b'T' as c_char, b'M' as c_char],
            struct_version: 0,
            payloadlen: payload_vec.len() as c_int,
            payload: payload_vec.as_ptr() as *mut c_void,
            qos: msg.qos as c_int,
            retained: msg.retained as c_int,
            dup: 0, msgid: 0, properties: MQTTProperties::default(),
        };
        let response_opts = MQTTAsync_responseOptions {
            struct_id: [b'M' as c_char, b'Q' as c_char, b'T' as c_char, b'R' as c_char],
            struct_version: 1,
            onSuccess: on_publish_success as *mut c_void,
            onFailure: on_publish_failure as *mut c_void,
            context: std::ptr::null_mut(),
            token: 0, properties: std::ptr::null_mut(),
            subscribeOptions: std::ptr::null_mut(), subscribeOptionsCount: 0,
            onSuccess5: std::ptr::null_mut(), onFailure5: std::ptr::null_mut(),
        };
        let mut boxed = Box::new(PublishCtx {
            response_opts,
            _destination_cstr: topic_cstr,
            _msg: mqtt_msg,
            _payload_owned: payload_vec,
            op_ctx: op_ctx_ptr,
        });
        let rsp_ptr = &mut boxed.response_opts as *mut MQTTAsync_responseOptions;
        let dest_ptr = boxed._destination_cstr.as_ptr();
        let msg_ref = &boxed._msg as *const MQTTAsync_message;
        boxed.response_opts.context = &*boxed as *const PublishCtx as *mut c_void;
        let ctx_raw = Box::into_raw(boxed);
        {
            let mut state = self.state.lock().unwrap();
            state.add_token(Arc::clone(&token));
        }
        let rc = send_message(handle.0, dest_ptr, msg_ref, rsp_ptr);
        if rc != MQTTASYNC_SUCCESS {
            free_boxed(ctx_raw);
            let mut state = self.state.lock().unwrap();
            state.remove_token(&*token);
            return Err(Error::from_rc(rc));
        }
        // SAFETY: ctx_raw is still valid after send_message; we only read a field set by the C library
        let msg_id = unsafe { (*ctx_raw).response_opts.token as i32 };
        token.set_message_id(msg_id);
        Ok(token)
    }

    pub fn publish(&self, msg: crate::Message) -> Result<Arc<Token>, Error> {
        self.publish_internal(msg, std::ptr::null_mut(), None)
    }

    pub fn publish_with_listener(&self, msg: crate::Message, user_context: *mut c_void, listener: Box<dyn crate::ActionListener>) -> Result<Arc<Token>, Error> {
        self.publish_internal(msg, user_context, Some(listener))
    }
}

impl Client {
    pub fn subscribe(&self, topic: &str, qos: u8, opts: Option<&crate::SubscribeOptions>) -> Result<Arc<Token>, Error> {
        let state = self.state.lock().map_err(|e| Error::Mqtt { rc: -1, reason_code: ReasonCode::UNSPECIFIED_ERROR, msg: e.to_string() })?;
        let handle = state.handle.ok_or(Error::Mqtt { rc: -1, reason_code: ReasonCode::UNSPECIFIED_ERROR, msg: "client not created".to_string() })?;
        let (token, op_ctx_ptr) = Token::new(0, 0, CommandType::Subscribe, Arc::downgrade(&self.state), None, std::ptr::null_mut());
        let topic_cstr = CString::new(topic).unwrap_or_default();
        let mut sub_opts = MQTTSubscribe_options { noLocal: 0, retainAsPublished: 0, retainHandling: 0 };
        if let Some(so) = opts {
            sub_opts.noLocal = so.no_local as c_int;
            sub_opts.retainAsPublished = so.retain_as_published as c_int;
            sub_opts.retainHandling = so.retain_handling as c_int;
        }
        let mut boxed = Box::new(SubCtx {
            op_ctx: op_ctx_ptr,
            response_opts: MQTTAsync_responseOptions {
                struct_id: [b'M' as c_char, b'Q' as c_char, b'T' as c_char, b'R' as c_char],
                struct_version: 1,
                onSuccess: on_subscribe_success as *mut c_void,
                onFailure: on_subscribe_failure as *mut c_void,
                context: std::ptr::null_mut(),
                token: 0, properties: std::ptr::null_mut(),
                subscribeOptions: &mut sub_opts, subscribeOptionsCount: 1,
                onSuccess5: std::ptr::null_mut(), onFailure5: std::ptr::null_mut(),
            },
            _topic_cstr: topic_cstr,
            _sub_opts: sub_opts,
        });
        boxed.response_opts.context = &*boxed as *const SubCtx as *mut c_void;
        let rsp_ptr = &mut boxed.response_opts as *mut MQTTAsync_responseOptions;
        let topic_ptr = boxed._topic_cstr.as_ptr();
        let ctx_raw = Box::into_raw(boxed);
        let rc = subscribe(handle.0, topic_ptr, qos as c_int, rsp_ptr);
        if rc != MQTTASYNC_SUCCESS {
            free_boxed(ctx_raw);
            let mut state = self.state.lock().unwrap();
            state.remove_token(&*token);
            return Err(Error::from_rc(rc));
        }
        let mut state = self.state.lock().unwrap();
        state.add_token(Arc::clone(&token));
        Ok(token)
    }

    pub fn subscribe_many(&self, requests: &[crate::SubscribeRequest], opts: Option<&crate::SubscribeOptions>) -> Result<Arc<Token>, Error> {
        if requests.is_empty() { return Err(Error::Mqtt { rc: -1, reason_code: ReasonCode::UNSPECIFIED_ERROR, msg: "subscribe_many requires at least one topic".into() }); }
        let n = requests.len();
        let state = self.state.lock().map_err(|e| Error::Mqtt { rc: -1, reason_code: ReasonCode::UNSPECIFIED_ERROR, msg: e.to_string() })?;
        let handle = state.handle.ok_or(Error::Mqtt { rc: -1, reason_code: ReasonCode::UNSPECIFIED_ERROR, msg: "client not created".to_string() })?;
        let (token, op_ctx_ptr) = Token::new(0, n as u32, CommandType::Subscribe, Arc::downgrade(&self.state), None, std::ptr::null_mut());
        let topic_cstrs: Vec<CString> = requests.iter().map(|r| CString::new(&*r.topic).unwrap_or_default()).collect();
        let topic_ptrs: Vec<*const c_char> = topic_cstrs.iter().map(|c| c.as_ptr()).collect();
        let qos_vals: Vec<c_int> = requests.iter().map(|r| r.qos as c_int).collect();
        let sub_opts_vec: Vec<MQTTSubscribe_options> = requests.iter().map(|req| {
            let so = req.subscribe_options.as_ref().or_else(|| opts);
            let mut sub = MQTTSubscribe_options { noLocal: 0, retainAsPublished: 0, retainHandling: 0 };
            if let Some(so) = so {
                sub.noLocal = so.no_local as c_int;
                sub.retainAsPublished = so.retain_as_published as c_int;
                sub.retainHandling = so.retain_handling as c_int;
            }
            sub
        }).collect();
        let mut boxed = Box::new(SubManyCtx {
            op_ctx: op_ctx_ptr,
            response_opts: MQTTAsync_responseOptions {
                struct_id: [b'M' as c_char, b'Q' as c_char, b'T' as c_char, b'R' as c_char],
                struct_version: 1,
                onSuccess: on_subscribe_success as *mut c_void,
                onFailure: on_subscribe_failure as *mut c_void,
                context: std::ptr::null_mut(),
                token: 0, properties: std::ptr::null_mut(),
                subscribeOptions: std::ptr::null_mut(), subscribeOptionsCount: 0,
                onSuccess5: std::ptr::null_mut(), onFailure5: std::ptr::null_mut(),
            },
            _topic_cstrs: topic_cstrs, _topic_ptrs: topic_ptrs, _qos_vals: qos_vals, _sub_opts_vec: sub_opts_vec,
        });
        boxed.response_opts.context = &*boxed as *const SubManyCtx as *mut c_void;
        boxed.response_opts.subscribeOptions = boxed._sub_opts_vec.as_mut_ptr();
        boxed.response_opts.subscribeOptionsCount = n as c_int;
        let rsp_ptr = &mut boxed.response_opts as *mut MQTTAsync_responseOptions;
        let topic_ptrs_mut = boxed._topic_ptrs.as_mut_ptr();
        let qos_ptr = boxed._qos_vals.as_ptr();
        let ctx_raw = Box::into_raw(boxed);
        let rc = subscribe_many(handle.0, n as c_int, topic_ptrs_mut, qos_ptr, rsp_ptr);
        if rc != MQTTASYNC_SUCCESS {
            free_boxed(ctx_raw);
            let mut state = self.state.lock().unwrap();
            state.remove_token(&*token);
            return Err(Error::from_rc(rc));
        }
        let mut state = self.state.lock().unwrap();
        state.add_token(Arc::clone(&token));
        Ok(token)
    }
}

impl Client {
    pub fn unsubscribe(&self, topic: &str) -> Result<Arc<Token>, Error> {
        let state = self.state.lock().map_err(|e| Error::Mqtt { rc: -1, reason_code: ReasonCode::UNSPECIFIED_ERROR, msg: e.to_string() })?;
        let handle = state.handle.ok_or(Error::Mqtt { rc: -1, reason_code: ReasonCode::UNSPECIFIED_ERROR, msg: "client not created".to_string() })?;
        let (token, op_ctx_ptr) = Token::new(0, 0, CommandType::Unsubscribe, Arc::downgrade(&self.state), None, std::ptr::null_mut());
        let topic_cstr = CString::new(topic).unwrap_or_default();
        let mut boxed = Box::new(UnsubCtx {
            op_ctx: op_ctx_ptr,
            response_opts: MQTTAsync_responseOptions {
                struct_id: [b'M' as c_char, b'Q' as c_char, b'T' as c_char, b'R' as c_char],
                struct_version: 1,
                onSuccess: on_unsubscribe_success as *mut c_void,
                onFailure: on_unsubscribe_failure as *mut c_void,
                context: std::ptr::null_mut(),
                token: 0, properties: std::ptr::null_mut(),
                subscribeOptions: std::ptr::null_mut(), subscribeOptionsCount: 0,
                onSuccess5: std::ptr::null_mut(), onFailure5: std::ptr::null_mut(),
            },
            _topic_cstr: topic_cstr,
        });
        boxed.response_opts.context = &*boxed as *const UnsubCtx as *mut c_void;
        let rsp_ptr = &mut boxed.response_opts as *mut MQTTAsync_responseOptions;
        let topic_ptr = boxed._topic_cstr.as_ptr();
        let ctx_raw = Box::into_raw(boxed);
        let rc = unsubscribe(handle.0, topic_ptr, rsp_ptr);
        if rc != MQTTASYNC_SUCCESS {
            free_boxed(ctx_raw);
            let mut state = self.state.lock().unwrap();
            state.remove_token(&*token);
            return Err(Error::from_rc(rc));
        }
        let mut state = self.state.lock().unwrap();
        state.add_token(Arc::clone(&token));
        Ok(token)
    }

    pub fn unsubscribe_many(&self, topics: &[String]) -> Result<Arc<Token>, Error> {
        if topics.is_empty() { return Err(Error::Mqtt { rc: -1, reason_code: ReasonCode::UNSPECIFIED_ERROR, msg: "unsubscribe_many requires at least one topic".into() }); }
        let n = topics.len();
        let state = self.state.lock().map_err(|e| Error::Mqtt { rc: -1, reason_code: ReasonCode::UNSPECIFIED_ERROR, msg: e.to_string() })?;
        let handle = state.handle.ok_or(Error::Mqtt { rc: -1, reason_code: ReasonCode::UNSPECIFIED_ERROR, msg: "client not created".to_string() })?;
        let (token, op_ctx_ptr) = Token::new(0, n as u32, CommandType::Unsubscribe, Arc::downgrade(&self.state), None, std::ptr::null_mut());
        let topic_cstrs: Vec<CString> = topics.iter().map(|s| CString::new(s.as_str()).unwrap_or_default()).collect();
        let topic_ptrs: Vec<*const c_char> = topic_cstrs.iter().map(|c| c.as_ptr()).collect();
        let mut boxed = Box::new(UnsubManyCtx {
            op_ctx: op_ctx_ptr,
            response_opts: MQTTAsync_responseOptions {
                struct_id: [b'M' as c_char, b'Q' as c_char, b'T' as c_char, b'R' as c_char],
                struct_version: 1,
                onSuccess: on_unsubscribe_success as *mut c_void,
                onFailure: on_unsubscribe_failure as *mut c_void,
                context: std::ptr::null_mut(),
                token: 0, properties: std::ptr::null_mut(),
                subscribeOptions: std::ptr::null_mut(), subscribeOptionsCount: 0,
                onSuccess5: std::ptr::null_mut(), onFailure5: std::ptr::null_mut(),
            },
            _topic_cstrs: topic_cstrs, _topic_ptrs: topic_ptrs,
        });
        boxed.response_opts.context = &*boxed as *const UnsubManyCtx as *mut c_void;
        let rsp_ptr = &mut boxed.response_opts as *mut MQTTAsync_responseOptions;
        let topic_ptrs_mut = boxed._topic_ptrs.as_mut_ptr();
        let ctx_raw = Box::into_raw(boxed);
        let rc = unsubscribe_many(handle.0, n as c_int, topic_ptrs_mut, rsp_ptr);
        if rc != MQTTASYNC_SUCCESS {
            free_boxed(ctx_raw);
            let mut state = self.state.lock().unwrap();
            state.remove_token(&*token);
            return Err(Error::from_rc(rc));
        }
        let mut state = self.state.lock().unwrap();
        state.add_token(Arc::clone(&token));
        Ok(token)
    }
}

fn from_c_context<'a>(context: *mut c_void) -> &'a Arc<Mutex<ClientState>> {
    let arc_ptr = context as *const Arc<Mutex<ClientState>>;
    unsafe { &*arc_ptr }
}

extern "C" fn on_connected_callback(context: *mut c_void, cause: *mut c_char) {
    if context.is_null() { return; }
    let state_arc = from_c_context(context);
    let mut state = state_arc.lock().unwrap();
    let cause_str = if cause.is_null() { String::new() } else {
        unsafe { std::ffi::CStr::from_ptr(cause).to_string_lossy().into_owned() }
    };
    if let Some(ref token) = state.conn_token {
        token.on_success(crate::TokenResponse::Connect(crate::ConnectResponse::default()), 0);
    }
    if let Some(ref cb) = state.callback {
        cb.connected(&cause_str.clone());
    }
    if let Some(ref handler) = state.connected_handler {
        handler(cause_str.clone());
    }
    if let Some(ref queue) = state.consumer_queue {
        let _ = queue.put(Event::Connected(cause_str));
    }
}

extern "C" fn on_connection_lost_callback(context: *mut c_void, cause: *mut c_char) {
    if context.is_null() { return; }
    let state_arc = from_c_context(context);
    let state = state_arc.lock().unwrap();
    let cause_str = if cause.is_null() { String::new() } else {
        unsafe { std::ffi::CStr::from_ptr(cause).to_string_lossy().into_owned() }
    };
    if let Some(ref cb) = state.callback { cb.connection_lost(&cause_str); }
    if let Some(ref handler) = state.connection_lost_handler { handler(cause_str.clone()); }
    if let Some(ref queue) = state.consumer_queue { let _ = queue.put(Event::ConnectionLost(cause_str)); }
}

extern "C" fn on_disconnected_callback(context: *mut c_void, _cprops: *mut MQTTProperties, reason_code: c_int) {
    if context.is_null() { return; }
    let state_arc = from_c_context(context);
    let state = state_arc.lock().unwrap();
    let props = if _cprops.is_null() { crate::Properties::default() } else { crate::Properties::from_c_struct(_cprops as *const MQTTProperties) };
    if let Some(ref handler) = state.disconnected_handler { handler(props.clone(), ReasonCode(reason_code)); }
    if let Some(ref queue) = state.consumer_queue { let _ = queue.put(Event::Disconnected(props, ReasonCode(reason_code))); }
}

extern "C" fn on_message_arrived_callback(context: *mut c_void, topic_name: *mut c_char, _topic_len: c_int, mut msg: *mut MQTTAsync_message) -> c_int {
    if context.is_null() { return 1; }
    let state_arc = from_c_context(context);
    let state = state_arc.lock().unwrap();
    let topic = if topic_name.is_null() { String::new() } else {
        unsafe { std::ffi::CStr::from_ptr(topic_name).to_string_lossy().into_owned() }
    };
    let cmsg = unsafe { &*msg };
    let mqtt_msg = crate::Message::from_c_message(&topic, cmsg);
    if let Some(ref handler) = state.message_handler { handler(mqtt_msg.clone()); }
    if let Some(ref cb) = state.callback { cb.message_arrived(mqtt_msg.clone()); }
    if let Some(ref queue) = state.consumer_queue { let _ = queue.put(Event::Message(mqtt_msg)); }
    free_message(&mut msg);
    free(topic_name as *mut c_void);
    1
}

impl Client {
    pub fn set_callback(&self, cb: Box<dyn crate::Callback>) -> Result<(), Error> {
        let mut state = self.state.lock().unwrap();
        let old_cb = state.callback.take();
        state.callback = Some(cb);
        let handle = state.handle;
        drop(state);
        if let Some(handle) = handle {
            let rc = set_connected(handle.0, self.c_context, Some(on_connected_callback));
            if rc != MQTTASYNC_SUCCESS {
                set_connected(handle.0, ::std::ptr::null_mut(), None);
                let mut state = self.state.lock().unwrap();
                state.callback = old_cb;
                return Err(Error::from_rc(rc));
            }
            let rc = set_callbacks(handle.0, self.c_context, Some(on_connection_lost_callback), Some(on_message_arrived_callback), None);
            if rc != MQTTASYNC_SUCCESS {
                set_connected(handle.0, ::std::ptr::null_mut(), None);
                let mut state = self.state.lock().unwrap();
                state.callback = old_cb;
                return Err(Error::from_rc(rc));
            }
        }
        Ok(())
    }

    pub fn set_message_handler<F>(&self, handler: F) -> Result<(), Error>
    where F: Fn(crate::Message) + Send + Sync + 'static,
    {
        let mut state = self.state.lock().unwrap();
        state.message_handler = Some(Box::new(handler));
        let handle = state.handle;
        drop(state);
        if let Some(handle) = handle {
            let rc = set_message_arrived_callback(handle.0, self.c_context, Some(on_message_arrived_callback));
            if rc != MQTTASYNC_SUCCESS { self.state.lock().unwrap().message_handler = None; return Err(Error::from_rc(rc)); }
        }
        Ok(())
    }

    pub fn set_connected_handler<F>(&self, handler: F) -> Result<(), Error>
    where F: Fn(String) + Send + Sync + 'static,
    {
        let mut state = self.state.lock().unwrap();
        state.connected_handler = Some(Box::new(handler));
        let handle = state.handle;
        drop(state);
        if let Some(handle) = handle {
            let rc = set_connected(handle.0, self.c_context, Some(on_connected_callback));
            if rc != MQTTASYNC_SUCCESS { self.state.lock().unwrap().connected_handler = None; return Err(Error::from_rc(rc)); }
        }
        Ok(())
    }

    pub fn set_connection_lost_handler<F>(&self, handler: F) -> Result<(), Error>
    where F: Fn(String) + Send + Sync + 'static,
    {
        let mut state = self.state.lock().unwrap();
        state.connection_lost_handler = Some(Box::new(handler));
        let handle = state.handle;
        drop(state);
        if let Some(handle) = handle {
            let rc = set_connection_lost_callback(handle.0, self.c_context, Some(on_connection_lost_callback));
            if rc != MQTTASYNC_SUCCESS { self.state.lock().unwrap().connection_lost_handler = None; return Err(Error::from_rc(rc)); }
        }
        Ok(())
    }

    pub fn set_disconnected_handler<F>(&self, handler: F) -> Result<(), Error>
    where F: Fn(crate::Properties, crate::ReasonCode) + Send + Sync + 'static,
    {
        let mut state = self.state.lock().unwrap();
        state.disconnected_handler = Some(Box::new(handler));
        let handle = state.handle;
        drop(state);
        if let Some(handle) = handle {
            let rc = set_disconnected(handle.0, self.c_context, Some(on_disconnected_callback));
            if rc != MQTTASYNC_SUCCESS { self.state.lock().unwrap().disconnected_handler = None; return Err(Error::from_rc(rc)); }
        }
        Ok(())
    }
}

impl Client {
    pub fn start_consuming(&self) -> Result<(), Error> {
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        // If queue exists and is not closed, nothing to do.
        if let Some(queue) = &state.consumer_queue {
            if !queue.is_closed() {
                return Ok(());
            }
        }
        // Remove stale queue (if any) and prepare to create a new one.
        let old_queue = state.consumer_queue.take();
        let handle = state.handle;
        drop(state);
        // Disable existing callbacks to avoid race during re-creation.
        if let Some(handle) = handle {
            let rc = set_callbacks(handle.0, self.c_context, None, None, None);
            if rc != MQTTASYNC_SUCCESS {
                return Err(Error::from_rc(rc));
            }
            let rc = set_connected(handle.0, self.c_context, None);
            if rc != MQTTASYNC_SUCCESS {
                return Err(Error::from_rc(rc));
            }
            let rc = set_disconnected(handle.0, self.c_context, None);
            if rc != MQTTASYNC_SUCCESS {
                return Err(Error::from_rc(rc));
            }
        }
        // Create new queue.
        let queue = Arc::new(crate::threading::ThreadQueue::<Event>::new());
        {
            let mut state = self.state.lock().unwrap();
            state.consumer_queue = Some(Arc::clone(&queue));
        }
        // Register callbacks for the new queue.
        if let Some(handle) = handle {
            let rc1 = set_callbacks(handle.0, self.c_context, Some(on_connection_lost_callback), Some(on_message_arrived_callback), None);
            if rc1 != MQTTASYNC_SUCCESS { self.state.lock().unwrap().consumer_queue = None; return Err(Error::from_rc(rc1)); }
            let rc2 = set_connected(handle.0, self.c_context, Some(on_connected_callback));
            if rc2 != MQTTASYNC_SUCCESS { self.state.lock().unwrap().consumer_queue = None; return Err(Error::from_rc(rc2)); }
            let rc3 = set_disconnected(handle.0, self.c_context, Some(on_disconnected_callback));
            if rc3 != MQTTASYNC_SUCCESS { self.state.lock().unwrap().consumer_queue = None; return Err(Error::from_rc(rc3)); }
        }
        Ok(())
    }

    pub fn stop_consuming(&self) {
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(queue) = state.consumer_queue.take() { queue.close(); }
    }

    pub fn try_consume_message(&self) -> Result<crate::TryConsumeResult, Error> {
        let queue = {
            let state = self.state.lock().unwrap_or_else(|e| e.into_inner());
            state.consumer_queue.as_ref().map(|q| Arc::clone(q))
                .ok_or_else(|| Error::Mqtt { rc: -1, reason_code: ReasonCode::UNSPECIFIED_ERROR, msg: "Consumer not started".to_string() })?
        };
        loop {
            let evt = queue.try_get_for(Duration::ZERO);
            match evt {
                Some(Event::Message(msg)) => return Ok(crate::TryConsumeResult::Message(msg)),
                Some(Event::Connected(_)) => continue,
                Some(Event::ConnectionLost(_)) | Some(Event::Disconnected(..)) | Some(Event::Shutdown) => return Ok(crate::TryConsumeResult::Disconnect),
                None => {
                    if queue.is_closed() { return Ok(crate::TryConsumeResult::Disconnect) }
                    else { return Ok(crate::TryConsumeResult::Empty) }
                }
            }
        }
    }

    pub fn consume_message(&self) -> Result<Option<crate::Message>, crate::Error> {
        let queue = {
            let state = self.state.lock().unwrap_or_else(|e| e.into_inner());
            match state.consumer_queue.as_ref() {
                Some(q) => Arc::clone(q),
                None => return Err(crate::Error::Mqtt {
                    rc: -1,
                    reason_code: crate::ReasonCode::UNSPECIFIED_ERROR,
                    msg: "Consumer not started".to_string(),
                }),
            }
        };
        loop {
            match queue.get() {
                Ok(Event::Message(msg)) => return Ok(Some(msg)),
                Ok(Event::Connected(_)) => continue,
                Ok(Event::ConnectionLost(_)) | Ok(Event::Disconnected(..)) | Ok(Event::Shutdown) => return Ok(None),
                Err(_) => return Ok(None),
            }
        }
    }
}

impl Drop for Client {
    fn drop(&mut self) {
        let state = self.state.lock().unwrap();
        if let Some(handle) = state.handle {
            let mut raw = handle.0;
            destroy(&mut raw);
        }
        if let Some(ctx) = state.persistence_context {
            free_boxed(ctx as *mut MQTTClient_persistence);
        }
        drop(state);
        free_boxed(self.c_context as *mut Arc<Mutex<ClientState>>);
    }
}

impl crate::AsyncClient for Client {
    fn connect(&self, opts: &crate::ConnectOptions) -> Result<Arc<crate::Token>, Error> { self.connect(opts) }
    fn disconnect(&self, opts: &crate::DisconnectOptions) -> Result<Arc<crate::Token>, Error> { self.disconnect(opts) }
    fn publish(&self, msg: crate::Message) -> Result<Arc<crate::Token>, Error> { self.publish(msg) }
    fn subscribe(&self, topic: &str, qos: u8, opts: Option<&crate::SubscribeOptions>) -> Result<Arc<crate::Token>, Error> { self.subscribe(topic, qos, opts) }
    fn unsubscribe(&self, topic: &str) -> Result<Arc<crate::Token>, Error> { self.unsubscribe(topic) }
    fn set_callback(&self, cb: Box<dyn crate::Callback>) -> Result<(), Error> { self.set_callback(cb) }
    fn start_consuming(&self) -> Result<(), Error> { self.start_consuming() }
    fn stop_consuming(&self) { self.stop_consuming() }
    fn connect_default(&self) -> Result<Arc<crate::Token>, Error> { self.connect_default() }
    fn connect_with_listener(&self, opts: &crate::ConnectOptions, user_context: *mut std::ffi::c_void, listener: Box<dyn crate::ActionListener>) -> Result<Arc<crate::Token>, Error> { self.connect_with_listener(opts, user_context, listener) }
    fn disconnect_with_listener(&self, opts: &crate::DisconnectOptions, user_context: *mut std::ffi::c_void, listener: Box<dyn crate::ActionListener>) -> Result<Arc<crate::Token>, Error> { self.disconnect_with_listener(opts, user_context, listener) }
    fn publish_with_listener(&self, msg: crate::Message, user_context: *mut std::ffi::c_void, listener: Box<dyn crate::ActionListener>) -> Result<Arc<crate::Token>, Error> { self.publish_with_listener(msg, user_context, listener) }
    fn subscribe_many(&self, requests: &[crate::SubscribeRequest], opts: Option<&crate::SubscribeOptions>) -> Result<Arc<crate::Token>, Error> { self.subscribe_many(requests, opts) }
    fn unsubscribe_many(&self, topics: &[String]) -> Result<Arc<crate::Token>, Error> { self.unsubscribe_many(topics) }
    fn consume_message(&self) -> Result<Option<crate::Message>, Error> { self.consume_message() }
    fn try_consume_message(&self) -> Result<crate::TryConsumeResult, Error> { self.try_consume_message() }
}
