// paho-mqtt: Pure Rust port of Eclipse Paho MQTT C++ library
// 提供 MQTT v3.1.1 和 v5.0 协议的异步和同步客户端

pub mod types;
pub mod error;
pub mod reason_code;
pub mod properties;
pub mod message;
pub mod topic;
pub mod topic_matcher;
pub mod token;
pub mod callback;
pub mod options;
pub mod client;
pub mod persistence;
pub mod packet;
pub mod transport;

// 库版本信息
pub const PAHO_MQTTPP_VERSION: u32 = 0x01060000;
pub const PAHO_MQTTPP_VERSION_STR: &str = "Paho MQTT Rust (mqttpp) v1.6.0";
pub const PAHO_MQTTPP_COPYRIGHT: &str = "Copyright (c) 2013-2026 Frank Pagliughi";

// 重新导出常用类型
pub use types::*;
pub use error::{Error, Result};
pub use reason_code::ReasonCode;
pub use properties::{Property, Properties};
pub use message::{Message, MessageBuilder};
pub use topic::{Topic, TopicBuilder};
pub use token::{
    Token, TokenType, DeliveryToken, DeliveryTokenPtr,
    ConnectResponse, SubscribeResponse, UnsubscribeResponse,
    ServerResponse,
};
pub use callback::Callback;
pub use options::{
    ConnectOptions, ConnectOptionsBuilder,
    DisconnectOptions, DisconnectOptionsBuilder,
    WillOptions,
    SslOptions, SslOptionsBuilder,
    SubscribeOptions,
    CreateOptions, CreateOptionsBuilder,
    ResponseOptions,
};
pub use client::{
    AsyncClient, AsyncClientBuilder,
    Client, ClientBuilder,
    Event, EventType,
};
pub use persistence::{ClientPersistence, PersistenceType};
