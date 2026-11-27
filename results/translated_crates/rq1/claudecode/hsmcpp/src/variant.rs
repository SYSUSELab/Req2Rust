// variant.rs - Variant 类型安全联合体（对应 variant.hpp/variant.cpp）
// 提供类似 C++ std::variant 的类型安全容器，支持多种类型和类型转换

use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::collections::LinkedList;
use std::fmt;
use std::hash::{Hash, Hasher};

/// 字节数组类型别名
pub type ByteArray = Vec<u8>;

/// Variant 向量类型别名
pub type VariantVector = Vec<Variant>;

/// Variant 链表类型别名（对应 C++ std::list）
pub type VariantList = LinkedList<Variant>;

/// Variant 映射类型别名（对应 C++ std::map）
pub type VariantMap = BTreeMap<VariantKey, Variant>;

/// Variant 键值对类型别名
pub type VariantPair = (Variant, Variant);

// ============================================================================
// VariantKey — 可哈希/可排序的 Variant 包装器，用于 BTreeMap/HashMap 键
// ============================================================================

/// Variant 的排序键包装器，用于 BTreeMap。
/// 注意：比较遵循与 C++ Variant 相同的语义。
#[derive(Debug, Clone)]
pub struct VariantKey(pub Variant);

impl PartialEq for VariantKey {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}

impl Eq for VariantKey {}

impl PartialOrd for VariantKey {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for VariantKey {
    fn cmp(&self, other: &Self) -> Ordering {
        variant_compare(&self.0, &other.0)
    }
}

impl Hash for VariantKey {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.type_discriminant().hash(state);
        match &self.0 {
            Variant::Unknown => {}
            Variant::I8(v) => v.hash(state),
            Variant::I16(v) => v.hash(state),
            Variant::I32(v) => v.hash(state),
            Variant::I64(v) => v.hash(state),
            Variant::U8(v) => v.hash(state),
            Variant::U16(v) => v.hash(state),
            Variant::U32(v) => v.hash(state),
            Variant::U64(v) => v.hash(state),
            Variant::F64(v) => v.to_bits().hash(state),
            Variant::Bool(v) => v.hash(state),
            Variant::String(s) => s.hash(state),
            Variant::ByteArray(b) => b.hash(state),
            Variant::Vector(v) => {
                for item in v {
                    VariantKey(item.clone()).hash(state);
                }
            }
            Variant::List(l) => {
                for item in l {
                    VariantKey(item.clone()).hash(state);
                }
            }
            Variant::Map(_) => {
                // 映射不参与哈希（与 BTreeMap 一致，它需要 Ord 且不可哈希）
            }
            Variant::Pair(p) => {
                VariantKey(p.0.clone()).hash(state);
                VariantKey(p.1.clone()).hash(state);
            }
            Variant::Custom(_) => {
                // 自定义类型不参与哈希
            }
        }
    }
}

// ============================================================================
// Variant 枚举
// ============================================================================

/// Variant 类表示一个类型安全的联合体。
/// 它是 C++ 版本 Variant 的 Rust 移植，预 C++17 std::variant 替代品。
///
/// Variant 是一个通用容器，可以保存各种类型的数据（类似 union）。
/// Variant 对象一次只保存一个类型的单个值，或者为空（Unknown）。
#[derive(Debug)]
pub enum Variant {
    /// 空对象
    Unknown,

    /// 1 字节有符号整数
    I8(i8),
    /// 2 字节有符号整数
    I16(i16),
    /// 4 字节有符号整数
    I32(i32),
    /// 8 字节有符号整数
    I64(i64),

    /// 1 字节无符号整数
    U8(u8),
    /// 2 字节无符号整数
    U16(u16),
    /// 4 字节无符号整数
    U32(u32),
    /// 8 字节无符号整数
    U64(u64),

    /// 双精度浮点数
    F64(f64),
    /// 布尔值
    Bool(bool),

    /// 字符串
    String(String),
    /// 字节数组
    ByteArray(ByteArray),

    /// Variant 向量
    Vector(VariantVector),
    /// Variant 链表
    List(VariantList),

