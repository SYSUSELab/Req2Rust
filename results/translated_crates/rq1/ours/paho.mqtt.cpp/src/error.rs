// 定义错误类型、原因码枚举，以及错误信息格式化。


// unit_id: unit.rust.error.error
// description: 定义 MQTT 操作错误枚举，包含 Mqtt、Timeout、NotConnected、PersistenceError 等变体，供客户端、令牌等模块返回结构化错误。
// requirements_refs: requirements://paho.mqtt.cpp/files/include_mqtt_exception_h
// BEGIN GENERATED BODY unit.rust.error.error
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Error {
    Mqtt {
        rc: i32,
        reason_code: ReasonCode,
        msg: String,
    },
    Timeout,
    NotConnected,
    PersistenceError(String),
}
// END GENERATED BODY unit.rust.error.error

// unit_id: unit.rust.error.reason_code
// description: 定义 MQTT5 原因码类型，采用 newtype 封装 i32 以允许重复数值的原因码（如 SUCCESS、NORMAL_DISCONNECTION 均为 0），通过关联常量提供具名符。
// requirements_refs: requirements://paho.mqtt.cpp/files/include_mqtt_reason_code_h, requirements://paho.mqtt.cpp/files/src_reason_code_cpp
// BEGIN GENERATED BODY unit.rust.error.reason_code
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub struct ReasonCode(pub i32);
// END GENERATED BODY unit.rust.error.reason_code

// unit_id: unit.rust.error.error_impl
// description: 为 Error 实现 Display、std::error::Error 以及辅助构造方法（from_rc、new_timeout 等），提供自动原因码纠正和统一格式化错误消息。
// requirements_refs: requirements://paho.mqtt.cpp/files/include_mqtt_exception_h
// BEGIN GENERATED BODY unit.rust.error.error_impl
impl Error {
    pub fn from_rc(rc: i32) -> Self {
        let msg = crate::ffi::strerror(rc);
        let reason_code = if rc >= 128 {
            ReasonCode(rc)
        } else {
            ReasonCode::SUCCESS
        };
        Error::Mqtt { rc, reason_code, msg }
    }

    pub fn new_timeout() -> Self {
        Error::Timeout
    }

    pub fn new_not_connected() -> Self {
        Error::NotConnected
    }

    pub fn new_persistence_error(msg: impl Into<String>) -> Self {
        Error::PersistenceError(msg.into())
    }

    pub fn new_mqtt(rc: i32, reason_code: ReasonCode, msg: String) -> Self {
        let reason_code = if reason_code == ReasonCode::SUCCESS && rc >= 128 {
            ReasonCode(rc)
        } else {
            reason_code
        };
        Error::Mqtt { rc, reason_code, msg }
    }

    pub fn rc(&self) -> Option<i32> {
        match self {
            Error::Mqtt { rc, .. } => Some(*rc),
            _ => None,
        }
    }

    pub fn reason_code(&self) -> Option<ReasonCode> {
        match self {
            Error::Mqtt { reason_code, .. } => Some(*reason_code),
            _ => None,
        }
    }

    pub fn message(&self) -> &str {
        match self {
            Error::Mqtt { msg, .. } => msg.as_str(),
            Error::PersistenceError(msg) => msg.as_str(),
            Error::Timeout => "Timeout",
            Error::NotConnected => "Not connected",
        }
    }
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Mqtt { rc, reason_code, msg } => {
                write!(f, "MQTT error [{}]", rc)?;
                if !msg.is_empty() {
                    write!(f, ": {}", msg)?;
                }
                if reason_code != &ReasonCode::SUCCESS {
                    write!(f, ". {}", reason_code)?;
                }
                Ok(())
            }
            Error::Timeout => write!(f, "MQTT error [timeout]: Timeout"),
            Error::NotConnected => write!(f, "MQTT error: Not connected"),
            Error::PersistenceError(msg) => write!(f, "MQTT persistence error: {}", msg),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        None
    }
}
// END GENERATED BODY unit.rust.error.error_impl

