// message.rs - MQTT 消息
// 对应 C++ 文件: include/mqtt/message.h, src/message.cpp

use std::sync::Arc;

use crate::error::{Result, validate_qos};
use crate::properties::Properties;

/// MQTT 消息默认 QoS 值
pub const DFLT_QOS: i32 = 0;
/// MQTT 消息默认 retained 值
pub const DFLT_RETAINED: bool = false;

/// MQTT 消息 — 包含主题、负载和所有元数据
#[derive(Debug, Clone)]
pub struct Message {
    /// 消息主题
    topic: Arc<str>,
    /// 消息负载（二进制数据）
    payload: Arc<[u8]>,
    /// 服务质量等级 (0, 1, 2)
    qos: i32,
    /// 是否为重复消息
    duplicate: bool,
    /// 是否保留消息
    retained: bool,
    /// MQTT v5 属性
    properties: Properties,
}

impl Message {
    /// 创建带完整参数的消息
    pub fn new(
        topic: impl Into<String>,
        payload: Vec<u8>,
        qos: i32,
        retained: bool,
        properties: Properties,
    ) -> Result<Self> {
        validate_qos(qos)?;
        Ok(Message {
            topic: Arc::from(topic.into().as_str()),
            payload: Arc::from(payload),
            qos,
            duplicate: false,
            retained,
            properties,
        })
    }

    /// 创建简单消息（使用默认 QoS 和 retained）
    pub fn new_simple(topic: impl Into<String>, payload: Vec<u8>) -> Result<Self> {
        Self::new(topic, payload, DFLT_QOS, DFLT_RETAINED, Properties::new())
    }

    /// 创建带字符串负载的消息
    pub fn new_with_str(topic: impl Into<String>, payload: impl Into<String>, qos: i32, retained: bool) -> Result<Self> {
        Self::new(topic, payload.into().into_bytes(), qos, retained, Properties::new())
    }

    /// 获取主题
    pub fn topic(&self) -> &str {
        &self.topic
    }

    /// 获取主题引用 (Arc)
    pub fn topic_arc(&self) -> Arc<str> {
        Arc::clone(&self.topic)
    }

    /// 设置主题
    pub fn set_topic(&mut self, topic: impl Into<String>) {
        self.topic = Arc::from(topic.into().as_str());
    }

    /// 获取负载
    pub fn payload(&self) -> &[u8] {
        &self.payload
    }

    /// 获取负载（字符串形式）
    pub fn payload_str(&self) -> &str {
        std::str::from_utf8(&self.payload).unwrap_or("")
    }

    /// 获取负载的 Arc 引用
    pub fn payload_arc(&self) -> Arc<[u8]> {
        Arc::clone(&self.payload)
    }

    /// 设置负载
    pub fn set_payload(&mut self, payload: Vec<u8>) {
        self.payload = Arc::from(payload);
    }

    /// 清空负载
    pub fn clear_payload(&mut self) {
        self.payload = Arc::from([]);
    }

    /// 获取 QoS
    pub fn qos(&self) -> i32 {
        self.qos
    }

    /// 设置 QoS
    pub fn set_qos(&mut self, qos: i32) -> Result<()> {
        validate_qos(qos)?;
        self.qos = qos;
        Ok(())
    }

    /// 是否为重复消息
    pub fn is_duplicate(&self) -> bool {
        self.duplicate
    }

    /// 设置重复标志
    pub fn set_duplicate(&mut self, dup: bool) {
        self.duplicate = dup;
    }

    /// 是否为保留消息
    pub fn is_retained(&self) -> bool {
        self.retained
    }

    /// 设置保留标志
    pub fn set_retained(&mut self, retained: bool) {
        self.retained = retained;
    }

    /// 获取 MQTT v5 属性
    pub fn properties(&self) -> &Properties {
        &self.properties
    }

    /// 设置 MQTT v5 属性
    pub fn set_properties(&mut self, properties: Properties) {
        self.properties = properties;
    }
}

impl Default for Message {
    fn default() -> Self {
        Message {
            topic: Arc::from(""),
            payload: Arc::from([]),
            qos: DFLT_QOS,
            duplicate: false,
            retained: DFLT_RETAINED,
            properties: Properties::new(),
        }
    }
}

/// 共享消息指针类型
pub type MessagePtr = Arc<Message>;

/// 创建消息的便捷函数
pub fn make_message(topic: impl Into<String>, payload: Vec<u8>) -> Result<MessagePtr> {
    Ok(Arc::new(Message::new_simple(topic, payload)?))
}

pub fn make_message_full(
    topic: impl Into<String>,
    payload: Vec<u8>,
    qos: i32,
    retained: bool,
    properties: Properties,
) -> Result<MessagePtr> {
    Ok(Arc::new(Message::new(topic, payload, qos, retained, properties)?))
}

/// 消息构建器 (对应 C++ 的 message_ptr_builder)
#[derive(Debug, Default)]
pub struct MessageBuilder {
    topic: Option<String>,
    payload: Option<Vec<u8>>,
    qos: i32,
    retained: bool,
    properties: Properties,
}

impl MessageBuilder {
    pub fn new() -> Self {
        MessageBuilder {
            topic: None,
            payload: None,
            qos: DFLT_QOS,
            retained: DFLT_RETAINED,
            properties: Properties::new(),
        }
    }

    pub fn topic(mut self, topic: impl Into<String>) -> Self {
        self.topic = Some(topic.into());
        self
    }

    pub fn payload(mut self, payload: Vec<u8>) -> Self {
        self.payload = Some(payload);
        self
    }

    pub fn payload_str(mut self, payload: impl Into<String>) -> Self {
        self.payload = Some(payload.into().into_bytes());
        self
    }

    pub fn qos(mut self, qos: i32) -> Self {
        self.qos = qos;
        self
    }

    pub fn retained(mut self, retained: bool) -> Self {
        self.retained = retained;
        self
    }

    pub fn properties(mut self, properties: Properties) -> Self {
        self.properties = properties;
        self
    }

    pub fn finalize(self) -> Result<MessagePtr> {
        let msg = Message::new(
            self.topic.unwrap_or_default(),
            self.payload.unwrap_or_default(),
            self.qos,
            self.retained,
            self.properties,
        )?;
        Ok(Arc::new(msg))
    }
}