    /// Variant 映射
    Map(VariantMap),
    /// Variant 键值对
    Pair(Box<VariantPair>),

    /// 自定义类型（通过 trait object 存储）
    Custom(Box<dyn std::any::Any + Send + Sync>),
}

// ============================================================================
// Variant Clone — 手动实现以处理 Custom 类型（不可克隆）
// ============================================================================

impl Clone for Variant {
    fn clone(&self) -> Self {
        match self {
            Variant::Unknown => Variant::Unknown,
            Variant::I8(v) => Variant::I8(*v),
            Variant::I16(v) => Variant::I16(*v),
            Variant::I32(v) => Variant::I32(*v),
            Variant::I64(v) => Variant::I64(*v),
            Variant::U8(v) => Variant::U8(*v),
            Variant::U16(v) => Variant::U16(*v),
            Variant::U32(v) => Variant::U32(*v),
            Variant::U64(v) => Variant::U64(*v),
            Variant::F64(v) => Variant::F64(*v),
            Variant::Bool(v) => Variant::Bool(*v),
            Variant::String(s) => Variant::String(s.clone()),
            Variant::ByteArray(b) => Variant::ByteArray(b.clone()),
            Variant::Vector(v) => Variant::Vector(v.clone()),
            Variant::List(l) => Variant::List(l.clone()),
            Variant::Map(m) => Variant::Map(m.clone()),
            Variant::Pair(p) => Variant::Pair(p.clone()),
            // Custom 类型不可克隆，退化为 Unknown
            Variant::Custom(_) => Variant::Unknown,
        }
    }
}

// ============================================================================
// Variant 核心方法
// ============================================================================

impl Variant {
    /// 获取存储数据的类型判别符（用于排序和哈希）
    fn type_discriminant(&self) -> u8 {
        match self {
            Variant::Unknown => 0,
            Variant::I8(_) => 1,
            Variant::I16(_) => 2,
            Variant::I32(_) => 3,
            Variant::I64(_) => 4,
            Variant::U8(_) => 5,
            Variant::U16(_) => 6,
            Variant::U32(_) => 7,
            Variant::U64(_) => 8,
            Variant::F64(_) => 9,
            Variant::Bool(_) => 10,
            Variant::String(_) => 11,
            Variant::ByteArray(_) => 12,
            Variant::Vector(_) => 13,
            Variant::List(_) => 14,
            Variant::Map(_) => 15,
            Variant::Pair(_) => 16,
            Variant::Custom(_) => 17,
        }
    }

    /// 检查 Variant 是否包含值（不为 Unknown）
    pub fn is_valid(&self) -> bool {
        !matches!(self, Variant::Unknown)
    }

    /// 检查 Variant 是否为空
    pub fn is_empty(&self) -> bool {
        matches!(self, Variant::Unknown)
    }

    /// 检查 Variant 是否包含数字值
    pub fn is_numeric(&self) -> bool {
        matches!(
            self,
            Variant::I8(_)
                | Variant::I16(_)
                | Variant::I32(_)
                | Variant::I64(_)
                | Variant::U8(_)
                | Variant::U16(_)
                | Variant::U32(_)
                | Variant::U64(_)
                | Variant::F64(_)
        )
    }

    /// 检查 Variant 是否包含有符号数字值
    pub fn is_signed_numeric(&self) -> bool {
        matches!(
            self,
            Variant::I8(_) | Variant::I16(_) | Variant::I32(_) | Variant::I64(_) | Variant::F64(_)
        )
    }

    /// 检查 Variant 是否包含无符号数字值
    pub fn is_unsigned_numeric(&self) -> bool {
        matches!(
            self,
            Variant::U8(_) | Variant::U16(_) | Variant::U32(_) | Variant::U64(_)
        )
    }

    /// 检查 Variant 是否包含布尔值
    pub fn is_bool(&self) -> bool {
        matches!(self, Variant::Bool(_))
    }

    /// 检查 Variant 是否包含字符串
    pub fn is_string(&self) -> bool {
        matches!(self, Variant::String(_))
    }

