use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RetainHandling {
    SendRetained = 0,
    DoNotSendOnSubscribe = 1,
    DoNotSendAtAll = 2,
}

pub struct WillOptions {
    pub topic: String,
    pub payload: Vec<u8>,
    pub qos: u8,
    pub retained: bool,
    pub properties: crate::Properties,
}

impl WillOptions {
    pub fn new(topic: String, payload: Vec<u8>, qos: u8, retained: bool) -> Self {
        WillOptions { topic, payload, qos, retained, properties: crate::Properties::new() }
    }
}

pub struct SSLOptions {
    pub trust_store: String,
    pub key_store: String,
    pub private_key: String,
    pub private_key_password: String,
    pub enabled_cipher_suites: String,
    pub ca_path: String,
}

impl SSLOptions {
    pub fn new() -> Self {
        Self { trust_store: String::new(), key_store: String::new(), private_key: String::new(), private_key_password: String::new(), enabled_cipher_suites: String::new(), ca_path: String::new() }
    }
}

impl Default for SSLOptions {
    fn default() -> Self { Self::new() }
}

pub struct ConnectOptions {
    pub keep_alive_interval: Duration,
    pub clean_session: bool,
    pub clean_start: bool,
    pub will: Option<WillOptions>,
    pub ssl: Option<SSLOptions>,
    pub uris: Vec<String>,
    pub username: Option<String>,
    pub password: Option<String>,
    pub automatic_reconnect: bool,
    pub min_retry_interval: Duration,
    pub max_retry_interval: Duration,
    pub connect_timeout: Duration,
    pub server_uris: Vec<String>,
    pub mqtt_version: u32,
}

impl ConnectOptions {
    pub fn builder() -> ConnectOptionsBuilder {
        ConnectOptionsBuilder::new_v3()
    }
}

pub struct ConnectOptionsBuilder {
    mqtt_version: u8,
    keep_alive_interval: Duration,
    clean_session: Option<bool>,
    clean_start: Option<bool>,
    will: Option<WillOptions>,
    ssl: Option<SSLOptions>,
    uris: Option<Vec<String>>,
    server_uris: Option<Vec<String>>,
    automatic_reconnect: Option<bool>,
    connect_timeout: Option<Duration>,
    username: Option<String>,
    password: Option<String>,
}

impl ConnectOptionsBuilder {
    pub fn new_v3() -> Self {
        ConnectOptionsBuilder {
            mqtt_version: 3,
            keep_alive_interval: Duration::from_secs(60),
            clean_session: Some(true),
            clean_start: None,
            will: None,
            ssl: None,
            uris: None,
            server_uris: None,
            automatic_reconnect: None,
            connect_timeout: None,
            username: None,
            password: None,
        }
    }

    pub fn new_v5() -> Self {
        ConnectOptionsBuilder {
            mqtt_version: 5,
            keep_alive_interval: Duration::from_secs(60),
            clean_session: None,
            clean_start: Some(true),
            ..Self::new_v3()
        }
    }

    pub fn new_ws() -> Self { Self { keep_alive_interval: Duration::from_secs(45), ..Self::new_v3() } }
    pub fn new_v5_ws() -> Self { Self { keep_alive_interval: Duration::from_secs(45), ..Self::new_v5() } }

    pub fn keep_alive_interval(mut self, d: Duration) -> Self { self.keep_alive_interval = d; self }
    pub fn clean_session(mut self, b: bool) -> Self { if self.mqtt_version < 5 { self.clean_session = Some(b); } self }
    pub fn clean_start(mut self, b: bool) -> Self { if self.mqtt_version >= 5 { self.clean_start = Some(b); } self }
    pub fn mqtt_version(mut self, v: u8) -> Self {
        self.mqtt_version = v;
        if v < 5 {
            self.clean_start = None;
        } else {
            self.clean_session = None;
        }
        self
    }
    pub fn will(mut self, w: WillOptions) -> Self { self.will = Some(w); self }
    pub fn ssl(mut self, s: SSLOptions) -> Self { self.ssl = Some(s); self }
    pub fn uris(mut self, u: Vec<String>) -> Self { self.uris = Some(u); self }
    pub fn server_uris(mut self, u: Vec<String>) -> Self { self.server_uris = Some(u); self }
    pub fn automatic_reconnect(mut self, b: bool) -> Self { self.automatic_reconnect = Some(b); self }
    pub fn connect_timeout(mut self, d: Duration) -> Self { self.connect_timeout = Some(d); self }
    pub fn username(mut self, u: String) -> Self { self.username = Some(u); self }
    pub fn password(mut self, p: String) -> Self { self.password = Some(p); self }

