pub use crate::*;

// 实现值范围扩展，通过去除已知范围最小值和位数压缩整数/枚举，线性量化浮点数。


// unit_id: unit.rust.ext.value.range.struct_def
// description: 定义值范围压缩扩展的泛型结构体，存储最小值 max、最大值 min 和压缩所需位数 bits_required。提供多种构造方法以适配整数和浮点类型。
// requirements_refs: requirements://bitsery/files/include_bitsery_ext_value_range_h
// BEGIN GENERATED BODY unit.rust.ext.value.range.struct_def
pub struct ValueRange<T> {
    pub min: T,
    pub max: T,
    pub bits_required: u8,
}

fn required_bits(count: u64) -> u8 {
    if count <= 1 {
        0
    } else {
        (count - 1).next_power_of_two().trailing_zeros() as u8
    }
}

fn required_bits_integral<T: crate::ext::value_range::integral::Integral + Copy>(min: T, max: T) -> u8 {
    let range = max.to_i64() - min.to_i64();
    let count = (range as u64) + 1;
    required_bits(count)
}

impl<T: crate::ext::value_range::integral::Integral + Copy + PartialOrd> ValueRange<T> {
    pub fn new(min: T, max: T) -> Self {
        debug_assert!(max >= min, "max must be >= min");
        let bits_required = required_bits_integral(min, max);
        ValueRange { min, max, bits_required }
    }
}

impl<T: crate::ext::value_range::float::Float + Copy> ValueRange<T> {
    pub fn with_bits(min: T, max: T, bits: u8) -> Self {
        debug_assert!(bits > 0, "bits must be > 0 for floating point");
        ValueRange { min, max, bits_required: bits }
    }

    pub fn with_precision(min: T, max: T, precision: T) -> Self {
        debug_assert!(max.to_f64() > min.to_f64(), "max must be > min for floating point range");
        debug_assert!(precision.to_f64() > 0.0, "precision must be positive");
        let range = max.to_f64() - min.to_f64();
        let prec = precision.to_f64();
        let steps = (range / prec).ceil() as u64;
        let count = steps + 1;
        let bits = required_bits(count);
        debug_assert!(bits > 0, "derived bits must be > 0");
        ValueRange { min, max, bits_required: bits }
    }
}
// END GENERATED BODY unit.rust.ext.value.range.struct_def

// unit_id: unit.rust.ext.value.range.integral
// description: 提供整数和枚举类型的值范围压缩的具体实现。包含序列化时将值减去最小值得到偏移量并写入指定位数的函数，以及反序列化时从指定位数读取偏移量并恢复值的函数。当 bits_required 为 0 时不执行任何读写操作。
// BEGIN GENERATED BODY unit.rust.ext.value.range.integral
pub(crate) mod integral {
    use crate::adapter::{OutputAdapter, InputAdapter, ReaderError};

    pub(crate) trait Integral: Copy + PartialOrd {
        fn wrapping_sub(self, other: Self) -> Self;
        fn wrapping_add(self, other: Self) -> Self;
        fn to_u64(self) -> u64;
        fn from_u64(val: u64) -> Self;
    }

    macro_rules! impl_integral_for_primitive {
        ($t:ty, $u:ty) => {
            impl Integral for $t {
                fn wrapping_sub(self, other: Self) -> Self {
                    self.wrapping_sub(other)
                }
                fn wrapping_add(self, other: Self) -> Self {
                    self.wrapping_add(other)
                }
                fn to_u64(self) -> u64 {
                    (self as $u) as u64
                }
                fn from_u64(val: u64) -> Self {
                    (val as $u) as $t
                }
            }
        };
    }

    impl_integral_for_primitive!(i8, u8);
    impl_integral_for_primitive!(u8, u8);
    impl_integral_for_primitive!(i16, u16);
    impl_integral_for_primitive!(u16, u16);
    impl_integral_for_primitive!(i32, u32);
    impl_integral_for_primitive!(u32, u32);
    impl_integral_for_primitive!(i64, u64);
    impl_integral_for_primitive!(u64, u64);
    impl_integral_for_primitive!(isize, usize);
    impl_integral_for_primitive!(usize, usize);