    /// 检查 Variant 是否包含字节数组
    pub fn is_byte_array(&self) -> bool {
        matches!(self, Variant::ByteArray(_))
    }

    /// 检查 Variant 是否包含向量
    pub fn is_vector(&self) -> bool {
        matches!(self, Variant::Vector(_))
    }

    /// 检查 Variant 是否包含链表
    pub fn is_list(&self) -> bool {
        matches!(self, Variant::List(_))
    }

    /// 检查 Variant 是否包含映射
    pub fn is_map(&self) -> bool {
        matches!(self, Variant::Map(_))
    }

    /// 检查 Variant 是否包含键值对
    pub fn is_pair(&self) -> bool {
        matches!(self, Variant::Pair(_))
    }

    /// 检查 Variant 是否包含自定义类型
    pub fn is_custom_type(&self) -> bool {
        matches!(self, Variant::Custom(_))
    }

    /// 将 Variant 值转换为 i64
    /// 支持的类型：所有数字类型、布尔、字符串（尝试解析）
    pub fn to_i64(&self) -> i64 {
        match self {
            Variant::I8(v) => *v as i64,
            Variant::I16(v) => *v as i64,
            Variant::I32(v) => *v as i64,
            Variant::I64(v) => *v,
            Variant::U8(v) => *v as i64,
            Variant::U16(v) => *v as i64,
            Variant::U32(v) => *v as i64,
            Variant::U64(v) => *v as i64,
            Variant::F64(v) => *v as i64,
            Variant::Bool(v) => *v as i64,
            Variant::String(s) => s.parse::<i64>().unwrap_or(0),
            _ => 0,
        }
    }

    /// 将 Variant 值转换为 u64
    pub fn to_u64(&self) -> u64 {
        match self {
            Variant::I8(v) => *v as u64,
            Variant::I16(v) => *v as u64,
            Variant::I32(v) => *v as u64,
            Variant::I64(v) => *v as u64,
            Variant::U8(v) => *v as u64,
            Variant::U16(v) => *v as u64,
            Variant::U32(v) => *v as u64,
            Variant::U64(v) => *v,
            Variant::F64(v) => *v as u64,
            Variant::Bool(v) => *v as u64,
            Variant::String(s) => s.parse::<u64>().unwrap_or(0),
            _ => 0,
        }
    }

    /// 将 Variant 值转换为 f64
    pub fn to_f64(&self) -> f64 {
        match self {
            Variant::I8(v) => *v as f64,
            Variant::I16(v) => *v as f64,
            Variant::I32(v) => *v as f64,
            Variant::I64(v) => *v as f64,
            Variant::U8(v) => *v as f64,
            Variant::U16(v) => *v as f64,
            Variant::U32(v) => *v as f64,
            Variant::U64(v) => *v as f64,
            Variant::F64(v) => *v,
            Variant::Bool(v) => {
                if *v {
                    1.0
                } else {
                    0.0
                }
            }
            Variant::String(s) => s.parse::<f64>().unwrap_or(0.0),
            _ => 0.0,
        }
    }

    /// 将 Variant 值转换为 bool
    pub fn to_bool(&self) -> bool {
        match self {
            Variant::Bool(v) => *v,
            Variant::String(s) => {
                if s == "true" {
                    true
                } else {
                    s.parse::<i64>().unwrap_or(0) != 0
                }
            }
            _ => self.to_i64() != 0,
        }
    }

