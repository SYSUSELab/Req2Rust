pub use crate::*;

// 定义端序类型、默认配置常量和全局错误类型；提供编译期端序检测和字节交换工具函数。


// unit_id: unit.rust.config.endianness_type
// description: 定义字节序枚举，包含 LittleEndian 和 BigEndian 两个变体，用于配置序列化/反序列化的字节序。
// requirements_refs: requirements://bitsery/files/include_bitsery_common_h, requirements://bitsery/files/include_bitsery_details_adapter_common_h
// BEGIN GENERATED BODY unit.rust.config.endianness_type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EndiannessType {
    LittleEndian,
    BigEndian,
}
// END GENERATED BODY unit.rust.config.endianness_type

// unit_id: unit.rust.config.endianness_trait
// description: 定义 Endianness trait，提供 should_swap 和 swap_bytes 方法的接口，用于类型实现字节序判断和字节交换。
// requirements_refs: requirements://bitsery/files/include_bitsery_common_h, requirements://bitsery/files/include_bitsery_details_adapter_common_h
// BEGIN GENERATED BODY unit.rust.config.endianness_trait
pub trait Endianness {
    fn should_swap(endian: EndiannessType) -> bool;
    fn swap_bytes(self) -> Self;
}
// END GENERATED BODY unit.rust.config.endianness_trait

// unit_id: unit.rust.config.default_config
// description: 定义默认配置结构体，包含端序和错误检查标志字段，并提供 new() 构造函数设置默认值（小端序，所有错误检查开启）。
// requirements_refs: requirements://bitsery/files/include_bitsery_common_h, requirements://bitsery/files/include_bitsery_details_adapter_common_h
// BEGIN GENERATED BODY unit.rust.config.default_config
pub struct DefaultConfig {
    pub endianness: EndiannessType,
    pub check_adapter_errors: bool,
    pub check_data_errors: bool,
}

impl DefaultConfig {
    pub fn new() -> Self {
        DefaultConfig {
            endianness: EndiannessType::LittleEndian,
            check_adapter_errors: true,
            check_data_errors: true,
        }
    }
}
// END GENERATED BODY unit.rust.config.default_config

// unit_id: unit.rust.config.swap
// description: 实现字节交换核心逻辑：should_swap 在编译期检测系统端序并比较配置端序，当需要交换时返回 true；swap_bytes 泛型函数利用 Endianness trait 执行实际字节交换；为基本整数类型提供 Endianness 的 blanket 实现，使用 to_le/to_be 等内在方法。
// requirements_refs: requirements://bitsery/files/include_bitsery_common_h, requirements://bitsery/files/include_bitsery_details_adapter_common_h
// BEGIN GENERATED BODY unit.rust.config.swap
pub const fn should_swap(endian: EndiannessType, size: usize) -> bool {
    if size <= 1 {
        return false;
    }
    let system_little = cfg!(target_endian = "little");
    match (endian, system_little) {
        (EndiannessType::LittleEndian, false) => true,
        (EndiannessType::BigEndian, true) => true,
        _ => false,
    }
}

pub fn swap_bytes<T: Endianness>(val: T) -> T {
    val.swap_bytes()
}

macro_rules! impl_endianness_int {
    ($t:ty) => {
        impl Endianness for $t {
            fn should_swap(endian: EndiannessType) -> bool {
                should_swap(endian, std::mem::size_of::<$t>())
            }
            fn swap_bytes(self) -> Self {
                self.swap_bytes()
            }
        }
    };
}

impl_endianness_int!(i16);
impl_endianness_int!(u16);
impl_endianness_int!(i32);
impl_endianness_int!(u32);
impl_endianness_int!(i64);
impl_endianness_int!(u64);

impl Endianness for i8 {
    fn should_swap(_endian: EndiannessType) -> bool {
        false
    }
    fn swap_bytes(self) -> Self {
        self
    }
}

impl Endianness for u8 {
    fn should_swap(_endian: EndiannessType) -> bool {
        false
    }
    fn swap_bytes(self) -> Self {
        self
    }
}

impl Endianness for f32 {
    fn should_swap(endian: EndiannessType) -> bool {
        should_swap(endian, std::mem::size_of::<f32>())
    }
    fn swap_bytes(self) -> Self {
        f32::from_bits(self.to_bits().swap_bytes())
    }
}

impl Endianness for f64 {
    fn should_swap(endian: EndiannessType) -> bool {
        should_swap(endian, std::mem::size_of::<f64>())
    }
    fn swap_bytes(self) -> Self {
        f64::from_bits(self.to_bits().swap_bytes())
    }
}
// END GENERATED BODY unit.rust.config.swap

// unit_id: unit.rust.config.error
// description: 重新导出全局错误类型 ReaderError，使其通过 config 模块可见，满足全局错误类型对外暴露的要求。
// BEGIN GENERATED BODY unit.rust.config.error
/// 全局反序列化错误枚举。
///
/// 由适配器在读取过程中设置，包含以下变体：
/// - `NoError`: 无错误。
/// - `ReadingError`: 读取失败。
/// - `DataOverflow`: 数据溢出。
/// - `InvalidData`: 无效数据。
/// - `InvalidPointer`: 无效指针。
pub use crate::adapter::ReaderError;
// END GENERATED BODY unit.rust.config.error

pub trait HasEndianness {
    fn endianness(&self) -> EndiannessType;
}
