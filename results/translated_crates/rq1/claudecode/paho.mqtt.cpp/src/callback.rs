// callback.rs - 异步事件回调接口
// 对应 C++ 文件: include/mqtt/callback.h

use std::sync::Arc;

use crate::message::MessagePtr;
use crate::token::DeliveryTokenPtr;

/// 用于接收异步事件通知的回调接口
/// 用户可以重写这些方法来处理各种 MQTT 事件
pub trait Callback: Send + Sync {
    /// 当客户端成功连接到服务器时调用
    fn connected(&self, _cause: &str) {}

    /// 当连接丢失时调用
    fn connection_lost(&self, _cause: &str) {}

    /// 当从服务器收到消息时调用
    fn message_arrived(&self, _msg: MessagePtr) {}

    /// 当消息投递完成(所有确认已收到)时调用
    fn delivery_complete(&self, _tok: DeliveryTokenPtr) {}
}

/// 共享回调指针
pub type CallbackPtr = Arc<dyn Callback>;
