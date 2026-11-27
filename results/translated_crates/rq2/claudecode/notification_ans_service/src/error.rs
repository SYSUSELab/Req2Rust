use thiserror::Error;

/// ANS Error codes matching the OHOS ErrCode definitions
#[derive(Error, Debug, Clone, PartialEq, Eq)]
pub enum AnsError {
    #[error("Success")]
    Ok,

    #[error("Invalid parameter")]
    InvalidParam,

    #[error("Permission denied")]
    PermissionDenied,

    #[error("Non-system application")]
    NonSystemApp,

    #[error("Notification not allowed")]
    NotAllowed,

    #[error("Bundle not found")]
    BundleNotFound,

    #[error("Invalid bundle name")]
    InvalidBundle,

    #[error("Invalid UID")]
    InvalidUid,

    #[error("Get active user failed")]
    GetActiveUserFailed,

    #[error("Notification already exists")]
    NotificationExists,

    #[error("Notification not found")]
    NotificationNotFound,

    #[error("Slot not found")]
    SlotNotFound,

    #[error("Slot already exists")]
    SlotExists,

    #[error("Subscriber not found")]
    SubscriberNotFound,

    #[error("Flow control")]
    FlowControl,

    #[error("Dialog is popping")]
    DialogIsPopping,

    #[error("Dialog service error")]
    DialogServiceError,

    #[error("System error")]
    SystemError,

    #[error("IPC error")]
    IpcError,

    #[error("Database error")]
    DatabaseError,

    #[error("Distributed operation failed")]
    DistributedOperationFailed,

    #[error("No memory")]
    NoMemory,

    #[error("Internal error")]
    InternalError,

    #[error("Operation failed")]
    OperationFailed,

    #[error("Timer error")]
    TimerError,

    #[error("JSON parse error")]
    JsonError,

    #[error("Config not found")]
    ConfigNotFound,

    #[error("Duplicate message")]
    DuplicateMsg,

    #[error("Prepared notification not ready")]
    NotPrepared,

    #[error("Not supported")]
    NotSupported,

    #[error("Service exception: {0}")]
    ServiceException(String),

    #[error("Unknown error: {0}")]
    Unknown(i32),
}

impl AnsError {
    pub fn from_err_code(code: i32) -> Self {
        match code {
            0 => AnsError::Ok,
            -1 => AnsError::InvalidParam,
            -2 => AnsError::PermissionDenied,
            -3 => AnsError::NonSystemApp,
            -4 => AnsError::NotAllowed,
            -5 => AnsError::BundleNotFound,
            -6 => AnsError::InvalidBundle,
            -7 => AnsError::InvalidUid,
            -8 => AnsError::GetActiveUserFailed,
            -9 => AnsError::NotificationExists,
            -10 => AnsError::NotificationNotFound,
            -11 => AnsError::SlotNotFound,
            -12 => AnsError::SlotExists,
            -13 => AnsError::SubscriberNotFound,
            -14 => AnsError::FlowControl,
            -15 => AnsError::DialogIsPopping,
            -16 => AnsError::DialogServiceError,
            -17 => AnsError::SystemError,
            -18 => AnsError::IpcError,
            -19 => AnsError::DatabaseError,
            -20 => AnsError::DistributedOperationFailed,
            -21 => AnsError::NoMemory,
            -22 => AnsError::InternalError,
            -23 => AnsError::OperationFailed,
            -24 => AnsError::TimerError,
            -25 => AnsError::JsonError,
            -26 => AnsError::ConfigNotFound,
            -27 => AnsError::DuplicateMsg,
            -28 => AnsError::NotPrepared,
            -29 => AnsError::NotSupported,
            _ => AnsError::Unknown(code),
        }
    }

    pub fn to_err_code(&self) -> i32 {
        match self {
            AnsError::Ok => 0,
            AnsError::InvalidParam => -1,
            AnsError::PermissionDenied => -2,
            AnsError::NonSystemApp => -3,
            AnsError::NotAllowed => -4,
            AnsError::BundleNotFound => -5,
            AnsError::InvalidBundle => -6,
            AnsError::InvalidUid => -7,
            AnsError::GetActiveUserFailed => -8,
            AnsError::NotificationExists => -9,
            AnsError::NotificationNotFound => -10,
            AnsError::SlotNotFound => -11,
            AnsError::SlotExists => -12,
            AnsError::SubscriberNotFound => -13,
            AnsError::FlowControl => -14,
            AnsError::DialogIsPopping => -15,
            AnsError::DialogServiceError => -16,
            AnsError::SystemError => -17,
            AnsError::IpcError => -18,
            AnsError::DatabaseError => -19,
            AnsError::DistributedOperationFailed => -20,
            AnsError::NoMemory => -21,
            AnsError::InternalError => -22,
            AnsError::OperationFailed => -23,
            AnsError::TimerError => -24,
            AnsError::JsonError => -25,
            AnsError::ConfigNotFound => -26,
            AnsError::DuplicateMsg => -27,
            AnsError::NotPrepared => -28,
            AnsError::NotSupported => -29,
            AnsError::ServiceException(_) => -17,
            AnsError::Unknown(code) => *code,
        }
    }

    pub fn is_ok(&self) -> bool {
        matches!(self, AnsError::Ok)
    }
}

impl From<String> for AnsError {
    fn from(s: String) -> Self {
        AnsError::ServiceException(s)
    }
}

impl From<serde_json::Error> for AnsError {
    fn from(_: serde_json::Error) -> Self {
        AnsError::JsonError
    }
}

/// Result type alias for ANS operations
pub type AnsResult<T> = Result<T, AnsError>;

/// Convenience constants matching OHOS ERR_OK
pub const ERR_OK: i32 = 0;
pub const ERR_ANS_INVALID_PARAM: i32 = -1;
pub const ERR_ANS_PERMISSION_DENIED: i32 = -2;
pub const ERR_ANS_NON_SYSTEM_APP: i32 = -3;
pub const ERR_ANS_NOT_ALLOWED: i32 = -4;
pub const ERR_ANS_INVALID_BUNDLE: i32 = -6;
pub const ERR_ANS_INVALID_UID: i32 = -7;
pub const ERR_ANS_GET_ACTIVE_USER_FAILED: i32 = -8;
pub const ERR_ANS_DIALOG_IS_POPPING: i32 = -15;
pub const ERR_ANS_DIALOG_SERVICE_ERROR: i32 = -16;
pub const ERR_ANS_DUPLICATE_MSG: i32 = -27;