    /// 将 Variant 值转换为 String 表示
    pub fn to_string_val(&self) -> String {
        match self {
            Variant::Unknown => String::new(),
            Variant::I8(v) => v.to_string(),
            Variant::I16(v) => v.to_string(),
            Variant::I32(v) => v.to_string(),
            Variant::I64(v) => v.to_string(),
            Variant::U8(v) => v.to_string(),
            Variant::U16(v) => v.to_string(),
            Variant::U32(v) => v.to_string(),
            Variant::U64(v) => v.to_string(),
            Variant::F64(v) => v.to_string(),
            Variant::Bool(v) => {
                if *v {
                    "true".to_string()
                } else {
                    "false".to_string()
                }
            }
            Variant::String(s) => s.clone(),
            Variant::ByteArray(b) => String::from_utf8_lossy(b).to_string(),
            Variant::Vector(v) => {
                let items: Vec<String> = v.iter().map(|x| x.to_string_val()).collect();
                items.join(", ")
            }
            Variant::List(l) => {
                let items: Vec<String> = l.iter().map(|x| x.to_string_val()).collect();
                items.join(", ")
            }
            Variant::Map(m) => {
                let items: Vec<String> = m
                    .iter()
                    .map(|(k, v)| format!("{}=[{}]", k.0.to_string_val(), v.to_string_val()))
                    .collect();
                items.join(", ")
            }
            Variant::Pair(p) => format!("({}, {})", p.0.to_string_val(), p.1.to_string_val()),
            Variant::Custom(_) => "<custom>".to_string(),
        }
    }

    /// 将 Variant 值转换为字节数组
    pub fn to_byte_array(&self) -> ByteArray {
        match self {
            Variant::I8(v) => v.to_le_bytes().to_vec(),
            Variant::I16(v) => v.to_le_bytes().to_vec(),
            Variant::I32(v) => v.to_le_bytes().to_vec(),
            Variant::I64(v) => v.to_le_bytes().to_vec(),
            Variant::U8(v) => v.to_le_bytes().to_vec(),
            Variant::U16(v) => v.to_le_bytes().to_vec(),
            Variant::U32(v) => v.to_le_bytes().to_vec(),
            Variant::U64(v) => v.to_le_bytes().to_vec(),
            Variant::F64(v) => v.to_le_bytes().to_vec(),
            Variant::Bool(v) => vec![if *v { 0x01 } else { 0x00 }],
            Variant::String(s) => s.as_bytes().to_vec(),
            Variant::ByteArray(b) => b.clone(),
            Variant::Vector(v) => {
                let mut result = Vec::new();
                for item in v {
                    result.extend(item.to_byte_array());
                }
                result
            }
            Variant::List(l) => {
                let mut result = Vec::new();
                for item in l {
                    result.extend(item.to_byte_array());
                }
                result
            }
            Variant::Pair(p) => {
                let mut result = p.0.to_byte_array();
                result.extend(p.1.to_byte_array());
                result
            }
            Variant::Map(_) | Variant::Unknown | Variant::Custom(_) => Vec::new(),
        }
    }

    /// 如果类型匹配则返回字节数组的引用，否则返回 None
    pub fn as_byte_array(&self) -> Option<&ByteArray> {
        if let Variant::ByteArray(ref b) = self {
            Some(b)
        } else {
            None
        }
    }

    /// 如果类型匹配则返回 VariantVector 的引用，否则返回 None
    pub fn as_vector(&self) -> Option<&VariantVector> {
        if let Variant::Vector(ref v) = self {
            Some(v)
        } else {
            None
        }
    }

    /// 如果类型匹配则返回 VariantList 的引用，否则返回 None
    pub fn as_list(&self) -> Option<&VariantList> {
        if let Variant::List(ref l) = self {
            Some(l)
        } else {
            None
        }
    }

    /// 如果类型匹配则返回 VariantMap 的引用，否则返回 None
    pub fn as_map(&self) -> Option<&VariantMap> {
        if let Variant::Map(ref m) = self {
            Some(m)
        } else {
            None
        }
    }

    /// 如果类型匹配则返回 VariantPair 的引用，否则返回 None
    pub fn as_pair(&self) -> Option<&VariantPair> {
        if let Variant::Pair(ref p) = self {
            Some(p)
        } else {
            None
        }
    }

    /// 获取自定义类型的引用
    pub fn as_custom<T: 'static>(&self) -> Option<&T> {
        if let Variant::Custom(ref b) = self {
            b.downcast_ref::<T>()
        } else {
            None
        }
    }
}

// ============================================================================
// From trait 实现 — 从基本类型构造 Variant
// ============================================================================

