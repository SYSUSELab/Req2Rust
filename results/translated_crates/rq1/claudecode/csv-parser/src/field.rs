use crate::data_type::DataType;
use crate::error::{CsvError, CsvResult};

/// 表示一个 CSV 字段的值，支持类型转换。
///
/// CSVField 提供了将 CSV 文本转换为各种 Rust 类型的方法。
/// 转换采用惰性求值：仅在首次调用 `get()`、`is_num()` 等方法时才进行类型判断和解析。
#[derive(Debug, Clone)]
pub struct CSVField {
    /// 字段的原始文本
    text: String,
    /// 缓存的类型
    cached_type: Option<DataType>,
    /// 缓存的数值（解析后的 i64）
    cached_int: Option<i64>,
    /// 缓存的浮点值
    cached_float: Option<f64>,
    /// 缓存的布尔值
    cached_bool: Option<bool>,
}

impl CSVField {
    /// 从字符串切片创建 CSVField。
    pub fn new(text: &str) -> Self {
        CSVField {
            text: text.to_string(),
            cached_type: None,
            cached_int: None,
            cached_float: None,
            cached_bool: None,
        }
    }

    /// 返回字段的原始文本。
    pub fn as_str(&self) -> &str {
        &self.text
    }

    /// 返回字段的字符串表示（与 as_str 相同）。
    pub fn get_string(&self) -> String {
        self.text.clone()
    }

    /// 获取字段类型（惰性求值，首次调用时进行类型判断）。
    pub fn data_type(&mut self) -> DataType {
        if self.cached_type.is_none() {
            self.classify();
        }
        self.cached_type.unwrap_or(DataType::CSV_STRING)
    }

    /// 判断字段是否为 NULL（空或仅空白）。
    pub fn is_null(&mut self) -> bool {
        self.data_type() == DataType::CSV_NULL
    }

    /// 判断字段是否为字符串（非数值）。
    pub fn is_str(&mut self) -> bool {
        self.data_type() == DataType::CSV_STRING
    }

    /// 判断字段是否为数值（整数或浮点数）。
    pub fn is_num(&mut self) -> bool {
        matches!(
            self.data_type(),
            DataType::CSV_INT8
                | DataType::CSV_INT16
                | DataType::CSV_INT32
                | DataType::CSV_INT64
                | DataType::CSV_BIGINT
                | DataType::CSV_DOUBLE
        )
    }

    /// 判断字段是否为整数。
    pub fn is_int(&mut self) -> bool {
        matches!(
            self.data_type(),
            DataType::CSV_INT8
                | DataType::CSV_INT16
                | DataType::CSV_INT32
                | DataType::CSV_INT64
        )
    }

    /// 判断字段是否为浮点数。
    pub fn is_float(&mut self) -> bool {
        self.data_type() == DataType::CSV_DOUBLE
    }

    /// 判断字段是否为布尔值。
    pub fn is_bool(&mut self) -> bool {
        self.data_type() == DataType::CSV_BOOL
    }

    /// 判断字段是否为时间戳。
    pub fn is_timestamp(&mut self) -> bool {
        self.data_type() == DataType::CSV_TIMESTAMP
    }

    /// 将字段转换为指定类型 T。
    ///
    /// 支持的类型：
    /// - String, &str
    /// - 有符号整数: i8, i16, i32, i64, isize
    /// - 无符号整数: u8, u16, u32, u64, usize
    /// - 浮点数: f32, f64
    /// - bool
    pub fn get<T: FromCsvField>(&mut self) -> CsvResult<T> {
        T::from_csv_field(self)
    }

    /// 尝试将字段转换为指定类型，失败时返回 None。
    pub fn try_get<T: FromCsvField>(&mut self) -> Option<T> {
        T::from_csv_field(self).ok()
    }

