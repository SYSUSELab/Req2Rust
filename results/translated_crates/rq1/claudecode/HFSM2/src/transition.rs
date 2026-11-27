// HFSM2 Rust Port - 转换和负载
// 对应原 C++ TransitionT 和 Payload

use crate::types::*;

// ---------------------------------------------------------------------------
// Transition — 带负载的转换
// ---------------------------------------------------------------------------

/// 带负载的转换
#[derive(Debug, Clone)]
pub struct Transition<P = EmptyPayload> {
    /// 转换类型
    pub trans_type: TransitionType,
    /// 负载数据
    pub payload: P,
}

impl Transition<EmptyPayload> {
    /// 创建无负载转换
    pub fn new(trans_type: TransitionType) -> Self {
        Transition {
            trans_type,
            payload: EmptyPayload,
        }
    }
}

impl<P> Transition<P> {
    /// 创建带负载转换
    pub fn with_payload(trans_type: TransitionType, payload: P) -> Self {
        Transition { trans_type, payload }
    }
}

impl<P: Default> Default for Transition<P> {
    fn default() -> Self {
        Transition {
            trans_type: TransitionType::Change,
            payload: P::default(),
        }
    }
}

// ---------------------------------------------------------------------------
// 带负载的转换请求
// ---------------------------------------------------------------------------

/// 带负载的转换请求条目
#[derive(Debug, Clone)]
pub struct TransitionRequest<P = EmptyPayload> {
    /// 目标状态 ID
    pub destination: StateID,
    /// 转换
    pub transition: Transition<P>,
}

impl<P> TransitionRequest<P> {
    pub fn new(destination: StateID, transition: Transition<P>) -> Self {
        TransitionRequest {
            destination,
            transition,
        }
    }
}
