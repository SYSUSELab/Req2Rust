// options.rs - MQTT 连接、断开、遗嘱、SSL、订阅和创建选项
// 对应 C++ 文件:
//   include/mqtt/connect_options.h, include/mqtt/disconnect_options.h,
//   include/mqtt/will_options.h, include/mqtt/ssl_options.h,
//   include/mqtt/subscribe_options.h, include/mqtt/create_options.h,
//   include/mqtt/response_options.h
//   src/connect_options.cpp, src/disconnect_options.cpp,
//   src/will_options.cpp, src/ssl_options.cpp, src/create_options.cpp

use std::time::Duration;

use crate::properties::Properties;

/// MQTT 协议版本
pub const MQTTVERSION_DEFAULT: i32 = 0;
pub const MQTTVERSION_3_1: i32 = 3;
pub const MQTTVERSION_3_1_1: i32 = 4;
pub const MQTTVERSION_5: i32 = 5;

// ==========================================================================
// Will Options — 遗嘱消息
// ==========================================================================

/// 遗嘱消息选项 — 定义客户端异常断开时服务器应发布的遗嘱消息
#[derive(Debug, Clone)]
pub struct WillOptions {
    /// 遗嘱主题
    pub topic: Option<String>,
    /// 遗嘱消息负载
    pub payload: Option<Vec<u8>>,
    /// 遗嘱消息 QoS
    pub qos: i32,
    /// 遗嘱消息是否保留
    pub retained: bool,
    /// MQTT v5 遗嘱属性
    pub properties: Properties,
    /// MQTT v5 遗嘱延迟间隔
    pub will_delay_interval: Option<u32>,
}

impl Default for WillOptions {
    fn default() -> Self {
        WillOptions {
            topic: None,
            payload: None,
            qos: 0,
            retained: false,
            properties: Properties::new(),
            will_delay_interval: None,
        }
    }
}

impl WillOptions {
    pub fn new() -> Self {
        Self::default()
    }
}

// ==========================================================================
// SSL Options — SSL/TLS 连接选项
// ==========================================================================

/// SSL/TLS 连接选项
#[derive(Debug, Clone)]
pub struct SslOptions {
    /// CA 证书文件路径
    pub trust_store: Option<String>,
    /// 客户端证书文件路径
    pub key_store: Option<String>,
    /// 客户端私钥文件路径
    pub private_key: Option<String>,
    /// 私钥密码
    pub private_key_password: Option<String>,
    /// 是否启用服务器证书验证
    pub enable_server_cert_auth: bool,
    /// 是否验证证书中的主机名
    pub verify_hostname: bool,
    /// 启用的加密套件列表
    pub enabled_cipher_suites: Option<String>,
    /// 最低 TLS 版本
    pub min_tls_version: Option<String>,
    /// ALPN 协议列表
    pub alpn_protos: Vec<String>,
}

impl Default for SslOptions {
    fn default() -> Self {
        SslOptions {
            trust_store: None,
            key_store: None,
            private_key: None,
            private_key_password: None,
            enable_server_cert_auth: true,
            verify_hostname: true,
            enabled_cipher_suites: None,
            min_tls_version: None,
            alpn_protos: Vec::new(),
        }
    }
}

impl SslOptions {
    pub fn new() -> Self {
        Self::default()
    }

    /// 判断是否有任何 SSL 选项被设置
    pub fn is_enabled(&self) -> bool {
        self.trust_store.is_some()
            || self.key_store.is_some()
            || self.private_key.is_some()
    }
}

/// SSL 选项构建器
pub struct SslOptionsBuilder {
    options: SslOptions,
}

impl SslOptionsBuilder {
    pub fn new() -> Self {
        SslOptionsBuilder {
            options: SslOptions::default(),
        }
    }

    pub fn trust_store(mut self, path: impl Into<String>) -> Self {
        self.options.trust_store = Some(path.into());
        self
    }

    pub fn key_store(mut self, path: impl Into<String>) -> Self {
        self.options.key_store = Some(path.into());
        self
    }

    pub fn private_key(mut self, path: impl Into<String>) -> Self {
        self.options.private_key = Some(path.into());
        self
    }

    pub fn private_key_password(mut self, pw: impl Into<String>) -> Self {
        self.options.private_key_password = Some(pw.into());
        self
    }

    pub fn enable_server_cert_auth(mut self, on: bool) -> Self {
        self.options.enable_server_cert_auth = on;
        self
    }

    pub fn finalize(self) -> SslOptions {
        self.options
    }
}

// ==========================================================================
// Connect Options — 连接选项
// ==========================================================================

