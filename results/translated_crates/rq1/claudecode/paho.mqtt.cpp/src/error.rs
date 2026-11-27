// error.rs - MQTT 异常和错误处理
// 对应 C++ 文件: include/mqtt/exception.h, src/reason_code.cpp

use std::fmt;
use crate::reason_code::ReasonCode;

/// MQTT 库错误类型
#[non_exhaustive]
pub enum Error {
    /// 通用 MQTT 错误
    Mqtt {
        /// 返回码
        return_code: i32,
        /// MQTT v5 reason code
        reason_code: ReasonCode,
        /// 错误消息
        message: String,
    },
    /// 缺少预期的服务器响应
    MissingResponse(String),
    /// 操作超时
    Timeout,
    /// 持久化错误
    Persistence(String),
    /// 安全相关错误
    Security(String),
    /// 连接错误
    Connection(String),
    /// 无效参数
    InvalidArgument(String),
    /// 协议错误
    Protocol(String),
    /// I/O 错误
    Io(std::io::Error),
    /// TLS 错误
    Tls(String),
    /// 已断开连接
    Disconnected,
    /// 服务器拒绝
    ServerRefused(ReasonCode),
    /// 无效的 QoS 值
    BadQos,
    /// 无效的主题
    BadTopic(String),
}

impl fmt::Debug for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Mqtt { return_code, reason_code, message } => {
                write!(
                    f,
                    "MQTT error [{}]: {} (reason code: {})",
                    return_code, message, reason_code
                )
            }
            Error::MissingResponse(rsp) => {
                write!(f, "Missing {} response", rsp)
            }
            Error::Timeout => write!(f, "Timeout"),
            Error::Persistence(msg) => write!(f, "Persistence error: {}", msg),
            Error::Security(msg) => write!(f, "Security error: {}", msg),
            Error::Connection(msg) => write!(f, "Connection error: {}", msg),
            Error::InvalidArgument(msg) => write!(f, "Invalid argument: {}", msg),
            Error::Protocol(msg) => write!(f, "Protocol error: {}", msg),
            Error::Io(err) => write!(f, "I/O error: {}", err),
            Error::Tls(msg) => write!(f, "TLS error: {}", msg),
            Error::Disconnected => write!(f, "Disconnected"),
            Error::ServerRefused(rc) => write!(f, "Server refused: {}", rc),
            Error::BadQos => write!(f, "Bad QoS: must be 0, 1, or 2"),
            Error::BadTopic(msg) => write!(f, "Bad topic: {}", msg),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Io(err) => Some(err),
            _ => None,
        }
    }
}

impl From<std::io::Error> for Error {
    fn from(err: std::io::Error) -> Self {
        Error::Io(err)
    }
}

impl From<native_tls::Error> for Error {
    fn from(err: native_tls::Error) -> Self {
        Error::Tls(err.to_string())
    }
}

impl From<url::ParseError> for Error {
    fn from(err: url::ParseError) -> Self {
        Error::InvalidArgument(format!("URL parse error: {}", err))
    }
}

/// MQTT 操作结果类型
pub type Result<T> = std::result::Result<T, Error>;

/// 错误返回码常量
pub mod return_codes {
    pub const SUCCESS: i32 = 0;
    pub const FAILURE: i32 = -1;
    pub const DISCONNECTED: i32 = -3;
    pub const MAX_MESSAGES_INFLIGHT: i32 = -4;
    pub const BAD_UTF8: i32 = -5;
    pub const NULL_PARAMETER: i32 = -6;
    pub const TOPIC_NAME_TRUNCATED: i32 = -7;
    pub const BAD_STRUCTURE: i32 = -8;
    pub const BAD_QOS: i32 = -9;
    pub const NO_MORE_MSGIDS: i32 = -10;
    pub const OPERATION_INCOMPLETE: i32 = -11;
    pub const MAX_BUFFERED_MESSAGES: i32 = -12;
    pub const SSL_NOT_SUPPORTED: i32 = -13;
    pub const BAD_PROTOCOL: i32 = -14;
    pub const BAD_MQTT_OPTION: i32 = -15;
    pub const WRONG_MQTT_VERSION: i32 = -16;
    pub const PERSISTENCE_ERROR: i32 = -19;
    pub const SOCKET_ERROR: i32 = -24;
    pub const BAD_VERSION: i32 = -26;
}

/// 从返回码创建 MQTT 错误
pub fn mqtt_error(rc: i32, msg: &str) -> Error {
    Error::Mqtt {
        return_code: rc,
        reason_code: ReasonCode::SUCCESS,
        message: msg.to_string(),
    }
}

/// 验证 QoS 值
pub fn validate_qos(qos: i32) -> Result<()> {
    if qos < 0 || qos > 2 {
        Err(Error::BadQos)
    } else {
        Ok(())
    }
}
