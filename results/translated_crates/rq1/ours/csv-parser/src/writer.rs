pub use crate::*;

// Implement CSVWriter with quoting, escaping, fixed-point float formatting, and buffered I/O.

use std::io::Write;
use std::result::Result;
use crate::error::CsvError;


// unit_id: unit.rust.writer.struct
// description: 定义 CSVWriter 结构体及内部缓冲区，提供构造函数 new 初始化写入器。
// requirements_refs: requirements://csv-parser/files/include_internal_csv_writer_hpp
// BEGIN GENERATED BODY unit.rust.writer.struct
pub struct CSVWriter {
    writer: Box<dyn std::io::Write>,
    delimiter: char,
    quote: char,
    buffer: Vec<u8>,
    auto_flush: bool,
    decimal_places: u8,
    quote_minimal: bool,
}

impl CSVWriter {
    pub fn new<W: std::io::Write + 'static>(writer: W, delimiter: char, quote: char) -> Self {
        CSVWriter {
            writer: Box::new(writer),
            delimiter,
            quote,
            buffer: Vec::new(),
            auto_flush: true,
            decimal_places: 5,
            quote_minimal: true,
        }
    }

    pub fn from_file(filename: &str, delimiter: char, quote: char) -> std::result::Result<Self, crate::error::CsvError> {
        let file = std::fs::File::create(filename).map_err(|e| CsvError::Io(e))?;
        Ok(CSVWriter::new(file, delimiter, quote))
    }

    pub fn set_quote_minimal(&mut self, on: bool) -> &mut Self {
        self.quote_minimal = on;
        self
    }

    pub fn set_decimal_places(&mut self, places: u8) -> &mut Self {
        self.decimal_places = places;
        self
    }
}
// END GENERATED BODY unit.rust.writer.struct

pub trait CsvRow {
    fn to_csv_row_fields(&self, decimal_places: u8) -> Vec<String>;
}



// unit_id: unit.rust.writer.write
// description: 实现单行/多行写入，包含字段最小引用（仅字段含分隔符、引号、\r、\n 时加引号）、引号双写转义、字段分隔和行终止逻辑；行写入后根据 auto_flush 或 64 KB 缓冲区阈值触发批量刷新，I/O 错误通过 CsvError 传播。
// calls: unit.rust.writer.format
// requirements_refs: requirements://csv-parser/files/include_internal_csv_writer_hpp
// BEGIN GENERATED BODY unit.rust.writer.write
impl CSVWriter {
    pub fn write_row<R: CsvRow>(&mut self, row: R) -> std::result::Result<&mut Self, crate::error::CsvError> {
        let fields = row.to_csv_row_fields(self.decimal_places);
        self.write_single_row(&fields)?;
        if self.auto_flush {
            self.flush()?;
        } else {
            self.flush_batch_if_needed()?;
        }
        Ok(self)
    }

    pub fn write_rows<I: IntoIterator>(&mut self, rows: I) -> std::result::Result<&mut Self, crate::error::CsvError>
    where
        I::Item: CsvRow,
    {
        for row in rows {
            let fields = row.to_csv_row_fields(self.decimal_places);
            self.write_single_row(&fields)?;
            self.flush_batch_if_needed()?;
        }
        if self.auto_flush {
            self.flush()?;
        } else {
            self.flush_batch_if_needed()?;
        }
        Ok(self)
    }

    fn write_single_row(&mut self, fields: &[String]) -> std::result::Result<(), crate::error::CsvError> {
        for i in 0..fields.len() {
            self.write_field(&fields[i])?;
            if i < fields.len() - 1 {
                self.push_char(self.delimiter);
            }
        }
        self.buffer.push(b'\n');
        Ok(())
    }

    fn write_field(&mut self, field: &str) -> std::result::Result<(), crate::error::CsvError> {
        let needs_quote = !self.quote_minimal || self.needs_quoting(field);
        if needs_quote {
            self.push_char(self.quote);
            for ch in field.chars() {
                if ch == self.quote {
                    self.push_char(self.quote);
                    self.push_char(self.quote);
                } else {
                    self.push_char(ch);
                }
            }
            self.push_char(self.quote);
        } else {
            self.buffer.extend_from_slice(field.as_bytes());
        }
        Ok(())
    }