// unit_id: unit.rust.error.reason_code_impl
// description: 为 ReasonCode 实现 Display、From<i32> 并定义所有 MQTT5 标准原因码常量，提供转字符串描述和整型互转。
// requirements_refs: requirements://paho.mqtt.cpp/files/include_mqtt_reason_code_h, requirements://paho.mqtt.cpp/files/src_reason_code_cpp
// BEGIN GENERATED BODY unit.rust.error.reason_code_impl
impl ReasonCode {
    pub const SUCCESS: ReasonCode = ReasonCode(0);
    pub const NORMAL_DISCONNECTION: ReasonCode = ReasonCode(0);
    pub const GRANTED_QOS_0: ReasonCode = ReasonCode(0);
    pub const GRANTED_QOS_1: ReasonCode = ReasonCode(1);
    pub const GRANTED_QOS_2: ReasonCode = ReasonCode(2);
    pub const DISCONNECT_WITH_WILL_MESSAGE: ReasonCode = ReasonCode(4);
    pub const NO_MATCHING_SUBSCRIBERS: ReasonCode = ReasonCode(16);
    pub const NO_SUBSCRIPTION_FOUND: ReasonCode = ReasonCode(17);
    pub const CONTINUE_AUTHENTICATION: ReasonCode = ReasonCode(24);
    pub const RE_AUTHENTICATE: ReasonCode = ReasonCode(25);
    pub const UNSPECIFIED_ERROR: ReasonCode = ReasonCode(128);
    pub const MALFORMED_PACKET: ReasonCode = ReasonCode(129);
    pub const PROTOCOL_ERROR: ReasonCode = ReasonCode(130);
    pub const IMPLEMENTATION_SPECIFIC_ERROR: ReasonCode = ReasonCode(131);
    pub const UNSUPPORTED_PROTOCOL_VERSION: ReasonCode = ReasonCode(132);
    pub const CLIENT_IDENTIFIER_NOT_VALID: ReasonCode = ReasonCode(133);
    pub const BAD_USER_NAME_OR_PASSWORD: ReasonCode = ReasonCode(134);
    pub const NOT_AUTHORIZED: ReasonCode = ReasonCode(135);
    pub const SERVER_UNAVAILABLE: ReasonCode = ReasonCode(136);
    pub const SERVER_BUSY: ReasonCode = ReasonCode(137);
    pub const BANNED: ReasonCode = ReasonCode(138);
    pub const SERVER_SHUTTING_DOWN: ReasonCode = ReasonCode(139);
    pub const BAD_AUTHENTICATION_METHOD: ReasonCode = ReasonCode(140);
    pub const KEEP_ALIVE_TIMEOUT: ReasonCode = ReasonCode(141);
    pub const SESSION_TAKEN_OVER: ReasonCode = ReasonCode(142);
    pub const TOPIC_FILTER_INVALID: ReasonCode = ReasonCode(143);
    pub const TOPIC_NAME_INVALID: ReasonCode = ReasonCode(144);
    pub const PACKET_IDENTIFIER_IN_USE: ReasonCode = ReasonCode(145);
    pub const PACKET_IDENTIFIER_NOT_FOUND: ReasonCode = ReasonCode(146);
    pub const RECEIVE_MAXIMUM_EXCEEDED: ReasonCode = ReasonCode(147);
    pub const TOPIC_ALIAS_INVALID: ReasonCode = ReasonCode(148);
    pub const PACKET_TOO_LARGE: ReasonCode = ReasonCode(149);
    pub const MESSAGE_RATE_TOO_HIGH: ReasonCode = ReasonCode(150);
    pub const QUOTA_EXCEEDED: ReasonCode = ReasonCode(151);
    pub const ADMINISTRATIVE_ACTION: ReasonCode = ReasonCode(152);
    pub const PAYLOAD_FORMAT_INVALID: ReasonCode = ReasonCode(153);
    pub const RETAIN_NOT_SUPPORTED: ReasonCode = ReasonCode(154);
    pub const QOS_NOT_SUPPORTED: ReasonCode = ReasonCode(155);
    pub const USE_ANOTHER_SERVER: ReasonCode = ReasonCode(156);
    pub const SERVER_MOVED: ReasonCode = ReasonCode(157);
    pub const SHARED_SUBSCRIPTIONS_NOT_SUPPORTED: ReasonCode = ReasonCode(158);
    pub const CONNECTION_RATE_EXCEEDED: ReasonCode = ReasonCode(159);
    pub const MAXIMUM_CONNECT_TIME: ReasonCode = ReasonCode(160);
    pub const SUBSCRIPTION_IDENTIFIERS_NOT_SUPPORTED: ReasonCode = ReasonCode(161);
    pub const WILDCARD_SUBSCRIPTIONS_NOT_SUPPORTED: ReasonCode = ReasonCode(162);