    pub(crate) fn serialize_offset<A: OutputAdapter, T: Integral>(
        adapter: &mut A,
        value: T,
        min: T,
        bits: u8,
    ) {
        if bits > 0 {
            let offset = value.wrapping_sub(min);
            let mut offset_u64 = offset.to_u64();
            let mut remaining_bits = bits;
            while remaining_bits > 0 {
                let chunk_bits = remaining_bits.min(8);
                let mask = (1u64 << chunk_bits) - 1;
                let chunk = (offset_u64 & mask) as u8;
                adapter.write_bits(chunk, chunk_bits);
                offset_u64 >>= chunk_bits;
                remaining_bits -= chunk_bits;
            }
        }
    }

    pub(crate) fn deserialize_offset<D: InputAdapter, T: Integral>(
        adapter: &mut D,
        min: T,
        bits: u8,
    ) -> Result<T, ReaderError> {
        let offset_u64 = if bits > 0 {
            let mut result: u64 = 0;
            let mut remaining_bits = bits;
            let mut shift = 0u32;
            while remaining_bits > 0 {
                let chunk_bits = remaining_bits.min(8);
                let chunk = adapter.read_bits(chunk_bits)? as u64;
                result |= chunk << shift;
                shift += chunk_bits as u32;
                remaining_bits -= chunk_bits;
            }
            result
        } else {
            0u64
        };
        let offset = T::from_u64(offset_u64);
        let value = min.wrapping_add(offset);
        Ok(value)
    }
}
// END GENERATED BODY unit.rust.ext.value.range.integral

// unit_id: unit.rust.ext.value.range.float
// description: 提供浮点数线性量化压缩的实现。支持序列化时通过线性映射将浮点值转换为整数并写入指定位数，反序列化时逆向映射恢复浮点值。量化位数通过 bits_required 决定，精度取决于位宽。
// BEGIN GENERATED BODY unit.rust.ext.value.range.float
pub(crate) mod float {
    use super::ValueRange;

    trait Float: Copy + PartialOrd {
        fn to_f64(self) -> f64;
        fn from_f64(x: f64) -> Self;
    }

    impl Float for f32 {
        fn to_f64(self) -> f64 {
            self as f64
        }
        fn from_f64(x: f64) -> Self {
            x as f32
        }
    }

    impl Float for f64 {
        fn to_f64(self) -> f64 {
            self
        }
        fn from_f64(x: f64) -> Self {
            x
        }
    }

    pub(crate) fn serialize_quantized<S: crate::adapter::OutputAdapter, T: Float>(
        adapter: &mut S,
        value: T,
        range: &ValueRange<T>,
    ) -> Result<(), S::Error> {
        let max_uint = (1u64 << range.bits_required) - 1;
        if max_uint == 0 {
            panic!("bits_required must be > 0 for floating-point ValueRange");
        }
        let denom = range.max.to_f64() - range.min.to_f64();
        let ratio = if denom == 0.0 {
            0.0
        } else {
            ((value.to_f64() - range.min.to_f64()) / denom).clamp(0.0, 1.0)
        };
        let quantized = (ratio * max_uint as f64) as u64;
        adapter.write_bits(quantized, range.bits_required)?;
        Ok(())
    }

    pub(crate) fn deserialize_quantized<D: crate::adapter::InputAdapter, T: Float>(
        adapter: &mut D,
        range: &ValueRange<T>,
    ) -> Result<T, D::Error> {
        let max_uint = (1u64 << range.bits_required) - 1;
        if max_uint == 0 {
            panic!("bits_required must be > 0 for floating-point ValueRange");
        }
        let int_rep = adapter.read_bits(range.bits_required)?;
        let ratio = int_rep as f64 / max_uint as f64;
        let value_f64 = range.min.to_f64() + ratio * (range.max.to_f64() - range.min.to_f64());
        Ok(T::from_f64(value_f64))
    }
}
// END GENERATED BODY unit.rust.ext.value.range.float

// unit_id: unit.rust.ext.value.range.validation
// description: 对反序列化后重建的值进行范围验证。若启用检查且值不在 [min, max] 内，将值重置为 min，并返回错误 ReaderError::InvalidData。
// BEGIN GENERATED BODY unit.rust.ext.value.range.validation
pub(crate) fn validate_range<T: Copy + PartialOrd>(value: &mut T, range: &ValueRange<T>, check_data_errors: bool) -> Result<(), crate::adapter::ReaderError> {
    if check_data_errors {
        if *value < range.min || *value > range.max {
            *value = range.min;
            return Err(crate::adapter::ReaderError::InvalidData);
        }
    }
    Ok(())
}
// END GENERATED BODY unit.rust.ext.value.range.validation

