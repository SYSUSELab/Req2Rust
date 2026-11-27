/// CSV 字段的数据类型枚举。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[allow(non_camel_case_types)]
pub enum DataType {
    /// 未知类型
    UNKNOWN = -1,
    /// 空字符串或仅空白字符
    CSV_NULL = 0,
    /// 非标量的字符串
    CSV_STRING = 1,
    /// 布尔值
    CSV_BOOL = 2,
    /// 8位有符号整数
    CSV_INT8 = 3,
    /// 16位有符号整数
    CSV_INT16 = 4,
    /// 32位有符号整数
    CSV_INT32 = 5,
    /// 64位有符号整数
    CSV_INT64 = 6,
    /// 超过64位的整数
    CSV_BIGINT = 7,
    /// 浮点数
    CSV_DOUBLE = 8,
    /// 时间戳
    CSV_TIMESTAMP = 9,
}

/// 对字符串字段进行类型分类。
///
/// 尝试将字符串识别为 NULL、布尔值、整数、浮点数或时间戳格式。
/// 如果无法匹配任何具体类型，则返回 CSV_STRING。
pub fn classify_field(s: &str) -> DataType {
    let trimmed = s.trim();

    if trimmed.is_empty() {
        return DataType::CSV_NULL;
    }

    // 尝试布尔值
    if let Some(dt) = try_classify_bool(trimmed) {
        return dt;
    }

    // 尝试时间戳 (纯数字且长度合理，看起来像 Unix 时间戳)
    if let Some(dt) = try_classify_timestamp(trimmed) {
        return dt;
    }

    // 尝试数值
    try_classify_number(trimmed)
}

/// 尝试将字符串识别为布尔值。
fn try_classify_bool(s: &str) -> Option<DataType> {
    let lower = s.to_lowercase();
    if lower == "true" || lower == "false"
        || lower == "yes" || lower == "no"
        || lower == "1" || lower == "0"
        || lower == "y" || lower == "n"
        || lower == "on" || lower == "off"
    {
        Some(DataType::CSV_BOOL)
    } else {
        None
    }
}

/// 尝试将字符串识别为时间戳。
fn try_classify_timestamp(s: &str) -> Option<DataType> {
    // Unix 毫秒时间戳：10-13位纯数字
    if s.len() >= 10 && s.len() <= 13 && s.chars().all(|c| c.is_ascii_digit()) {
        return Some(DataType::CSV_TIMESTAMP);
    }

    // ISO 8601 格式日期时间
    if s.len() >= 10
        && s.chars().nth(4) == Some('-')
        && s.chars().nth(7) == Some('-')
    {
        // 检查是否是日期格式 YYYY-MM-DD...
        let prefix: String = s.chars().take(10).collect();
        if prefix.chars().filter(|&c| c == '-').count() == 2 {
            let parts: Vec<&str> = prefix.split('-').collect();
            if parts.len() == 3 {
                if let (Ok(y), Ok(m), Ok(d)) = (
                    parts[0].parse::<i32>(),
                    parts[1].parse::<i32>(),
                    parts[2].parse::<i32>(),
                ) {
                    if (1900..2100).contains(&y) && (1..=12).contains(&m) && (1..=31).contains(&d) {
                        return Some(DataType::CSV_TIMESTAMP);
                    }
                }
            }
        }
    }

    None
}

/// 尝试将字符串识别为数值类型。
fn try_classify_number(s: &str) -> DataType {
    // 检查是否是科学计数法或包含小数点
    let is_float = s.contains('.')
        || s.contains('e')
        || s.contains('E');

    if is_float {
        // 尝试解析为浮点数
        if s.parse::<f64>().is_ok() {
            return DataType::CSV_DOUBLE;
        }
        return DataType::CSV_STRING;
    }

    // 尝试解析为整数
    let is_negative = s.starts_with('-');
    let num_part = if is_negative { &s[1..] } else { s };

    if num_part.is_empty() || !num_part.chars().all(|c| c.is_ascii_digit()) {
        return DataType::CSV_STRING;
    }

    // 确定整数范围
    if is_negative {
        match s.parse::<i64>() {
            Ok(v) => {
                if v >= i8::MIN as i64 && v <= i8::MAX as i64 {
                    DataType::CSV_INT8
                } else if v >= i16::MIN as i64 && v <= i16::MAX as i64 {
                    DataType::CSV_INT16
                } else if v >= i32::MIN as i64 && v <= i32::MAX as i64 {
                    DataType::CSV_INT32
                } else {
                    DataType::CSV_INT64
                }
            }
            Err(_) => {
                // 尝试 u64 看是否溢出 (负值溢出对于 u64 是OK的)
                if s.parse::<u128>().is_ok() {
                    DataType::CSV_BIGINT
                } else {
                    DataType::CSV_STRING
                }
            }
        }
    } else {
        match s.parse::<u64>() {
            Ok(v) => {
                if v <= u8::MAX as u64 {
                    DataType::CSV_INT8
                } else if v <= u16::MAX as u64 {
                    DataType::CSV_INT16
                } else if v <= u32::MAX as u64 {
                    DataType::CSV_INT32
                } else {
                    DataType::CSV_INT64
                }
            }
            Err(_) => {
                if s.parse::<u128>().is_ok() {
                    DataType::CSV_BIGINT
                } else {
                    DataType::CSV_STRING
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_classify_null() {
        assert_eq!(classify_field(""), DataType::CSV_NULL);
        assert_eq!(classify_field("   "), DataType::CSV_NULL);
    }

    #[test]
    fn test_classify_bool() {
        assert_eq!(classify_field("true"), DataType::CSV_BOOL);
        assert_eq!(classify_field("FALSE"), DataType::CSV_BOOL);
    }

    #[test]
    fn test_classify_int() {
        assert_eq!(classify_field("42"), DataType::CSV_INT8);
        assert_eq!(classify_field("-100"), DataType::CSV_INT8);
        assert_eq!(classify_field("100000"), DataType::CSV_INT32);
    }

    #[test]
    fn test_classify_float() {
        assert_eq!(classify_field("3.14"), DataType::CSV_DOUBLE);
    }

    #[test]
    fn test_classify_string() {
        assert_eq!(classify_field("hello"), DataType::CSV_STRING);
    }
}