    /// 进行惰性类型分类并缓存结果。
    fn classify(&mut self) {
        let trimmed = self.text.trim();

        if trimmed.is_empty() {
            self.cached_type = Some(DataType::CSV_NULL);
            return;
        }

        // 尝试布尔值
        if let Some(b) = try_parse_bool(trimmed) {
            self.cached_type = Some(DataType::CSV_BOOL);
            self.cached_bool = Some(b);
            return;
        }

        // 尝试时间戳（纯数字、10-13位）
        if trimmed.len() >= 10
            && trimmed.len() <= 13
            && trimmed.chars().all(|c| c.is_ascii_digit())
        {
            if let Ok(ts) = trimmed.parse::<i64>() {
                self.cached_type = Some(DataType::CSV_TIMESTAMP);
                self.cached_int = Some(ts);
                return;
            }
        }

        // 尝试 ISO 8601 日期时间
        if is_iso_date(trimmed) {
            self.cached_type = Some(DataType::CSV_TIMESTAMP);
            return;
        }

        // 尝试浮点数
        let is_float_like = trimmed.contains('.')
            || trimmed.contains('e')
            || trimmed.contains('E');

        if is_float_like {
            if let Ok(v) = trimmed.parse::<f64>() {
                self.cached_type = Some(DataType::CSV_DOUBLE);
                self.cached_float = Some(v);
                return;
            }
            self.cached_type = Some(DataType::CSV_STRING);
            return;
        }

        // 尝试整数
        let is_negative = trimmed.starts_with('-');
        let num_part = if is_negative { &trimmed[1..] } else { trimmed };

        if num_part.is_empty() || !num_part.chars().all(|c| c.is_ascii_digit()) {
            self.cached_type = Some(DataType::CSV_STRING);
            return;
        }

        // 尝试 i64
        if let Ok(v) = trimmed.parse::<i64>() {
            self.cached_int = Some(v);
            if v >= i8::MIN as i64 && v <= i8::MAX as i64 {
                self.cached_type = Some(DataType::CSV_INT8);
            } else if v >= i16::MIN as i64 && v <= i16::MAX as i64 {
                self.cached_type = Some(DataType::CSV_INT16);
            } else if v >= i32::MIN as i64 && v <= i32::MAX as i64 {
                self.cached_type = Some(DataType::CSV_INT32);
            } else {
                self.cached_type = Some(DataType::CSV_INT64);
            }
        } else if let Ok(v) = trimmed.parse::<u64>() {
            self.cached_int = Some(v as i64);
            self.cached_type = Some(DataType::CSV_INT64);
        } else if trimmed.parse::<u128>().is_ok() {
            self.cached_type = Some(DataType::CSV_BIGINT);
        } else {
            self.cached_type = Some(DataType::CSV_STRING);
        }
    }

    /// 返回缓存的整数值。
    pub(crate) fn int_value(&mut self) -> Option<i64> {
        if self.cached_type.is_none() {
            self.classify();
        }
        self.cached_int
    }

    /// 返回缓存的浮点值。
    pub(crate) fn float_value(&mut self) -> Option<f64> {
        if self.cached_type.is_none() {
            self.classify();
        }
        self.cached_float
    }

    /// 返回缓存的布尔值。
    pub(crate) fn bool_value(&mut self) -> Option<bool> {
        if self.cached_type.is_none() {
            self.classify();
        }
        self.cached_bool
    }
}

/// 可从 CSV 字段转换的类型。
///
/// 为常见 Rust 类型实现此 trait。
pub trait FromCsvField: Sized {
    fn from_csv_field(field: &mut CSVField) -> CsvResult<Self>;
}

impl FromCsvField for String {
    fn from_csv_field(field: &mut CSVField) -> CsvResult<Self> {
        Ok(field.text.clone())
    }
}

impl FromCsvField for i8 {
    fn from_csv_field(field: &mut CSVField) -> CsvResult<Self> {
        let dt = field.data_type();
        if !matches!(dt, DataType::CSV_INT8 | DataType::CSV_INT16 | DataType::CSV_INT32 | DataType::CSV_INT64) {
            if dt == DataType::CSV_DOUBLE {
                return Err(CsvError::FloatToInt);
            }
            return Err(CsvError::NotANumber);
        }
        field.int_value().ok_or(CsvError::NotANumber).and_then(|v| {
            if v < i8::MIN as i64 || v > i8::MAX as i64 {
                Err(CsvError::Overflow)
            } else {
                Ok(v as i8)
            }
        })
    }
}

