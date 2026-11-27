// types.rs - 基础类型定义
// 对应 C++ 文件: include/mqtt/types.h

use std::sync::Arc;

/// MQTT 字节类型（8位无符号整数）
pub type Byte = u8;

/// MQTT 字符串类型
pub type MqttString = String;

/// MQTT 二进制数据类型
pub type Binary = Vec<u8>;

/// 共享字符串引用
pub type StringPtr = Arc<str>;

/// 共享二进制引用
pub type BinaryPtr = Arc<[u8]>;

/// 将 chrono duration 转换为秒数的辅助函数在 Rust 中通过 std::time::Duration 的 as_secs() 直接实现
/// 将布尔值转换为整数
#[inline]
pub fn to_int(b: bool) -> i32 {
    if b { 1 } else { 0 }
}

/// 将整数转换为布尔值
#[inline]
pub fn to_bool(n: i32) -> bool {
    n != 0
}

/// 将可选的 C 字符串指针转换为 String
#[inline]
pub fn to_string(cstr: Option<&str>) -> String {
    cstr.unwrap_or("").to_string()
}

/// 将 chrono 时长转换为秒数
#[inline]
pub fn to_seconds_count(dur: std::time::Duration) -> i64 {
    dur.as_secs() as i64
}

/// 将 chrono 时长转换为毫秒数
#[inline]
pub fn to_milliseconds_count(dur: std::time::Duration) -> i64 {
    dur.as_millis() as i64
}