    fn needs_quoting(&self, field: &str) -> bool {
        field.contains(self.delimiter) || field.contains(self.quote) || field.contains('\r') || field.contains('\n')
    }

    fn push_char(&mut self, ch: char) {
        let mut buf = [0u8; 4];
        let encoded = ch.encode_utf8(&mut buf);
        self.buffer.extend_from_slice(encoded.as_bytes());
    }
}
// END GENERATED BODY unit.rust.writer.write

// unit_id: unit.rust.writer.format
// description: 实现自动/手动刷新策略、批量缓冲阈值管理、析构时自动冲洗以防止数据丢失；提供独立函数 format_float 按固定小数位数格式化 f64，包含四舍五入进位与末尾零填充。
// requirements_refs: requirements://csv-parser/files/include_internal_csv_writer_hpp
// BEGIN GENERATED BODY unit.rust.writer.format
impl CSVWriter {
    pub fn set_auto_flush(&mut self, on: bool) -> &mut Self {
        self.auto_flush = on;
        self
    }

    fn flush_batch(&mut self) -> Result<(), CsvError> {
        if !self.buffer.is_empty() {
            self.writer.write_all(&self.buffer).map_err(CsvError::Io)?;
            self.buffer.clear();
        }
        Ok(())
    }

    fn flush_batch_if_needed(&mut self) -> Result<(), CsvError> {
        if self.buffer.len() >= 65536 {
            self.flush_batch()?;
        }
        Ok(())
    }

    pub fn flush(&mut self) -> Result<&mut Self, CsvError> {
        self.flush_batch()?;
        self.writer.flush().map_err(CsvError::Io)?;
        Ok(self)
    }
}

impl Drop for CSVWriter {
    fn drop(&mut self) {
        let _ = self.flush();
    }
}

/// Exact rounding of fractional part times scale, using integer arithmetic
/// to avoid floating-point rounding errors. Returns (rounded_integer, carry)
/// where carry indicates that rounded_integer == scale and should be added to the integral part.
fn exact_round_fractional(frac: f64, scale: i128) -> (i128, bool) {
    if frac == 0.0 {
        return (0, false);
    }
    let bits = frac.to_bits();
    let exponent = ((bits >> 52) & 0x7ff) as i32;
    let mant_raw = bits & ((1u64 << 52) - 1);
    let (m, e) = if exponent == 0 {
        if mant_raw == 0 {
            return (0, false);
        }
        (mant_raw as i128, -1074i32)
    } else {
        ((mant_raw as i128) | (1i128 << 52), exponent - 1023 - 52)
    };
    // frac = m * 2^e  with e <= -1
    let shift = (-e) as u32;
    // shift can be huge; if it exceeds 127, the value is so small that the product
    // is < 0.5 regardless of scale (scale ≤ 10^18, m ≤ 2^53 ⇒ num ≤ ~1e34, 2^128 > that).
    if shift > 127 {
        return (0, false);
    }
    let divisor = 1i128 << shift;
    let num = m * scale;
    if num >= divisor {
        let q = num / divisor;
        let rem = num % divisor;
        // Round half away from zero (positive values). For ties, add 1.
        let rounded = if rem * 2 >= divisor { q + 1 } else { q };
        (rounded, rounded >= scale)
    } else {
        if num * 2 >= divisor {
            (1, 1 >= scale)
        } else {
            (0, false)
        }
    }
}

pub fn format_float(value: f64, decimal_places: u8) -> String {
    if value.is_nan() {
        return "nan".to_string();
    }
    if value.is_infinite() {
        return if value > 0.0 { "inf".to_string() } else { "-inf".to_string() };
    }

    let negative = value < 0.0;
    let abs_val = value.abs();

    if abs_val == 0.0 {
        return "0.0".to_string();
    }

    // Huge values where the integral part does not fit into an i128 → fall back to
    // Rust's built-in formatting with the requested number of decimal places.
    if abs_val >= 2.0f64.powi(127) {
        return format!("{:.prec$}", value, prec = decimal_places as usize);
    }

    let int_part_f64 = abs_val.trunc();
    let int_part_i128 = int_part_f64 as i128; // safe because of the check above
    let frac_part_f64 = abs_val - int_part_f64;

    let scale = 10i128.pow(decimal_places as u32);
    let (mut rounded_frac, carry) = exact_round_fractional(frac_part_f64, scale);
    let mut int_part = int_part_i128;
    if carry {
        int_part += 1;
        rounded_frac = 0;
    }

    let sign_str = if negative { "-" } else { "" };
    let int_str = if int_part == 0 { "0".to_string() } else { int_part.to_string() };
    let frac_str = if rounded_frac == 0 {
        "0".to_string()
    } else {
        format!("{:0width$}", rounded_frac, width = decimal_places as usize)
    };
    format!("{}{}.{}", sign_str, int_str, frac_str)
}
// END GENERATED BODY unit.rust.writer.format