impl From<i8> for Variant {
    fn from(v: i8) -> Self {
        Variant::I8(v)
    }
}
impl From<i16> for Variant {
    fn from(v: i16) -> Self {
        Variant::I16(v)
    }
}
impl From<i32> for Variant {
    fn from(v: i32) -> Self {
        Variant::I32(v)
    }
}
impl From<i64> for Variant {
    fn from(v: i64) -> Self {
        Variant::I64(v)
    }
}
impl From<u8> for Variant {
    fn from(v: u8) -> Self {
        Variant::U8(v)
    }
}
impl From<u16> for Variant {
    fn from(v: u16) -> Self {
        Variant::U16(v)
    }
}
impl From<u32> for Variant {
    fn from(v: u32) -> Self {
        Variant::U32(v)
    }
}
impl From<u64> for Variant {
    fn from(v: u64) -> Self {
        Variant::U64(v)
    }
}
impl From<f64> for Variant {
    fn from(v: f64) -> Self {
        Variant::F64(v)
    }
}
impl From<bool> for Variant {
    fn from(v: bool) -> Self {
        Variant::Bool(v)
    }
}
impl From<String> for Variant {
    fn from(v: String) -> Self {
        Variant::String(v)
    }
}
impl From<&str> for Variant {
    fn from(v: &str) -> Self {
        Variant::String(v.to_string())
    }
}
impl From<ByteArray> for Variant {
    fn from(v: ByteArray) -> Self {
        Variant::ByteArray(v)
    }
}
impl From<VariantVector> for Variant {
    fn from(v: VariantVector) -> Self {
        Variant::Vector(v)
    }
}
impl From<VariantList> for Variant {
    fn from(v: VariantList) -> Self {
        Variant::List(v)
    }
}
impl From<VariantMap> for Variant {
    fn from(v: VariantMap) -> Self {
        Variant::Map(v)
    }
}
impl From<VariantPair> for Variant {
    fn from(v: VariantPair) -> Self {
        Variant::Pair(Box::new(v))
    }
}

impl Default for Variant {
    fn default() -> Self {
        Variant::Unknown
    }
}

// ============================================================================
// PartialEq / Eq — 相等比较
// ============================================================================

/// 比较两个 Variant 的辅助函数
pub fn variant_compare(a: &Variant, b: &Variant) -> Ordering {
    use Ordering::*;

    // 首先按类型判别符排序
    let type_a = a.type_discriminant();
    let type_b = b.type_discriminant();

    if type_a != type_b {
        // 不同类型：按类型判别符比较
        // 但数字类型之间比较特殊
        if a.is_numeric() && b.is_numeric() {
            let va = a.to_f64();
            let vb = b.to_f64();
            return va.partial_cmp(&vb).unwrap_or(Equal);
        }
        return type_a.cmp(&type_b);
    }

    // 同类型比较
    match (a, b) {
        (Variant::Unknown, Variant::Unknown) => Equal,
        (Variant::I8(va), Variant::I8(vb)) => va.cmp(vb),
        (Variant::I16(va), Variant::I16(vb)) => va.cmp(vb),
        (Variant::I32(va), Variant::I32(vb)) => va.cmp(vb),
        (Variant::I64(va), Variant::I64(vb)) => va.cmp(vb),
        (Variant::U8(va), Variant::U8(vb)) => va.cmp(vb),
        (Variant::U16(va), Variant::U16(vb)) => va.cmp(vb),
        (Variant::U32(va), Variant::U32(vb)) => va.cmp(vb),
        (Variant::U64(va), Variant::U64(vb)) => va.cmp(vb),
        (Variant::F64(va), Variant::F64(vb)) => {
            va.partial_cmp(vb).unwrap_or(Equal)
        }
        (Variant::Bool(va), Variant::Bool(vb)) => va.cmp(vb),
        (Variant::String(sa), Variant::String(sb)) => sa.cmp(sb),
        (Variant::ByteArray(ba), Variant::ByteArray(bb)) => ba.cmp(bb),
        (Variant::Vector(va), Variant::Vector(vb)) => va.len().cmp(&vb.len()),
        (Variant::List(la), Variant::List(lb)) => la.len().cmp(&lb.len()),
        _ => Equal, // Map, Pair, Custom 不进行深度比较
    }
}

