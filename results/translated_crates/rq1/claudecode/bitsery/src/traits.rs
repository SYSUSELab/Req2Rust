// bitsery - 核心 trait 定义
// ContainerTraits: 容器特征（用于 container 方法）
// TextTraits: 文本特征（用于 text 方法）
// BufferAdapterTraits: 缓冲适配器特征

/// 容器特征 - 定义容器类型的序列化行为
pub trait ContainerTraits {
    /// 容器元素类型
    type Value;

    /// 容器是否可调整大小
    const IS_RESIZABLE: bool;
    /// 容器元素是否连续存储（可 memcpy）
    const IS_CONTIGUOUS: bool;

    /// 获取容器当前大小
    fn size(&self) -> usize;

    /// 调整容器大小（仅对 IS_RESIZABLE=true 的容器调用）
    fn resize(&mut self, new_size: usize);
}

/// 文本特征 - 定义文本类型（字符串）的序列化行为
pub trait TextTraits: ContainerTraits {
    /// 是否在末尾添加 NUL 字符
    const ADD_NUL: bool;

    /// 获取字符串长度（不含 NUL）
    fn length(&self) -> usize;
}

/// 缓冲适配器特征 - 定义容器如何作为缓冲使用
pub trait BufferAdapterTraits: ContainerTraits {
    /// 扩展缓冲大小（仅对可调整大小的缓冲调用）
    fn increase_buffer_size(&mut self, curr_size: usize, min_size: usize);
}

// =============================================================================
// 标准类型实现
// =============================================================================

// --- Vec<T> ---
impl<T> ContainerTraits for Vec<T> {
    type Value = T;
    const IS_RESIZABLE: bool = true;
    const IS_CONTIGUOUS: bool = true;

    fn size(&self) -> usize { self.len() }

    fn resize(&mut self, new_size: usize) {
        self.resize_with(new_size, || unsafe { std::mem::zeroed() });
    }
}

// --- String ---
impl ContainerTraits for String {
    type Value = u8;
    const IS_RESIZABLE: bool = true;
    const IS_CONTIGUOUS: bool = true;

    fn size(&self) -> usize { self.len() }

    fn resize(&mut self, new_size: usize) {
        let v = unsafe { self.as_mut_vec() };
        v.resize(new_size, 0u8);
    }
}

impl TextTraits for String {
    const ADD_NUL: bool = true;

    fn length(&self) -> usize { self.len() }
}

// --- &str (用于序列化，不可调整大小) ---
impl<'a> ContainerTraits for &'a str {
    type Value = u8;
    const IS_RESIZABLE: bool = false;
    const IS_CONTIGUOUS: bool = true;

    fn size(&self) -> usize { self.len() }

    fn resize(&mut self, _new_size: usize) {
        panic!("&str is not resizable");
    }
}

impl<'a> TextTraits for &'a str {
    const ADD_NUL: bool = false;

    fn length(&self) -> usize { self.len() }
}

// --- 固定大小数组 ---
impl<T, const N: usize> ContainerTraits for [T; N] {
    type Value = T;
    const IS_RESIZABLE: bool = false;
    const IS_CONTIGUOUS: bool = true;

    fn size(&self) -> usize { N }

    fn resize(&mut self, _new_size: usize) {
        panic!("fixed-size arrays are not resizable");
    }
}

// --- 切片引用 (序列化用) ---
impl<T> ContainerTraits for &[T] {
    type Value = T;
    const IS_RESIZABLE: bool = false;
    const IS_CONTIGUOUS: bool = true;

    fn size(&self) -> usize { (*self).len() }

    fn resize(&mut self, _new_size: usize) {
        panic!("slices are not resizable");
    }
}

impl<T> ContainerTraits for &mut [T] {
    type Value = T;
    const IS_RESIZABLE: bool = false;
    const IS_CONTIGUOUS: bool = true;

    fn size(&self) -> usize { (*self).len() }

    fn resize(&mut self, _new_size: usize) {
        panic!("mutable slices are not resizable");
    }
}

// --- BufferAdapter 实现 ---
impl BufferAdapterTraits for Vec<u8> {
    fn increase_buffer_size(&mut self, _curr_size: usize, min_size: usize) {
        let new_size = ((self.len() as f64 * 1.5) as usize + 128) & !63;
        let target = std::cmp::max(new_size, min_size);
        let target = std::cmp::max(target, self.capacity());
        self.resize(target, 0u8);
    }
}
