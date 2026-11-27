// token.rs - 异步操作令牌
// 对应 C++ 文件: include/mqtt/token.h, src/token.cpp
// 提供跟踪异步操作完成的机制

use std::fmt;
use std::sync::{Arc, Condvar, Mutex, Weak};
use std::time::Duration;

use crate::error::{Error, Result};
use crate::reason_code::ReasonCode;

/// 令牌类型 (对应 C++ 的 token::Type)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TokenType {
    Connect,
    Subscribe,
    Publish,
    Unsubscribe,
    Disconnect,
}

impl fmt::Display for TokenType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TokenType::Connect => write!(f, "CONNECT"),
            TokenType::Subscribe => write!(f, "SUBSCRIBE"),
            TokenType::Publish => write!(f, "PUBLISH"),
            TokenType::Unsubscribe => write!(f, "UNSUBSCRIBE"),
            TokenType::Disconnect => write!(f, "DISCONNECT"),
        }
    }
}

/// 服务器响应类型枚举
#[derive(Debug, Clone)]
pub enum ServerResponse {
    Connect(ConnectResponse),
    Subscribe(SubscribeResponse),
    Unsubscribe(UnsubscribeResponse),
    None,
}

/// 连接响应
#[derive(Debug, Clone)]
pub struct ConnectResponse {
    pub server_uri: String,
    pub mqtt_version: i32,
    pub session_present: bool,
    pub reason_code: ReasonCode,
}

/// 订阅响应
#[derive(Debug, Clone)]
pub struct SubscribeResponse {
    pub reason_codes: Vec<ReasonCode>,
}

/// 取消订阅响应
#[derive(Debug, Clone)]
pub struct UnsubscribeResponse {
    pub reason_codes: Vec<ReasonCode>,
}

/// 操作令牌 — 跟踪异步 MQTT 操作的完成
pub struct Token {
    /// 内部共享状态
    inner: Mutex<TokenInner>,
    /// 条件变量用于等待操作完成
    condvar: Condvar,
}

struct TokenInner {
    /// 令牌跟踪的请求类型
    token_type: TokenType,
    /// 返回码
    return_code: i32,
    /// MQTT v5 reason code
    reason_code: ReasonCode,
    /// 错误消息
    error_message: Option<String>,
    /// 消息 ID (来自服务器)
    message_id: Option<i32>,
    /// 关联的主题集合
    topics: Vec<String>,
    /// 操作是否已完成
    complete: bool,
    /// 服务器响应
    response: ServerResponse,
    /// 用户自定义上下文
    user_context: Option<Box<dyn std::any::Any + Send>>,
}

impl Token {
    /// 创建新令牌
    pub fn new(token_type: TokenType) -> Self {
        Token {
            inner: Mutex::new(TokenInner {
                token_type,
                return_code: 0,
                reason_code: ReasonCode::SUCCESS,
                error_message: None,
                message_id: None,
                topics: Vec::new(),
                complete: false,
                response: ServerResponse::None,
                user_context: None,
            }),
            condvar: Condvar::new(),
        }
    }

    /// 创建带主题的令牌
    pub fn new_with_topic(token_type: TokenType, topic: String) -> Self {
        let token = Self::new(token_type);
        {
            let mut inner = token.inner.lock().unwrap();
            inner.topics.push(topic);
        }
        token
    }

    /// 创建带多个主题的令牌
    pub fn new_with_topics(token_type: TokenType, topics: Vec<String>) -> Self {
        let token = Self::new(token_type);
        {
            let mut inner = token.inner.lock().unwrap();
            inner.topics = topics;
        }
        token
    }

    /// 获取令牌类型
    pub fn token_type(&self) -> TokenType {
        self.inner.lock().unwrap().token_type
    }

    /// 获取返回码
    pub fn return_code(&self) -> i32 {
        self.inner.lock().unwrap().return_code
    }

    /// 获取 reason code
    pub fn reason_code(&self) -> ReasonCode {
        self.inner.lock().unwrap().reason_code
    }

    /// 获取错误消息
    pub fn error_message(&self) -> Option<String> {
        self.inner.lock().unwrap().error_message.clone()
    }

    /// 获取消息 ID
    pub fn message_id(&self) -> Option<i32> {
        self.inner.lock().unwrap().message_id
    }

    /// 设置消息 ID
    pub fn set_message_id(&self, msg_id: i32) {
        self.inner.lock().unwrap().message_id = Some(msg_id);
    }

    /// 获取主题列表
    pub fn topics(&self) -> Vec<String> {
        self.inner.lock().unwrap().topics.clone()
    }

    /// 是否已完成
    pub fn is_complete(&self) -> bool {
        self.inner.lock().unwrap().complete
    }

    /// 操作是否成功
    pub fn is_success(&self) -> bool {
        let inner = self.inner.lock().unwrap();
        inner.return_code == 0 && !inner.reason_code.is_error()
    }

