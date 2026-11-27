use std::sync::{Arc, Condvar, Mutex, Weak};
use std::os::raw::c_void;
use std::time::Duration;

use crate::ReasonCode;

/// Enum for operation type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommandType {
    Connect,
    Disconnect,
    Publish,
    Subscribe,
    Unsubscribe,
}

/// Owns a raw pointer to OperationContext and frees it on drop.
struct OwnedOperationContext {
    ptr: *mut OperationContext,
}

impl OwnedOperationContext {
    fn new(ptr: *mut OperationContext) -> Self {
        OwnedOperationContext { ptr }
    }

    fn as_ptr(&self) -> *mut c_void {
        self.ptr as *mut c_void
    }

    /// Returns a reference to the underlying OperationContext.
    /// This is safe because the owner (Token) guarantees the pointer is valid.
    fn as_ref(&self) -> Option<&OperationContext> {
        if self.ptr.is_null() {
            None
        } else {
            // SAFETY: The pointer is known to be valid and the owning token holds the lock.
            unsafe { Some(&*self.ptr) }
        }
    }

    fn into_raw(self) -> *mut OperationContext {
        let ptr = self.ptr;
        std::mem::forget(self);
        ptr
    }
}

impl Drop for OwnedOperationContext {
    fn drop(&mut self) {
        if !self.ptr.is_null() {
            // SAFETY: The pointer was created via Box::into_raw and is still valid.
            unsafe { drop(Box::from_raw(self.ptr)); }
            self.ptr = std::ptr::null_mut();
        }
    }
}

/// Enum representing the response data for an asynchronous operation.
#[derive(Debug, Clone)]
pub enum TokenResponse {
    Connect(crate::ConnectResponse),
    Subscribe(crate::SubscribeResponse),
    Unsubscribe(crate::UnsubscribeResponse),
    Publish,
    Disconnect,
}

/// Context passed to C as responseOptions.context pointer.
pub(crate) struct OperationContext {
    pub token: Arc<Token>,
    pub client_state: Weak<Mutex<crate::client::ClientState>>,
    pub listener: Option<Box<dyn crate::ActionListener>>,
    pub user_context: *mut c_void,
}

/// Internal state of an asynchronous operation token.
pub struct TokenInner {
    pub completed: bool,
    pub result: Option<Result<TokenResponse, crate::Error>>,
    pub reason_code: u32,
    pub message_id: i32,
    pub expected_count: u32,
    pub cmd: CommandType,
    pub listener: Option<Box<dyn crate::ActionListener>>,
    pub user_context: *mut c_void,
    owned_op_ctx: Option<OwnedOperationContext>,
    pub message: Option<crate::Message>,
}

pub struct Token {
    pub inner: Mutex<TokenInner>,
    pub condvar: Condvar,
}

unsafe impl Send for Token {}
unsafe impl Sync for Token {}

impl Token {
    pub fn new(
        message_id: i32,
        expected_count: u32,
        cmd: CommandType,
        client_state: Weak<Mutex<crate::client::ClientState>>,
        listener: Option<Box<dyn crate::ActionListener>>,
        user_context: *mut c_void,
    ) -> (Arc<Token>, *mut c_void) {
        let token = Arc::new(Token {
            inner: Mutex::new(TokenInner {
                completed: false,
                result: None,
                reason_code: 0,
                message_id,
                expected_count,
                cmd,
                listener,
                user_context,
                owned_op_ctx: None,
                message: None,
            }),
            condvar: Condvar::new(),
        });
        let ctx = Box::new(OperationContext {
            token: Arc::clone(&token),
            client_state,
            listener: None,
            user_context,
        });
        let ctx_ptr = Box::into_raw(ctx);
        let owned = OwnedOperationContext::new(ctx_ptr);
        let c_ptr = owned.as_ptr();
        token.inner.lock().unwrap().owned_op_ctx = Some(owned);
        (token, c_ptr)
    }

    pub fn on_success(&self, response: TokenResponse, reason_code: u32) {
        let mut inner = self.inner.lock().unwrap();
        inner.reason_code = reason_code;
        inner.result = Some(Ok(response));
        inner.completed = true;
        let listener = inner.listener.take();
        drop(inner);
        if let Some(l) = listener {
            l.on_success(self);
        }
        self.condvar.notify_all();
        self.remove_self_from_client();
    }

    pub fn on_failure(&self, rc: i32, reason_code: ReasonCode, err_msg: String) {
        let mut inner = self.inner.lock().unwrap();
        inner.reason_code = 0;
        inner.result = Some(Err(crate::Error::Mqtt {
            rc,
            reason_code,
            msg: err_msg,
        }));
        inner.completed = true;
        let listener = inner.listener.take();
        drop(inner);
        if let Some(l) = listener {
            l.on_failure(self);
        }
        self.condvar.notify_all();
        self.remove_self_from_client();
    }

    fn remove_self_from_client(&self) {
        let inner = self.inner.lock().unwrap();
        if let Some(ref owned) = inner.owned_op_ctx {
            if let Some(ctx) = owned.as_ref() {
                if let Some(state_arc) = ctx.client_state.upgrade() {
                    let mut state = state_arc.lock().unwrap();
                    state.remove_token(self);
                }
            }
        }
    }

    pub fn wait(&self) -> Result<(), crate::Error> {
        let guard = self.inner.lock().unwrap();
        let guard = self.condvar.wait_while(guard, |inner| !inner.completed).unwrap();
        match &guard.result {
            Some(Err(e)) => Err(e.clone()),
            _ => Ok(()),
        }
    }

    pub fn wait_for(&self, dur: Duration) -> Option<Result<TokenResponse, crate::Error>> {
        let guard = self.inner.lock().unwrap();
        let (guard, _timeout) = self.condvar.wait_timeout_while(guard, dur, |inner| !inner.completed).unwrap();
        if !guard.completed {
            return None;
        }
        guard.result.clone()
    }

    pub fn get_response(&self) -> Option<Result<TokenResponse, crate::Error>> {
        let mut inner = self.inner.lock().unwrap();
        inner.result.take()
    }

    pub fn get_message_id(&self) -> i32 {
        self.inner.lock().unwrap().message_id
    }

    pub fn set_message_id(&self, msgid: i32) {
        self.inner.lock().unwrap().message_id = msgid;
    }

    pub fn get_message(&self) -> Option<crate::Message> {
        self.inner.lock().unwrap().message.clone()
    }

    pub fn get_user_context(&self) -> *mut c_void {
        self.inner.lock().unwrap().user_context
    }

    pub fn reset(&self) {
        let mut inner = self.inner.lock().unwrap();
        inner.completed = false;
        inner.result = None;
        inner.reason_code = 0;
    }

    /// Consumes the owned operation context if present, releasing the memory.
    pub fn consume_op_context(&self) {
        let mut inner = self.inner.lock().unwrap();
        inner.owned_op_ctx.take();
    }
}