impl FromCsvField for i16 {
    fn from_csv_field(field: &mut CSVField) -> CsvResult<Self> {
        let dt = field.data_type();
        if !matches!(dt, DataType::CSV_INT8 | DataType::CSV_INT16 | DataType::CSV_INT32 | DataType::CSV_INT64) {
            if dt == DataType::CSV_DOUBLE {
                return Err(CsvError::FloatToInt);
            }
            return Err(CsvError::NotANumber);
        }
        field.int_value().ok_or(CsvError::NotANumber).and_then(|v| {
            if v < i16::MIN as i64 || v > i16::MAX as i64 {
                Err(CsvError::Overflow)
            } else {
                Ok(v as i16)
            }
        })
    }
}

impl FromCsvField for i32 {
    fn from_csv_field(field: &mut CSVField) -> CsvResult<Self> {
        let dt = field.data_type();
        if !matches!(dt, DataType::CSV_INT8 | DataType::CSV_INT16 | DataType::CSV_INT32 | DataType::CSV_INT64) {
            if dt == DataType::CSV_DOUBLE {
                return Err(CsvError::FloatToInt);
            }
            return Err(CsvError::NotANumber);
        }
        field.int_value().ok_or(CsvError::NotANumber).and_then(|v| {
            if v < i32::MIN as i64 || v > i32::MAX as i64 {
                Err(CsvError::Overflow)
            } else {
                Ok(v as i32)
            }
        })
    }
}

impl FromCsvField for i64 {
    fn from_csv_field(field: &mut CSVField) -> CsvResult<Self> {
        let dt = field.data_type();
        if !matches!(dt, DataType::CSV_INT8 | DataType::CSV_INT16 | DataType::CSV_INT32 | DataType::CSV_INT64) {
            if dt == DataType::CSV_DOUBLE {
                return Err(CsvError::FloatToInt);
            }
            return Err(CsvError::NotANumber);
        }
        field.int_value().ok_or(CsvError::NotANumber)
    }
}

impl FromCsvField for u8 {
    fn from_csv_field(field: &mut CSVField) -> CsvResult<Self> {
        let v: i64 = field.get()?;
        if v < 0 {
            return Err(CsvError::NegativeToUnsigned);
        }
        if v > u8::MAX as i64 {
            return Err(CsvError::Overflow);
        }
        Ok(v as u8)
    }
}

impl FromCsvField for u16 {
    fn from_csv_field(field: &mut CSVField) -> CsvResult<Self> {
        let v: i64 = field.get()?;
        if v < 0 {
            return Err(CsvError::NegativeToUnsigned);
        }
        if v > u16::MAX as i64 {
            return Err(CsvError::Overflow);
        }
        Ok(v as u16)
    }
}

impl FromCsvField for u32 {
    fn from_csv_field(field: &mut CSVField) -> CsvResult<Self> {
        let v: i64 = field.get()?;
        if v < 0 {
            return Err(CsvError::NegativeToUnsigned);
        }
        if v > u32::MAX as i64 {
            return Err(CsvError::Overflow);
        }
        Ok(v as u32)
    }
}

impl FromCsvField for u64 {
    fn from_csv_field(field: &mut CSVField) -> CsvResult<Self> {
        let v: i64 = field.get()?;
        if v < 0 {
            return Err(CsvError::NegativeToUnsigned);
        }
        Ok(v as u64)
    }
}

impl FromCsvField for f32 {
    fn from_csv_field(field: &mut CSVField) -> CsvResult<Self> {
        let dt = field.data_type();
        if !matches!(dt, DataType::CSV_INT8 | DataType::CSV_INT16 | DataType::CSV_INT32 | DataType::CSV_INT64 | DataType::CSV_DOUBLE) {
            return Err(CsvError::NotANumber);
        }
        if let Some(f) = field.float_value() {
            Ok(f as f32)
        } else if let Some(i) = field.int_value() {
            Ok(i as f32)
        } else {
            // 尝试直接解析
            field.text.trim().parse::<f32>().map_err(|_| CsvError::NotANumber)
        }
    }
}