impl PartialEq for Variant {
    fn eq(&self, other: &Self) -> bool {
        const COMPARE_PRECISION: f64 = 0.00000001;

        // 同一个对象
        if std::ptr::eq(self, other) {
            return true;
        }

        // 都为空
        if matches!(self, Variant::Unknown) && matches!(other, Variant::Unknown) {
            return true;
        }

        // 一个为空
        if matches!(self, Variant::Unknown) || matches!(other, Variant::Unknown) {
            return false;
        }

        // 两个都是数字
        if self.is_numeric() && other.is_numeric() {
            if matches!(self, Variant::F64(_)) || matches!(other, Variant::F64(_)) {
                return (self.to_f64() - other.to_f64()).abs() < COMPARE_PRECISION;
            } else if self.is_unsigned_numeric() || other.is_unsigned_numeric() {
                return self.to_u64() == other.to_u64();
            } else {
                return self.to_i64() == other.to_i64();
            }
        }

        // 同类型比较
        if self.type_discriminant() == other.type_discriminant() {
            match (self, other) {
                (Variant::I8(a), Variant::I8(b)) => a == b,
                (Variant::I16(a), Variant::I16(b)) => a == b,
                (Variant::I32(a), Variant::I32(b)) => a == b,
                (Variant::I64(a), Variant::I64(b)) => a == b,
                (Variant::U8(a), Variant::U8(b)) => a == b,
                (Variant::U16(a), Variant::U16(b)) => a == b,
                (Variant::U32(a), Variant::U32(b)) => a == b,
                (Variant::U64(a), Variant::U64(b)) => a == b,
                (Variant::F64(a), Variant::F64(b)) => (a - b).abs() < COMPARE_PRECISION,
                (Variant::Bool(a), Variant::Bool(b)) => a == b,
                (Variant::String(a), Variant::String(b)) => a == b,
                (Variant::ByteArray(a), Variant::ByteArray(b)) => a == b,
                _ => false, // Vector, List, Map, Pair, Custom 用指针相等
            }
        } else {
            false
        }
    }
}

impl Eq for Variant {}

// ============================================================================
// Display trait
// ============================================================================

impl fmt::Display for Variant {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.to_string_val())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_variant_numeric() {
        let v = Variant::from(42i32);
        assert!(v.is_numeric());
        assert_eq!(v.to_i64(), 42);
        assert_eq!(v.to_string_val(), "42");

        let v = Variant::from(3.14f64);
        assert!(v.is_numeric());
        assert!((v.to_f64() - 3.14).abs() < 0.001);
    }

    #[test]
    fn test_variant_string() {
        let v = Variant::from("hello");
        assert!(v.is_string());
        assert_eq!(v.to_string_val(), "hello");
    }

    #[test]
    fn test_variant_bool() {
        let v = Variant::from(true);
        assert!(v.is_bool());
        assert!(v.to_bool());
        assert_eq!(v.to_i64(), 1);
    }

    #[test]
    fn test_variant_equality() {
        let a = Variant::from(42i32);
        let b = Variant::from(42i32);
        assert_eq!(a, b);

        let c = Variant::from(42u32);
        assert_eq!(a, c); // 跨数字类型相等

        let d = Variant::from(43i32);
        assert_ne!(a, d);
    }

    #[test]
    fn test_variant_builder() {
        // 使用 From trait 构造 VariantVector
        let mut v: VariantVector = Vec::new();
        v.push(Variant::from(1i32));
        v.push(Variant::from("test"));
        v.push(Variant::from(true));

        let variant = Variant::from(v);
        assert!(variant.is_vector());
        if let Variant::Vector(ref vec) = variant {
            assert_eq!(vec.len(), 3);
            assert_eq!(vec[0].to_i64(), 1);
            assert_eq!(vec[1].to_string_val(), "test");
            assert!(vec[2].to_bool());
        }
    }
}