/// 连接到服务器的选项
#[derive(Debug, Clone)]
pub struct ConnectOptions {
    /// MQTT 协议版本
    pub mqtt_version: i32,
    /// 保活间隔 (秒)
    pub keep_alive_interval: Duration,
    /// 是否清除服务器上已有的会话
    pub clean_start: bool,
    /// 连接超时时间
    pub connect_timeout: Duration,
    /// 是否自动重连
    pub automatic_reconnect: bool,
    /// 最小重连间隔
    pub min_retry_interval: Duration,
    /// 最大重连间隔
    pub max_retry_interval: Duration,
    /// 用户名
    pub user_name: Option<String>,
    /// 密码
    pub password: Option<Vec<u8>>,
    /// 遗嘱选项
    pub will_options: Option<WillOptions>,
    /// SSL/TLS 选项
    pub ssl_options: Option<SslOptions>,
    /// MQTT v5 连接属性
    pub properties: Properties,
    /// 服务器 URI 列表 (用于多服务器故障转移)
    pub server_uris: Vec<String>,
    /// HTTP 头部 (WebSocket)
    pub http_headers: Vec<(String, String)>,
    /// HTTP 代理 (WebSocket)
    pub http_proxy: Option<String>,
    /// HTTPS 代理 (WebSocket)
    pub https_proxy: Option<String>,
}

impl Default for ConnectOptions {
    fn default() -> Self {
        ConnectOptions {
            mqtt_version: MQTTVERSION_DEFAULT,
            keep_alive_interval: Duration::from_secs(60),
            clean_start: true,
            connect_timeout: Duration::from_secs(30),
            automatic_reconnect: false,
            min_retry_interval: Duration::from_secs(1),
            max_retry_interval: Duration::from_secs(60),
            user_name: None,
            password: None,
            will_options: None,
            ssl_options: None,
            properties: Properties::new(),
            server_uris: Vec::new(),
            http_headers: Vec::new(),
            http_proxy: None,
            https_proxy: None,
        }
    }
}

impl ConnectOptions {
    pub fn new() -> Self {
        Self::default()
    }

    /// 创建 MQTT v5 连接选项
    pub fn v5() -> Self {
        let mut opts = Self::default();
        opts.mqtt_version = MQTTVERSION_5;
        opts
    }
}

/// 连接选项构建器 (对应 C++ 的 connect_options_builder)
pub struct ConnectOptionsBuilder {
    options: ConnectOptions,
}

impl ConnectOptionsBuilder {
    pub fn new() -> Self {
        ConnectOptionsBuilder {
            options: ConnectOptions::default(),
        }
    }

    pub fn mqtt_version(mut self, ver: i32) -> Self {
        self.options.mqtt_version = ver;
        self
    }

    pub fn keep_alive_interval(mut self, dur: Duration) -> Self {
        self.options.keep_alive_interval = dur;
        self
    }

    pub fn clean_start(mut self, on: bool) -> Self {
        self.options.clean_start = on;
        self
    }

    pub fn connect_timeout(mut self, dur: Duration) -> Self {
        self.options.connect_timeout = dur;
        self
    }

    pub fn automatic_reconnect(mut self, on: bool) -> Self {
        self.options.automatic_reconnect = on;
        self
    }

    pub fn user_name(mut self, name: impl Into<String>) -> Self {
        self.options.user_name = Some(name.into());
        self
    }

    pub fn password(mut self, pw: impl Into<Vec<u8>>) -> Self {
        self.options.password = Some(pw.into());
        self
    }

    pub fn will_options(mut self, will: WillOptions) -> Self {
        self.options.will_options = Some(will);
        self
    }

    pub fn ssl_options(mut self, ssl: SslOptions) -> Self {
        self.options.ssl_options = Some(ssl);
        self
    }

    pub fn properties(mut self, props: Properties) -> Self {
        self.options.properties = props;
        self
    }

    pub fn server_uris(mut self, uris: Vec<String>) -> Self {
        self.options.server_uris = uris;
        self
    }

    pub fn finalize(self) -> ConnectOptions {
        self.options
    }
}

// ==========================================================================
// Disconnect Options — 断开连接选项
// ==========================================================================

/// 断开连接的选项
#[derive(Debug, Clone)]
pub struct DisconnectOptions {
    /// 断开前的优雅超时（毫秒）
    pub timeout: i32,
    /// MQTT v5 断连原因码
    pub reason_code: crate::reason_code::ReasonCode,
    /// MQTT v5 断连属性
    pub properties: Properties,
}

impl Default for DisconnectOptions {
    fn default() -> Self {
        DisconnectOptions {
            timeout: 0,
            reason_code: crate::reason_code::ReasonCode::SUCCESS,
            properties: Properties::new(),
        }
    }
}

impl DisconnectOptions {
    pub fn new() -> Self {
        Self::default()
    }
}

/// 断开选项构建器
pub struct DisconnectOptionsBuilder {
    options: DisconnectOptions,
}

impl DisconnectOptionsBuilder {
    pub fn new() -> Self {
        DisconnectOptionsBuilder {
            options: DisconnectOptions::default(),
        }
    }