    pub fn build(self) -> ConnectOptions {
        let clean_session = if self.mqtt_version < 5 {
            self.clean_session.unwrap_or(true)
        } else {
            false
        };
        let clean_start = if self.mqtt_version >= 5 {
            self.clean_start.unwrap_or(true)
        } else {
            false
        };
        let server_uris = self.server_uris.unwrap_or_default();
        let uris = self.uris.unwrap_or(server_uris.clone());
        ConnectOptions {
            mqtt_version: self.mqtt_version as u32,
            keep_alive_interval: self.keep_alive_interval,
            clean_session,
            clean_start,
            will: self.will,
            ssl: self.ssl,
            uris,
            automatic_reconnect: self.automatic_reconnect.unwrap_or(true),
            min_retry_interval: Duration::from_secs(1),
            max_retry_interval: Duration::from_secs(60),
            connect_timeout: self.connect_timeout.unwrap_or(Duration::from_secs(30)),
            server_uris,
            username: self.username,
            password: self.password,
        }
    }
}

pub struct DisconnectOptions {
    pub timeout: Duration,
    pub reason_code: crate::ReasonCode,
    pub properties: crate::Properties,
}

impl DisconnectOptions {
    pub fn new() -> Self {
        DisconnectOptions { timeout: Duration::from_secs(30), reason_code: crate::ReasonCode::NORMAL_DISCONNECTION, properties: crate::Properties::default() }
    }
    pub fn timeout(mut self, timeout: Duration) -> Self { self.timeout = timeout; self }
    pub fn reason_code(mut self, reason_code: crate::ReasonCode) -> Self { self.reason_code = reason_code; self }
    pub fn properties(mut self, properties: crate::Properties) -> Self { self.properties = properties; self }
}

impl Default for DisconnectOptions {
    fn default() -> Self { Self::new() }
}

#[derive(Debug, Clone)]
pub struct CreateOptions {
    pub mqtt_version: u8,
    pub max_buffered_messages: u32,
    pub send_while_disconnected: bool,
    pub delete_oldest_messages: bool,
    pub server_uri: String,
    pub client_id: String,
    pub persistence_dir: Option<String>,
}

impl CreateOptions {
    pub fn new() -> Self {
        CreateOptions {
            mqtt_version: 5,
            max_buffered_messages: 0,
            send_while_disconnected: false,
            delete_oldest_messages: false,
            server_uri: String::new(),
            client_id: String::new(),
            persistence_dir: None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct SubscribeOptions {
    pub no_local: bool,
    pub retain_as_published: bool,
    pub retain_handling: RetainHandling,
}

impl SubscribeOptions {
    pub fn new() -> Self {
        Self { no_local: false, retain_as_published: false, retain_handling: RetainHandling::SendRetained }
    }
    pub fn no_local(mut self, val: bool) -> Self { self.no_local = val; self }
    pub fn retain_as_published(mut self, val: bool) -> Self { self.retain_as_published = val; self }
    pub fn retain_handling(mut self, val: RetainHandling) -> Self { self.retain_handling = val; self }
}

pub struct ResponseOptions {
    pub properties: crate::Properties,
    pub subscribe_options: Option<SubscribeOptions>,
}

impl ResponseOptions {
    pub fn new() -> Self {
        ResponseOptions { properties: crate::Properties::new(), subscribe_options: None }
    }
}