// ============ ToCsvField trait and implementations ============

pub trait ToCsvField {
    fn to_csv_string(&self, decimal_places: u8) -> String;
}

impl ToCsvField for String {
    fn to_csv_string(&self, _decimal_places: u8) -> String { self.clone() }
}

impl ToCsvField for &str {
    fn to_csv_string(&self, _decimal_places: u8) -> String { self.to_string() }
}

impl ToCsvField for &String {
    fn to_csv_string(&self, _decimal_places: u8) -> String { self.to_string() }
}

macro_rules! impl_to_csv_field_display {
    ($($t:ty),+) => {
        $(
            impl ToCsvField for $t {
                fn to_csv_string(&self, _decimal_places: u8) -> String {
                    self.to_string()
                }
            }
        )*
    };
}

impl_to_csv_field_display!(i8, i16, i32, i64, i128, u8, u16, u32, u64, u128, isize, usize, bool, char);

impl ToCsvField for f32 {
    fn to_csv_string(&self, decimal_places: u8) -> String {
        format_float(*self as f64, decimal_places)
    }
}

impl ToCsvField for f64 {
    fn to_csv_string(&self, decimal_places: u8) -> String {
        format_float(*self, decimal_places)
    }
}

// By-value container impl: Vec<T>, &[T], etc.
impl<T: ToCsvField> CsvRow for Vec<T> {
    fn to_csv_row_fields(&self, dp: u8) -> Vec<String> {
        self.iter().map(|item| item.to_csv_string(dp)).collect()
    }
}

impl<T: ToCsvField> CsvRow for &[T] {
    fn to_csv_row_fields(&self, dp: u8) -> Vec<String> {
        self.iter().map(|item| item.to_csv_string(dp)).collect()
    }
}

// ============ CsvRow impl for tuples ============

macro_rules! impl_csv_row_for_tuple {
    ($($T:ident),+) => {
        impl<$($T: ToCsvField),+> CsvRow for ($($T,)+) {
            fn to_csv_row_fields(&self, decimal_places: u8) -> Vec<String> {
                #[allow(non_snake_case)]
                let ($($T,)+) = self;
                vec![$($T.to_csv_string(decimal_places)),+]
            }
        }

        impl<$($T: ToCsvField),+> CsvRow for &($($T,)+) {
            fn to_csv_row_fields(&self, decimal_places: u8) -> Vec<String> {
                #[allow(non_snake_case)]
                let ($($T,)+) = *self;
                vec![$($T.to_csv_string(decimal_places)),+]
            }
        }
    };
}

impl_csv_row_for_tuple!(A);
impl_csv_row_for_tuple!(A, B);
impl_csv_row_for_tuple!(A, B, C);
impl_csv_row_for_tuple!(A, B, C, D);
impl_csv_row_for_tuple!(A, B, C, D, E);
impl_csv_row_for_tuple!(A, B, C, D, E, F);
impl_csv_row_for_tuple!(A, B, C, D, E, F, G);
impl_csv_row_for_tuple!(A, B, C, D, E, F, G, H);
impl_csv_row_for_tuple!(A, B, C, D, E, F, G, H, I);
impl_csv_row_for_tuple!(A, B, C, D, E, F, G, H, I, J);
impl_csv_row_for_tuple!(A, B, C, D, E, F, G, H, I, J, K);
impl_csv_row_for_tuple!(A, B, C, D, E, F, G, H, I, J, K, L);


#[macro_export]
macro_rules! write_row {
    ($writer:expr, $arg0:expr, $arg1:expr $(, $rest:expr)*) => {
        $writer.write_row(($arg0, $arg1 $(, $rest)*))
    };
}