    pub fn to_i32(&self) -> i32 {
        self.0
    }
}

impl std::fmt::Display for ReasonCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = crate::ffi::reason_code_to_string(self.0);
        if !s.is_empty() {
            return write!(f, "{}", s);
        }
        match self.0 {
            0 => write!(f, "Success"),
            1 => write!(f, "Granted QoS 1"),
            2 => write!(f, "Granted QoS 2"),
            4 => write!(f, "Disconnect with will message"),
            16 => write!(f, "No matching subscribers"),
            17 => write!(f, "No subscription found"),
            24 => write!(f, "Continue authentication"),
            25 => write!(f, "Re-authenticate"),
            128 => write!(f, "Unspecified error"),
            129 => write!(f, "Malformed packet"),
            130 => write!(f, "Protocol error"),
            131 => write!(f, "Implementation specific error"),
            132 => write!(f, "Unsupported protocol version"),
            133 => write!(f, "Client identifier not valid"),
            134 => write!(f, "Bad user name or password"),
            135 => write!(f, "Not authorized"),
            136 => write!(f, "Server unavailable"),
            137 => write!(f, "Server busy"),
            138 => write!(f, "Banned"),
            139 => write!(f, "Server shutting down"),
            140 => write!(f, "Bad authentication method"),
            141 => write!(f, "Keep alive timeout"),
            142 => write!(f, "Session taken over"),
            143 => write!(f, "Topic filter invalid"),
            144 => write!(f, "Topic name invalid"),
            145 => write!(f, "Packet identifier in use"),
            146 => write!(f, "Packet identifier not found"),
            147 => write!(f, "Receive maximum exceeded"),
            148 => write!(f, "Topic alias invalid"),
            149 => write!(f, "Packet too large"),
            150 => write!(f, "Message rate too high"),
            151 => write!(f, "Quota exceeded"),
            152 => write!(f, "Administrative action"),
            153 => write!(f, "Payload format invalid"),
            154 => write!(f, "Retain not supported"),
            155 => write!(f, "QoS not supported"),
            156 => write!(f, "Use another server"),
            157 => write!(f, "Server moved"),
            158 => write!(f, "Shared subscriptions not supported"),
            159 => write!(f, "Connection rate exceeded"),
            160 => write!(f, "Maximum connect time"),
            161 => write!(f, "Subscription identifiers not supported"),
            162 => write!(f, "Wildcard subscriptions not supported"),
            _ => write!(f, "ReasonCode({})", self.0),
        }
    }
}

impl From<i32> for ReasonCode {
    fn from(val: i32) -> Self {
        ReasonCode(val)
    }
}

impl Default for ReasonCode {
    fn default() -> Self {
        ReasonCode(0)
    }
}
// END GENERATED BODY unit.rust.error.reason_code_impl