    pub fn timeout(mut self, ms: i32) -> Self {
        self.options.timeout = ms;
        self
    }

    pub fn reason_code(mut self, rc: crate::reason_code::ReasonCode) -> Self {
        self.options.reason_code = rc;
        self
    }

    pub fn properties(mut self, props: Properties) -> Self {
        self.options.properties = props;
        self
    }

    pub fn finalize(self) -> DisconnectOptions {
        self.options
    }
}

// ==========================================================================
// Subscribe Options — 订阅选项
// ==========================================================================

/// 订阅选项
#[derive(Debug, Clone, Copy)]
pub struct SubscribeOptions {
    /// 是否不转发此客户端发布的消息
    pub no_local: bool,
    /// 消息是否以原始保留标志转发
    pub retain_as_published: bool,
    /// 保留消息处理方式: 0=发送保留消息, 1=仅新订阅发送, 2=不发送
    pub retain_handling: u8,
}

impl Default for SubscribeOptions {
    fn default() -> Self {
        SubscribeOptions {
            no_local: false,
            retain_as_published: false,
            retain_handling: 0,
        }
    }
}

impl SubscribeOptions {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn no_local(mut self, on: bool) -> Self {
        self.no_local = on;
        self
    }

    pub fn retain_as_published(mut self, on: bool) -> Self {
        self.retain_as_published = on;
        self
    }

    pub fn retain_handling(mut self, h: u8) -> Self {
        self.retain_handling = h;
        self
    }
}

// ==========================================================================
// Response Options — 响应选项
// ==========================================================================

/// 响应选项（用于自定义请求-响应行为）
#[derive(Debug, Clone)]
pub struct ResponseOptions {
    /// MQTT v5 响应属性
    pub properties: Properties,
}

impl Default for ResponseOptions {
    fn default() -> Self {
        ResponseOptions {
            properties: Properties::new(),
        }
    }
}

impl ResponseOptions {
    pub fn new() -> Self {
        Self::default()
    }
}

// ==========================================================================
// Create Options — 创建客户端选项
// ==========================================================================

/// 创建客户端时的选项
#[derive(Debug, Clone)]
pub struct CreateOptions {
    /// 服务器 URI
    pub server_uri: Option<String>,
    /// 客户端 ID
    pub client_id: Option<String>,
    /// 持久化类型
    pub persistence_type: crate::persistence::PersistenceType,
    /// 最大缓存消息数
    pub max_buffered_messages: Option<i32>,
    /// 是否在断开连接时发送缓存消息
    pub send_while_disconnected: bool,
    /// 缓存满时是否删除最旧消息
    pub delete_oldest_messages: bool,
    /// 是否恢复先前的订阅
    pub restore_messages: bool,
    /// MQTT 协议版本
    pub mqtt_version: i32,
}

impl Default for CreateOptions {
    fn default() -> Self {
        CreateOptions {
            server_uri: None,
            client_id: None,
            persistence_type: crate::persistence::PersistenceType::None,
            max_buffered_messages: None,
            send_while_disconnected: false,
            delete_oldest_messages: false,
            restore_messages: false,
            mqtt_version: MQTTVERSION_DEFAULT,
        }
    }
}

impl CreateOptions {
    pub fn new() -> Self {
        Self::default()
    }

    /// 使用指定的服务器 URI 和客户端 ID 创建选项
    pub fn with_server(server_uri: impl Into<String>, client_id: impl Into<String>) -> Self {
        CreateOptions {
            server_uri: Some(server_uri.into()),
            client_id: Some(client_id.into()),
            ..Default::default()
        }
    }
}

/// 创建选项构建器
pub struct CreateOptionsBuilder {
    options: CreateOptions,
}

impl CreateOptionsBuilder {
    pub fn new() -> Self {
        CreateOptionsBuilder {
            options: CreateOptions::default(),
        }
    }

    pub fn server_uri(mut self, uri: impl Into<String>) -> Self {
        self.options.server_uri = Some(uri.into());
        self
    }

    pub fn client_id(mut self, id: impl Into<String>) -> Self {
        self.options.client_id = Some(id.into());
        self
    }

    pub fn max_buffered_messages(mut self, n: i32) -> Self {
        self.options.max_buffered_messages = Some(n);
        self
    }

    pub fn send_while_disconnected(mut self) -> Self {
        self.options.send_while_disconnected = true;
        self
    }

    pub fn delete_oldest_messages(mut self) -> Self {
        self.options.delete_oldest_messages = true;
        self
    }

    pub fn restore_messages(mut self) -> Self {
        self.options.restore_messages = true;
        self
    }

    pub fn mqtt_version(mut self, ver: i32) -> Self {
        self.options.mqtt_version = ver;
        self
    }

    pub fn finalize(self) -> CreateOptions {
        self.options
    }
}