// unit_id: unit.rust.ext.value.range.extension_impl
// description: 为 ValueRange 实现 Extension trait，使其可作为压缩扩展在序列化/反序列化流程中使用。根据 T 的类型分派到对应的整数或浮点数处理函数，并在反序列化后执行范围验证。声明支持 value 和 lambda 重载，不支持 object 重载。
// calls: unit.rust.ext.value.range.integral, unit.rust.ext.value.range.float, unit.rust.ext.value.range.validation
// requirements_refs: requirements://bitsery/files/include_bitsery_ext_value_range_h
// BEGIN GENERATED BODY unit.rust.ext.value.range.extension_impl
impl<T: crate::ext::value_range::integral::Integral> crate::extension::Extension for crate::ext::value_range::ValueRange<T> {
    const VALUE_OVERLOAD: bool = true;
    const OBJECT_OVERLOAD: bool = false;
    const LAMBDA_OVERLOAD: bool = true;

    fn serialize<A: crate::adapter::OutputAdapter, C, F>(
        serializer: &mut crate::serializer::Serializer<A, C>,
        value: &T,
        f: F,
    ) where F: FnOnce(&mut crate::serializer::Serializer<A, C>) {
        if self.bits_required == 0 {
            f(serializer);
        } else {
            crate::ext::value_range::integral::serialize_offset(
                serializer,
                value,
                &self.min,
                self.bits_required,
                f,
            );
        }
    }

    fn deserialize<A: crate::adapter::InputAdapter, C, F>(
        deserializer: &mut crate::deserializer::Deserializer<A, C>,
        value: &mut T,
        f: F,
    ) where F: FnOnce(&mut crate::deserializer::Deserializer<A, C>) {
        if self.bits_required == 0 {
            *value = self.min;
            f(deserializer);
        } else {
            let res = crate::ext::value_range::integral::deserialize_offset(
                deserializer,
                &self.min,
                self.bits_required,
            );
            match res {
                Ok(v) => {
                    *value = v;
                    let check_data_errors = true;
                    if let Err(_) = crate::ext::value_range::validate_range(value, self, check_data_errors) {
                        deserializer.set_error(crate::adapter::ReaderError::InvalidData);
                    }
                }
                Err(_e) => {
                    *value = self.min;
                    f(deserializer);
                    return;
                }
            }
            f(deserializer);
        }
    }
}

impl<T: crate::ext::value_range::float::Float> crate::extension::Extension for crate::ext::value_range::ValueRange<T> {
    const VALUE_OVERLOAD: bool = true;
    const OBJECT_OVERLOAD: bool = false;
    const LAMBDA_OVERLOAD: bool = true;

    fn serialize<A: crate::adapter::OutputAdapter, C, F>(
        serializer: &mut crate::serializer::Serializer<A, C>,
        value: &T,
        f: F,
    ) where F: FnOnce(&mut crate::serializer::Serializer<A, C>) {
        debug_assert!(self.bits_required > 0);
        crate::ext::value_range::float::serialize_quantized(
            serializer,
            value,
            &self.min,
            &self.max,
            self.bits_required,
            f,
        );
    }

    fn deserialize<A: crate::adapter::InputAdapter, C, F>(
        deserializer: &mut crate::deserializer::Deserializer<A, C>,
        value: &mut T,
        f: F,
    ) where F: FnOnce(&mut crate::deserializer::Deserializer<A, C>) {
        debug_assert!(self.bits_required > 0);
        let res = crate::ext::value_range::float::deserialize_quantized(
            deserializer,
            &self.min,
            &self.max,
            self.bits_required,
        );
        match res {
            Ok(v) => {
                *value = v;
                let check_data_errors = true;
                if let Err(_) = crate::ext::value_range::validate_range(value, self, check_data_errors) {
                    deserializer.set_error(crate::adapter::ReaderError::InvalidData);
                }
            }
            Err(_e) => {
                *value = self.min;
                f(deserializer);
                return;
            }
        }
        f(deserializer);
    }
}
// END GENERATED BODY unit.rust.ext.value.range.extension_impl
