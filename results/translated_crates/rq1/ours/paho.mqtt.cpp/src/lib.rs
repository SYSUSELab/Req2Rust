// Declare crate public interface, core traits (AsyncClient, Callback, ActionListener), shared type re-exports and module organization.

pub mod client;
pub mod sync_client;
pub mod token;
pub mod message;
pub mod options;
pub mod error;
pub mod topic;
pub mod properties;
pub mod types;
pub mod persistence;
pub mod threading;
pub mod ffi;

pub use client::Client;
pub use client::Event;
pub use sync_client::SyncClient;
pub use token::{Token, TokenInner, CommandType, TokenResponse};
pub use message::Message;
pub use options::{ConnectOptions, DisconnectOptions, CreateOptions, SubscribeOptions, ResponseOptions, SSLOptions, WillOptions};
pub use error::{Error, ReasonCode};
pub use topic::{Topic, TopicFilter};
pub use properties::{Properties, Property, PropertyCode};
pub use types::{BufferRef, StringCollection, to_milliseconds, to_milliseconds_count};
pub use persistence::Persistence;
pub use threading::ThreadQueue;

// Unit: ActionListener trait
// description: Trait for asynchronous operation success/failure listeners registered with tokens.
pub trait ActionListener: Send + Sync {
    fn on_success(&self, token: &Token);
    fn on_failure(&self, token: &Token);
}

// Response structures for various operations
#[derive(Debug, Clone)]
pub struct ConnectResponse {
    pub server_uri: String,
    pub mqtt_version: u32,
    pub session_present: bool,
    pub reason_code: ReasonCode,
    pub properties: Properties,
}

impl Default for ConnectResponse {
    fn default() -> Self {
        ConnectResponse {
            server_uri: String::new(),
            mqtt_version: 0,
            session_present: false,
            reason_code: ReasonCode::SUCCESS,
            properties: Properties::new(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct SubscribeResponse {
    pub reason_codes: Vec<ReasonCode>,
    pub properties: Properties,
}

impl Default for SubscribeResponse {
    fn default() -> Self {
        SubscribeResponse {
            reason_codes: Vec::new(),
            properties: Properties::new(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct UnsubscribeResponse {
    pub reason_codes: Vec<ReasonCode>,
    pub properties: Properties,
}

impl Default for UnsubscribeResponse {
    fn default() -> Self {
        UnsubscribeResponse {
            reason_codes: Vec::new(),
            properties: Properties::new(),
        }
    }
}

// Trait for async MQTT client interface
#[allow(unused_variables)]
pub trait AsyncClient: Send + Sync {
    fn connect(&self, opts: &ConnectOptions) -> Result<std::sync::Arc<Token>, Error>;
    fn disconnect(&self, opts: &DisconnectOptions) -> Result<std::sync::Arc<Token>, Error>;
    fn publish(&self, msg: Message) -> Result<std::sync::Arc<Token>, Error>;
    fn subscribe(&self, topic: &str, qos: u8, opts: Option<&SubscribeOptions>) -> Result<std::sync::Arc<Token>, Error>;
    fn unsubscribe(&self, topic: &str) -> Result<std::sync::Arc<Token>, Error>;
    fn set_callback(&self, cb: Box<dyn Callback>) -> Result<(), Error>;
    fn start_consuming(&self) -> Result<(), Error> { Ok(()) }
    fn stop_consuming(&self) {}
    fn try_consume_message(&self) -> Result<TryConsumeResult, Error> { Ok(TryConsumeResult::Empty) }
    fn consume_message(&self) -> Result<Option<Message>, Error> { Ok(None) }

    // Additional overloaded methods (default implementations return errors; implementors provide real logic)
    fn connect_default(&self) -> Result<std::sync::Arc<Token>, Error> {
        self.connect(&ConnectOptions::builder().build())
    }
    fn connect_with_listener(&self, opts: &ConnectOptions, user_context: *mut std::ffi::c_void, listener: Box<dyn ActionListener>) -> Result<std::sync::Arc<Token>, Error> {
        Err(Error::Mqtt { rc: -1, reason_code: ReasonCode::UNSPECIFIED_ERROR, msg: "not implemented".into() })
    }
    fn disconnect_with_listener(&self, opts: &DisconnectOptions, user_context: *mut std::ffi::c_void, listener: Box<dyn ActionListener>) -> Result<std::sync::Arc<Token>, Error> {
        Err(Error::Mqtt { rc: -1, reason_code: ReasonCode::UNSPECIFIED_ERROR, msg: "not implemented".into() })
    }
    fn publish_with_listener(&self, msg: Message, user_context: *mut std::ffi::c_void, listener: Box<dyn ActionListener>) -> Result<std::sync::Arc<Token>, Error> {
        Err(Error::Mqtt { rc: -1, reason_code: ReasonCode::UNSPECIFIED_ERROR, msg: "not implemented".into() })
    }
    fn subscribe_many(&self, topics: &[SubscribeRequest], opts: Option<&SubscribeOptions>) -> Result<std::sync::Arc<Token>, Error> {
        Err(Error::Mqtt { rc: -1, reason_code: ReasonCode::UNSPECIFIED_ERROR, msg: "not implemented".into() })
    }
    fn unsubscribe_many(&self, topics: &[String]) -> Result<std::sync::Arc<Token>, Error> {
        Err(Error::Mqtt { rc: -1, reason_code: ReasonCode::UNSPECIFIED_ERROR, msg: "not implemented".into() })
    }
}

// Subscribe request data structure
#[derive(Debug, Clone)]
pub struct SubscribeRequest {
    pub topic: String,
    pub qos: u8,
    pub subscribe_options: Option<crate::SubscribeOptions>,
}

// TryConsumeResult as required by event consumer
#[derive(Debug)]
pub enum TryConsumeResult {
    Message(Message),
    Disconnect,
    Empty,
}

// Callback trait for user callbacks
pub trait Callback: Send + Sync {
    fn connected(&self, cause: &str) {}
    fn connection_lost(&self, cause: &str) {}
    fn message_arrived(&self, msg: Message) {}
    fn delivery_complete(&self, token: &Token) {}
}