    /// 获取用户上下文 (返回 clone 以避免 lifetime 问题)
    pub fn user_context<T: 'static + Clone>(&self) -> Option<T> {
        let inner = self.inner.lock().unwrap();
        inner.user_context.as_ref().and_then(|ctx| {
            ctx.downcast_ref::<T>().cloned()
        })
    }

    /// 设置用户上下文
    pub fn set_user_context<T: 'static + Send>(&self, ctx: T) {
        self.inner.lock().unwrap().user_context = Some(Box::new(ctx));
    }

    /// 获取服务器响应
    pub fn response(&self) -> ServerResponse {
        self.inner.lock().unwrap().response.clone()
    }

    /// 获取连接响应
    pub fn connect_response(&self) -> Result<ConnectResponse> {
        self.wait()?;
        match self.response() {
            ServerResponse::Connect(rsp) => {
                if rsp.reason_code.is_error() {
                    Err(Error::ServerRefused(rsp.reason_code))
                } else {
                    Ok(rsp)
                }
            }
            _ => Err(Error::MissingResponse("CONNECT".into())),
        }
    }

    /// 获取订阅响应
    pub fn subscribe_response(&self) -> Result<SubscribeResponse> {
        self.wait()?;
        match self.response() {
            ServerResponse::Subscribe(rsp) => Ok(rsp),
            _ => Err(Error::MissingResponse("SUBSCRIBE".into())),
        }
    }

    /// 获取取消订阅响应
    pub fn unsubscribe_response(&self) -> Result<UnsubscribeResponse> {
        self.wait()?;
        match self.response() {
            ServerResponse::Unsubscribe(rsp) => Ok(rsp),
            _ => Err(Error::MissingResponse("UNSUBSCRIBE".into())),
        }
    }

    /// 在操作完成时标记成功
    pub fn mark_success(&self, response: ServerResponse) {
        let mut inner = self.inner.lock().unwrap();
        inner.return_code = 0;
        inner.reason_code = ReasonCode::SUCCESS;
        inner.complete = true;
        inner.response = response;
        self.condvar.notify_all();
    }

    /// 在操作完成时标记失败
    pub fn mark_failure(&self, return_code: i32, reason_code: ReasonCode, error_msg: String) {
        let mut inner = self.inner.lock().unwrap();
        inner.return_code = return_code;
        inner.reason_code = reason_code;
        inner.error_message = Some(error_msg);
        inner.complete = true;
        self.condvar.notify_all();
    }

    /// 标记操作完成（无响应）
    pub fn mark_complete(&self) {
        let mut inner = self.inner.lock().unwrap();
        inner.complete = true;
        self.condvar.notify_all();
    }

    /// 阻塞等待操作完成
    pub fn wait(&self) -> Result<()> {
        let mut inner = self.inner.lock().unwrap();
        while !inner.complete {
            inner = self.condvar.wait(inner).unwrap();
        }
        if inner.return_code != 0 || inner.reason_code.is_error() {
            Err(Error::Mqtt {
                return_code: inner.return_code,
                reason_code: inner.reason_code,
                message: inner.error_message.clone().unwrap_or_default(),
            })
        } else {
            Ok(())
        }
    }

    /// 带超时的等待
    pub fn wait_for(&self, timeout: Duration) -> Result<()> {
        let mut inner = self.inner.lock().unwrap();
        let result = self.condvar.wait_timeout_while(inner, timeout, |i| !i.complete).unwrap();
        inner = result.0;

        if !inner.complete {
            return Err(Error::Timeout);
        }

        if inner.return_code != 0 || inner.reason_code.is_error() {
            Err(Error::Mqtt {
                return_code: inner.return_code,
                reason_code: inner.reason_code,
                message: inner.error_message.clone().unwrap_or_default(),
            })
        } else {
            Ok(())
        }
    }

    /// 非阻塞检查是否完成
    pub fn try_wait(&self) -> bool {
        self.inner.lock().unwrap().complete
    }

    /// 重置令牌状态
    pub fn reset(&self) {
        let mut inner = self.inner.lock().unwrap();
        inner.return_code = 0;
        inner.reason_code = ReasonCode::SUCCESS;
        inner.error_message = None;
        inner.complete = false;
        inner.response = ServerResponse::None;
    }
}

/// 共享令牌指针
pub type TokenPtr = Arc<Token>;

/// 弱引用令牌指针
pub type WeakTokenPtr = Weak<Token>;

/// 投递令牌 — 用于跟踪 PUBLISH 操作的投递状态
pub type DeliveryToken = Token;
pub type DeliveryTokenPtr = TokenPtr;

/// 创建令牌的便捷函数
pub fn create_token(token_type: TokenType) -> TokenPtr {
    Arc::new(Token::new(token_type))
}

pub fn create_token_with_topic(token_type: TokenType, topic: String) -> TokenPtr {
    Arc::new(Token::new_with_topic(token_type, topic))
}

pub fn create_token_with_topics(token_type: TokenType, topics: Vec<String>) -> TokenPtr {
    Arc::new(Token::new_with_topics(token_type, topics))
}
