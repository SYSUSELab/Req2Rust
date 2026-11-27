// bitsery - Binary serialization library, ported from C++ bitsery
// 核心模块: common types, error types, configuration

/// 字节序类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EndiannessType {
    LittleEndian,
    BigEndian,
}

/// 默认配置
pub trait ConfigTrait {
    /// 数据字节序
    const ENDIANNESS: EndiannessType;
    /// 是否检查适配器错误（如缓冲溢出）
    const CHECK_ADAPTER_ERRORS: bool;
    /// 是否检查数据错误（如无效枚举值）
    const CHECK_DATA_ERRORS: bool;
}

/// 默认配置：小端序，启用所有检查
pub struct DefaultConfig;

impl ConfigTrait for DefaultConfig {
    const ENDIANNESS: EndiannessType = EndiannessType::LittleEndian;
    const CHECK_ADAPTER_ERRORS: bool = true;
    const CHECK_DATA_ERRORS: bool = true;
}

/// 读取错误类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReaderError {
    NoError,
    /// 流适配器读取错误
    ReadingError,
    /// 数据溢出
    DataOverflow,
    /// 无效数据
    InvalidData,
    /// 无效指针
    InvalidPointer,
}

/// 指针所有权类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PointerOwnershipType {
    Owner,
    Observer,
}

/// 指针类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PointerType {
    Nullable,
    NotNull,
}
