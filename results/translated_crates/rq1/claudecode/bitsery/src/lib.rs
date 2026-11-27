// bitsery - Binary Serialization Library
// 从 C++ bitsery (v5.2.5) 移植到 Rust
// 提供快速、灵活的二进制序列化/反序列化功能
//
// 核心用法：
//   1. 为你的类型实现 BitserySerializable trait
//   2. 使用 Serializer 序列化，Deserializer 反序列化
//   3. 使用 quick_serialization / quick_deserialization 快速操作
//
// 示例：
//   struct Point { x: f32, y: f32 }
//   impl BitserySerializable for Point {
//     fn serialize<S: SerializerApi + ?Sized>(&mut self, s: &mut S) {
//       s.value4b(&mut self.x);
//       s.value4b(&mut self.y);
//     }
//   }
//
//   let mut buf = OutputBufferAdapter::new();
//   let bytes = quick_serialization(buf, &point);

// 核心模块
pub mod common;
pub mod details;
pub mod traits;
pub mod api;
pub mod adapter;
pub mod serializer;
pub mod deserializer;

// 扩展模块
pub mod ext;

// 重新导出核心类型
pub use common::*;
pub use api::{
    SerializerApi, BitserySerializable, Extension,
    Fundamental, SizedValue,
};
pub use adapter::{
    OutputBufferAdapter, InputBufferAdapter, MeasureSize,
    DefaultOutputAdapter, DefaultInputAdapter, DefaultMeasureSize,
};
pub use serializer::{Serializer, quick_serialization, quick_serialization_with_context};
pub use deserializer::{Deserializer, quick_deserialization, quick_deserialization_with_context};
pub use traits::{ContainerTraits, TextTraits, BufferAdapterTraits};

// 版本信息
pub const VERSION_MAJOR: u32 = 5;
pub const VERSION_MINOR: u32 = 2;
pub const VERSION_PATCH: u32 = 5;

/// bitsery 版本字符串
pub const VERSION: &str = "5.2.5";

// =============================================================================
// 内置类型的序列化实现
// =============================================================================

// 基本类型的序列化（通过 0 大小的 "未定义类型" 标记）
#[allow(dead_code)]
struct DummyType;

impl BitserySerializable for DummyType {
    fn serialize<S: SerializerApi + ?Sized>(&mut self, _s: &mut S) {}
}

// 可选：提供常见的快速辅助

/// 使用默认输出适配器序列化一个值，返回字节缓冲
pub fn serialize_to_bytes<T: BitserySerializable>(value: &mut T) -> Vec<u8> {
    let adapter = DefaultOutputAdapter::new();
    let mut ser = Serializer::new(adapter);
    ser.object(value);
    ser.flush();
    let count = ser.written_bytes_count();
    let adapter = ser.into_adapter();
    let mut buf = adapter.into_buffer();
    buf.truncate(count);
    buf
}

/// 从字节切片反序列化一个值
pub fn deserialize_from_bytes<T: BitserySerializable>(bytes: &[u8]) -> Result<T, common::ReaderError> {
    use crate::adapter::ReadAdapter;
    let adapter = DefaultInputAdapter::new(bytes);
    let mut des = Deserializer::new(adapter);
    let mut value: T = unsafe { std::mem::zeroed() };
    des.object(&mut value);
    let err = des.adapter().error();
    if err == common::ReaderError::NoError && des.adapter().is_completed_successfully() {
        Ok(value)
    } else {
        Err(err)
    }
}