impl FromCsvField for f64 {
    fn from_csv_field(field: &mut CSVField) -> CsvResult<Self> {
        let dt = field.data_type();
        if !matches!(dt, DataType::CSV_INT8 | DataType::CSV_INT16 | DataType::CSV_INT32 | DataType::CSV_INT64 | DataType::CSV_DOUBLE) {
            return Err(CsvError::NotANumber);
        }
        if let Some(f) = field.float_value() {
            Ok(f)
        } else if let Some(i) = field.int_value() {
            Ok(i as f64)
        } else {
            field.text.trim().parse::<f64>().map_err(|_| CsvError::NotANumber)
        }
    }
}

impl FromCsvField for bool {
    fn from_csv_field(field: &mut CSVField) -> CsvResult<Self> {
        let dt = field.data_type();
        if dt != DataType::CSV_BOOL {
            return Err(CsvError::NotANumber);
        }
        field.bool_value().ok_or(CsvError::NotANumber)
    }
}

/// 尝试解析布尔值。
fn try_parse_bool(s: &str) -> Option<bool> {
    match s.to_lowercase().as_str() {
        "true" | "yes" | "1" | "y" | "on" => Some(true),
        "false" | "no" | "0" | "n" | "off" => Some(false),
        _ => None,
    }
}

/// 检查字符串是否符合 ISO 日期格式。
fn is_iso_date(s: &str) -> bool {
    if s.len() < 10 {
        return false;
    }

    let chars: Vec<char> = s.chars().collect();
    if chars.len() < 10 {
        return false;
    }

    if chars[4] != '-' || chars[7] != '-' {
        return false;
    }

    let year_str: String = chars[0..4].iter().collect();
    let month_str: String = chars[5..7].iter().collect();
    let day_str: String = chars[8..10].iter().collect();

    if let (Ok(y), Ok(m), Ok(d)) = (
        year_str.parse::<i32>(),
        month_str.parse::<i32>(),
        day_str.parse::<i32>(),
    ) {
        (1900..2100).contains(&y) && (1..=12).contains(&m) && (1..=31).contains(&d)
    } else {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_field_string() {
        let mut field = CSVField::new("hello");
        let s: String = field.get().unwrap();
        assert_eq!(s, "hello");
    }

    #[test]
    fn test_field_int() {
        let mut field = CSVField::new("42");
        let v: i32 = field.get().unwrap();
        assert_eq!(v, 42);
    }

    #[test]
    fn test_field_negative_int() {
        let mut field = CSVField::new("-10");
        let v: i32 = field.get().unwrap();
        assert_eq!(v, -10);
    }

    #[test]
    fn test_field_float() {
        let mut field = CSVField::new("3.14");
        let v: f64 = field.get().unwrap();
        assert!((v - 3.14).abs() < 0.001);
    }

    #[test]
    fn test_field_bool() {
        let mut field = CSVField::new("true");
        let v: bool = field.get().unwrap();
        assert!(v);

        let mut field = CSVField::new("FALSE");
        let v: bool = field.get().unwrap();
        assert!(!v);
    }

    #[test]
    fn test_field_null() {
        let mut field = CSVField::new("");
        assert!(field.is_null());
    }

    #[test]
    fn test_field_not_a_number() {
        let mut field = CSVField::new("hello");
        let result: CsvResult<i32> = field.get();
        assert!(result.is_err());
    }

    #[test]
    fn test_field_float_to_int_error() {
        let mut field = CSVField::new("3.14");
        let result: CsvResult<i32> = field.get();
        assert!(result.is_err());
    }

    #[test]
    fn test_field_overflow() {
        let mut field = CSVField::new("99999");
        let result: CsvResult<i8> = field.get();
        assert!(result.is_err());
    }

    #[test]
    fn test_try_get() {
        let mut field = CSVField::new("42");
        assert_eq!(field.try_get::<i32>(), Some(42));
        assert_eq!(field.try_get::<bool>(), None);
    }
}
