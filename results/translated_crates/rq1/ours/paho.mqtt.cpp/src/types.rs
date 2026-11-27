// 提供基础类型和工具：BufferRef (不可变共享缓冲区), StringCollection, 时间转换函数。

use std::sync::Arc;
use std::time::Duration;


// unit_id: unit.rust.types.buffer_ref
// description: 实现不可变共享缓冲区 BufferRef<T>，封装 Arc<Vec<T>> 提供共享所有权和线程安全访问。通过 Arc 的引用计数实现复制共享，避免数据拷贝。提供数据访问 data()、大小 size()、判空 empty()，并支持从 Vec<T> 和 Arc<Vec<T>> 构造。默认构造为空缓冲区（空 Vec），无 null 状态，确保 data() 总是返回有效切片。
// requirements_refs: requirements://paho.mqtt.cpp/files/include_mqtt_buffer_ref_h, requirements://paho.mqtt.cpp/files/include_mqtt_buffer_view_h
// BEGIN GENERATED BODY unit.rust.types.buffer_ref
#[derive(Debug)]
pub struct BufferRef<T> {
    data: std::sync::Arc<Vec<T>>,
}

impl<T> BufferRef<T> {
    pub fn new_from_vec(vec: Vec<T>) -> Self {
        BufferRef {
            data: std::sync::Arc::new(vec),
        }
    }

    pub fn from_arc(arc: std::sync::Arc<Vec<T>>) -> Self {
        BufferRef { data: arc }
    }

    pub fn data(&self) -> &[T] {
        &self.data[..]
    }

    pub fn size(&self) -> usize {
        self.data.len()
    }

    pub fn empty(&self) -> bool {
        self.data.is_empty()
    }
}

impl<T> Clone for BufferRef<T> {
    fn clone(&self) -> Self {
        BufferRef {
            data: self.data.clone(),
        }
    }
}

impl<T> Default for BufferRef<T> {
    fn default() -> Self {
        BufferRef {
            data: std::sync::Arc::new(Vec::new()),
        }
    }
}
// END GENERATED BODY unit.rust.types.buffer_ref

// unit_id: unit.rust.types.string_collection
// description: 实现字符串集合 StringCollection，内部维护 CString 向量和对应的 C 字符串指针数组。提供 push 方法添加 String，并自动同步 C 指针数组；提供 c_arr 方法返回 C 数组指针以供 FFI 调用。返回的指针在下次修改前有效。注意：push 会重建内部 C 指针数组，因此之前通过 c_arr 获取的指针可能失效。
// requirements_refs: requirements://paho.mqtt.cpp/files/include_mqtt_string_collection_h, requirements://paho.mqtt.cpp/files/src_string_collection_cpp
// BEGIN GENERATED BODY unit.rust.types.string_collection
pub struct StringCollection {
    strings: Vec<std::ffi::CString>,
    c_arr: Vec<*const std::os::raw::c_char>,
}

impl StringCollection {
    /// Creates a new empty `StringCollection`.
    pub fn new() -> Self {
        StringCollection {
            strings: Vec::new(),
            c_arr: Vec::new(),
        }
    }

    /// Adds a string to the collection.
    ///
    /// The provided `String` is converted into a `CString`. Note that this method
    /// will panic if the string contains internal null bytes, as MQTT strings are
    /// not expected to contain them.
    ///
    /// After pushing, the internal C array is updated. Any previously obtained
    /// pointer from `c_arr()` becomes invalid.
    pub fn push(&mut self, s: String) {
        let c_string = std::ffi::CString::new(s)
            .expect("MQTT strings must not contain internal null bytes");
        self.strings.push(c_string);
        self.update_c_arr();
    }

    /// Returns a pointer to the internal C array of string pointers.
    ///
    /// The returned pointer is valid only as long as the `StringCollection` is not
    /// modified. Any call to `push` or other mutating methods may invalidate it.
    pub fn c_arr(&self) -> *const *const std::os::raw::c_char {
        self.c_arr.as_ptr()
    }

    /// Rebuilds the internal C array from the stored strings.
    fn update_c_arr(&mut self) {
        self.c_arr.clear();
        for s in &self.strings {
            self.c_arr.push(s.as_ptr());
        }
    }
}

impl Drop for StringCollection {
    fn drop(&mut self) {
        // The default drop behavior is sufficient; nothing extra needed.
    }
}
// END GENERATED BODY unit.rust.types.string_collection

// unit_id: unit.rust.types.to_milliseconds
// description: 将 i64 毫秒计数原样返回，保留与 C++ 兼容的 signed 语义。C++ 版本对于毫秒精度输入不做截断；Rust 中 to_milliseconds 为 identity。
// requirements_refs: requirements://paho.mqtt.cpp/files/include_mqtt_types_h
// BEGIN GENERATED BODY unit.rust.types.to_milliseconds
pub fn to_milliseconds(d: std::time::Duration) -> i64 {
    d.as_millis().min(i64::MAX as u128) as i64
}
// END GENERATED BODY unit.rust.types.to_milliseconds

/// 将 std::time::Duration 转换为毫秒计数（饱和到 i64::MAX）
pub fn to_milliseconds_count(d: std::time::Duration) -> i64 {
    to_milliseconds(d)
}
