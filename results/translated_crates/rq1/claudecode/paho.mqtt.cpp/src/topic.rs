// topic.rs - MQTT 话题
// 对应 C++ 文件: include/mqtt/topic.h, src/topic.cpp

use std::sync::Arc;

use crate::client::AsyncClient;
use crate::error::Result;
use crate::message::MessagePtr;
use crate::token::DeliveryTokenPtr;

/// MQTT 话题 — 将主题字符串和客户端绑定，提供便捷的发布/订阅方法
#[derive(Clone)]
pub struct Topic {
    /// 主题字符串
    name: Arc<str>,
    /// 关联的异步客户端
    client: Arc<AsyncClient>,
}

impl Topic {
    /// 创建新话题
    pub fn new(name: impl Into<String>, client: Arc<AsyncClient>) -> Self {
        Topic {
            name: Arc::from(name.into().as_str()),
            client,
        }
    }

    /// 获取话题名称
    pub fn name(&self) -> &str {
        &self.name
    }

    /// 获取话题名称 (Arc)
    pub fn name_arc(&self) -> Arc<str> {
        Arc::clone(&self.name)
    }

    /// 发布消息到该话题
    pub fn publish(&self, payload: Vec<u8>, qos: i32, retained: bool) -> Result<DeliveryTokenPtr> {
        self.client.publish_binary(self.name.to_string(), payload, qos, retained, None)
    }

    /// 发布消息（使用 Message 对象）
    pub fn publish_message(&self, msg: MessagePtr) -> Result<DeliveryTokenPtr> {
        self.client.publish_message(msg)
    }

    /// 订阅该话题
    pub fn subscribe(&self, qos: i32) -> Result<crate::token::TokenPtr> {
        self.client.subscribe(self.name.to_string(), qos, None)
    }

    /// 取消订阅该话题
    pub fn unsubscribe(&self) -> Result<crate::token::TokenPtr> {
        self.client.unsubscribe_one(self.name.to_string(), None)
    }

    /// 获取关联的客户端
    pub fn client(&self) -> &Arc<AsyncClient> {
        &self.client
    }

    /// 转换为字符串
    pub fn to_string(&self) -> String {
        self.name.to_string()
    }
}

/// 话题构建器 (对应 C++ 的 topic_builder)
pub struct TopicBuilder {
    name: Option<String>,
    client: Option<Arc<AsyncClient>>,
}

impl TopicBuilder {
    pub fn new() -> Self {
        TopicBuilder {
            name: None,
            client: None,
        }
    }

    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    pub fn client(mut self, client: Arc<AsyncClient>) -> Self {
        self.client = Some(client);
        self
    }

    pub fn finalize(self) -> Result<Topic> {
        let name = self.name.ok_or_else(|| {
            crate::error::Error::InvalidArgument("Topic name is required".into())
        })?;
        let client = self.client.ok_or_else(|| {
            crate::error::Error::InvalidArgument("Client is required".into())
        })?;
        Ok(Topic::new(name, client))
    }
}

impl Default for TopicBuilder {
    fn default() -> Self {
        Self::new()
    }
}
