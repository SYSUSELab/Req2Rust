// 实现消息模型，包括主题、负载（不可变共享）、QoS、保留标志和 MQTT5 属性。

use std::sync::Arc;
use crate::ffi::{MQTTAsync_message, MQTTProperties};

// unit_id: unit.rust.message.message_struct
// description: 定义 MQTT 消息的 Rust 数据结构，包含所有核心字段，支持 Debug 和 Clone 通过 derive 实现。
// requirements_refs: requirements://paho.mqtt.cpp/files/src_message_cpp, requirements://paho.mqtt.cpp/files/include_mqtt_message_h, requirements://paho.mqtt.cpp/files/include_mqtt_buffer_ref_h
// BEGIN GENERATED BODY unit.rust.message.message_struct
#[derive(Debug, Clone)]
pub struct Message {
    pub topic: Arc<str>,
    pub payload: Arc<Vec<u8>>,
    pub qos: u8,
    pub retained: bool,
    pub properties: crate::Properties,
}
// END GENERATED BODY unit.rust.message.message_struct

// unit_id: unit.rust.message.message_impl
// description: 实现 Message 的构造函数 new（含 QoS 校验失败返回错误）、setter 方法、getter 方法以及从 C 消息结构构建。
// requirements_refs: requirements://paho.mqtt.cpp/files/src_message_cpp, requirements://paho.mqtt.cpp/files/include_mqtt_message_h, requirements://paho.mqtt.cpp/files/include_mqtt_buffer_ref_h
// BEGIN GENERATED BODY unit.rust.message.message_impl
impl Message {
    pub fn new(topic: &str, payload: &[u8], qos: u8, retained: bool, props: Option<crate::Properties>) -> Result<Self, crate::Error> {
        if qos > 2 {
            return Err(crate::Error::Mqtt {
                rc: -3,
                reason_code: crate::ReasonCode::QOS_NOT_SUPPORTED,
                msg: "Invalid QoS".to_string(),
            });
        }
        let payload_arc = Arc::new(payload.to_vec());
        Ok(Message {
            topic: Arc::from(topic),
            payload: payload_arc,
            qos,
            retained,
            properties: props.unwrap_or_else(|| crate::Properties::new()),
        })
    }

    /// Construct a message from a topic string and a C MQTTAsync_message struct.
    /// Copies the payload from the raw pointer and reads QoS, retained, and properties.
    pub fn from_c_message(topic: &str, cmsg: &MQTTAsync_message) -> Self {
        let payload_slice = if cmsg.payloadlen > 0 && !cmsg.payload.is_null() {
            unsafe { std::slice::from_raw_parts(cmsg.payload as *const u8, cmsg.payloadlen as usize) }
        } else {
            &[]
        };
        let payload_arc = Arc::new(payload_slice.to_vec());
        let props = crate::Properties::from_c_struct(&cmsg.properties as *const MQTTProperties);
        Message {
            topic: Arc::from(topic),
            payload: payload_arc,
            qos: cmsg.qos as u8,
            retained: cmsg.retained != 0,
            properties: props,
        }
    }

    pub fn set_payload(&mut self, payload: Vec<u8>) {
        self.payload = Arc::new(payload);
    }

    /// Set the topic for this message.
    pub fn set_topic(&mut self, topic: impl Into<Arc<str>>) {
        self.topic = topic.into();
    }

    /// Set the QoS for this message. Must be 0, 1, or 2; returns an error if invalid.
    pub fn set_qos(&mut self, qos: u8) -> Result<(), crate::Error> {
        if qos > 2 {
            return Err(crate::Error::Mqtt {
                rc: -1,
                reason_code: crate::ReasonCode::QOS_NOT_SUPPORTED,
                msg: String::from("Bad QoS"),
            });
        }
        self.qos = qos;
        Ok(())
    }

    /// Set the retained flag.
    pub fn set_retained(&mut self, retained: bool) {
        self.retained = retained;
    }

    pub fn topic(&self) -> &str {
        &self.topic
    }

    pub fn payload(&self) -> &[u8] {
        &self.payload[..]
    }

    pub fn qos(&self) -> u8 {
        self.qos
    }

    pub fn retained(&self) -> bool {
        self.retained
    }

    pub fn properties(&self) -> &crate::Properties {
        &self.properties
    }
}
// END GENERATED BODY unit.rust.message.message_impl
