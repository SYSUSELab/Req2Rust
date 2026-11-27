pub use crate::*;

use std::sync::Arc;
use std::cell::{RefCell, Cell};
use std::str::FromStr;
use std::convert::TryFrom;
use crate::{DataType, CsvError, CsvConversionError, ColNames};
use crate::parser::RawCSVData;

// HexIntegral sealed trait
mod hex_sealed_impl {
    pub trait Sealed {}
    impl Sealed for i8 {}
    impl Sealed for i16 {}
    impl Sealed for i32 {}
    impl Sealed for i64 {}
    impl Sealed for u8 {}
    impl Sealed for u16 {}
    impl Sealed for u32 {}
    impl Sealed for u64 {}
    impl Sealed for usize {}
}

pub trait HexIntegral: hex_sealed_impl::Sealed + FromStr {}

impl<T: hex_sealed_impl::Sealed + FromStr> HexIntegral for T {}

// Helper to get min/max as i128 for range checking
pub trait HexIntegralBounds: HexIntegral {
    fn min_i128() -> i128;
    fn max_i128() -> i128;
    fn checked_from_i128(v: i128) -> Self;
}

macro_rules! impl_hex_integral_bounds {
    ($t:ty) => {
        impl HexIntegralBounds for $t {
            fn min_i128() -> i128 { <$t>::MIN as i128 }
            fn max_i128() -> i128 { <$t>::MAX as i128 }
            fn checked_from_i128(v: i128) -> Self { v as $t }
        }
    };
}

impl_hex_integral_bounds!(i8);
impl_hex_integral_bounds!(i16);
impl_hex_integral_bounds!(i32);
impl_hex_integral_bounds!(i64);
impl_hex_integral_bounds!(u8);
impl_hex_integral_bounds!(u16);
impl_hex_integral_bounds!(u32);
impl_hex_integral_bounds!(u64);
impl_hex_integral_bounds!(usize);


#[derive(Debug, Clone)]
pub struct CSVRow {
    pub(crate) data: std::sync::Arc<RawCSVData>,
    pub(crate) row_index: usize,
}

impl CSVRow {
    pub fn new(data: Arc<RawCSVData>, row_index: usize) -> Self {
        CSVRow { data, row_index }
    }

    pub fn index(&self, col: usize) -> Result<CSVField, CsvError> {
        let row_start = if self.row_index == 0 {
            0
        } else {
            self.data.row_ends[self.row_index - 1]
        };
        let row_end = self.data.row_ends[self.row_index];
        let ncols = row_end - row_start;
        if col >= ncols {
            return Err(CsvError::RowTooShort(
                format!("Row too short: column index {} out of range (row has {} fields)", col, ncols)
            ));
        }
        let field_idx = row_start + col;
        Ok(CSVField::new(self.data.clone(), field_idx))
    }

    pub fn index_name(&self, name: &str) -> Result<CSVField, CsvError> {
        let idx = self.data.col_names
            .index_of(name)
            .ok_or_else(|| CsvError::ColumnNotFound(name.to_string()))?;
        self.index(idx)
    }

    pub fn size(&self) -> usize {
        let row_start = if self.row_index == 0 {
            0
        } else {
            self.data.row_ends[self.row_index - 1]
        };
        let row_end = self.data.row_ends[self.row_index];
        row_end - row_start
    }

    pub fn empty(&self) -> bool {
        self.size() == 0
    }

    pub fn byte_offset(&self) -> usize {
        let row_start_byte = if self.row_index == 0 {
            0
        } else {
            self.data.row_byte_ends[self.row_index - 1]
        };
        self.data.source_start + row_start_byte
    }

    pub fn row_byte_end(&self) -> usize {
        self.data.source_start + self.data.row_byte_ends[self.row_index]
    }

    pub fn raw_str(&self) -> String {
        let start = if self.row_index == 0 {
            0
        } else {
            self.data.row_byte_ends[self.row_index - 1]
        };
        let end = self.data.row_byte_ends[self.row_index];
        let bytes = &self.data.data[start..end];
        String::from_utf8_lossy(bytes).into_owned()
    }

    pub fn to_json(&self, subset: Option<&[String]>) -> Result<String, CsvError> {
        if self.data.col_names.names.is_empty() {
            return Ok("{}".to_string());
        }
        let col_names = &self.data.col_names.names;
        let n_cols = self.size();
        let max_cols = col_names.len().min(n_cols);
        let mut json = String::from("{");
        let mut first = true;
        if let Some(sub) = subset {
            for name in sub {
                // Exact-case lookup for JsonConverter, matching C++ behavior.
                let idx = col_names.iter().position(|c| c == name)
                    .ok_or_else(|| CsvError::ColumnNotFound(name.clone()))?;
                if idx >= self.size() {
                    continue;
                }
                let field = self.index(idx)?;
                if !first { json.push(','); }
                first = false;
                // key
                json.push('"');
                json.push_str(&json_escape(name));
                json.push('"');
                json.push(':');
                // value
                let sv = field.get_sv();
                match field.type_() {
                    DataType::CSV_INT8 | DataType::CSV_INT16 | DataType::CSV_INT32 | DataType::CSV_INT64 | DataType::CSV_DOUBLE | DataType::CSV_BIGINT => {
                        json.push_str(sv);
                    }
                    _ => {
                        json.push('"');
                        json.push_str(&json_escape(sv));
                        json.push('"');
                    }
                }
            }
        } else {
            for i in 0..max_cols {
                let field = self.index(i)?;
                if !first { json.push(','); }
                first = false;
                // key
                json.push('"');
                json.push_str(&json_escape(&col_names[i]));
                json.push('"');
                json.push(':');
                // value
                let sv = field.get_sv();
                match field.type_() {
                    DataType::CSV_INT8 | DataType::CSV_INT16 | DataType::CSV_INT32 | DataType::CSV_INT64 | DataType::CSV_DOUBLE | DataType::CSV_BIGINT => {
                        json.push_str(sv);
                    }
                    _ => {
                        json.push('"');
                        json.push_str(&json_escape(sv));
                        json.push('"');
                    }
                }
            }
        }
        json.push('}');
        Ok(json)
    }

    pub fn to_json_array(&self, subset: Option<&[String]>) -> Result<String, CsvError> {
        if self.data.col_names.names.is_empty() {
            return Ok("[]".to_string());
        }
        let col_names = &self.data.col_names.names;
        let n_cols = self.size();
        let max_cols = col_names.len().min(n_cols);
        let mut json = String::from("[");
        let mut first = true;
        if let Some(sub) = subset {
            for name in sub {
                let idx = col_names.iter().position(|c| c == name)
                    .ok_or_else(|| CsvError::ColumnNotFound(name.clone()))?;
                if idx >= self.size() {
                    continue;
                }
                let field = self.index(idx)?;
                if !first { json.push(','); }
                first = false;
                let sv = field.get_sv();
                match field.type_() {
                    DataType::CSV_INT8 | DataType::CSV_INT16 | DataType::CSV_INT32 | DataType::CSV_INT64 | DataType::CSV_DOUBLE | DataType::CSV_BIGINT => {
                        json.push_str(sv);
                    }
                    _ => {
                        json.push('"');
                        json.push_str(&json_escape(sv));
                        json.push('"');
                    }
                }
            }
        } else {
            for i in 0..max_cols {
                let field = self.index(i)?;
                if !first { json.push(','); }
                first = false;
                let sv = field.get_sv();
                match field.type_() {
                    DataType::CSV_INT8 | DataType::CSV_INT16 | DataType::CSV_INT32 | DataType::CSV_INT64 | DataType::CSV_DOUBLE | DataType::CSV_BIGINT => {
                        json.push_str(sv);
                    }
                    _ => {
                        json.push('"');
                        json.push_str(&json_escape(sv));
                        json.push('"');
                    }
                }
            }
        }
        json.push(']');
        Ok(json)
    }

    pub fn to_map(&self, subset: Option<&[String]>) -> Result<std::collections::HashMap<String, String>, CsvError> {
        let mut map = std::collections::HashMap::new();
        let n_cols = self.size();
        if let Some(sub) = subset {
            for name in sub {
                let field = self.index_name(name)?;
                map.insert(name.clone(), field.get::<String>()?);
            }
        } else {
            for i in 0..n_cols {
                let col = self.data.col_names.index(i)?.to_string();
                let field = self.index(i)?;
                map.insert(col, field.get::<String>()?);
            }
        }
        Ok(map)
    }

    pub fn get_col_names(&self) -> &[String] {
        &self.data.col_names.names
    }
}

fn json_escape(s: &str) -> String {
    let mut escaped = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '"' => { escaped.push('\\'); escaped.push('"'); }
            '\\' => { escaped.push('\\'); escaped.push('\\'); }
            '\x08' => { escaped.push('\\'); escaped.push('b'); }
            '\x0C' => { escaped.push('\\'); escaped.push('f'); }
            '\n' => { escaped.push('\\'); escaped.push('n'); }
            '\r' => { escaped.push('\\'); escaped.push('r'); }
            '\t' => { escaped.push('\\'); escaped.push('t'); }
            c if c.is_control() => {
                escaped.push_str(&format!("\\u{:04X}", c as u32));
            }
            _ => escaped.push(c),
        }
    }
    escaped
}

fn parse_date_to_epoch_ms(s: &str) -> Option<u64> {
    let s = s.trim();
    let (date_part, time_part) = s.split_once('T')?;
    let mut date_parts = date_part.split('-');
    let year: i32 = date_parts.next()?.parse().ok()?;
    let month: u32 = date_parts.next()?.parse().ok()?;
    let day: u32 = date_parts.next()?.parse().ok()?;
    let time_part = time_part.trim_end_matches('Z');
    let mut time_parts = time_part.split(':');
    let hour: u32 = time_parts.next()?.parse().ok()?;
    let min: u32 = time_parts.next()?.parse().ok()?;
    let sec_str = time_parts.next()?;
    let (sec_str, millis) = if let Some((sec_str, frac)) = sec_str.split_once('.') {
        let frac = format!("{:.3}", frac.parse::<f64>().ok()? / 1e3);
        let millis: u32 = frac.trim_start_matches('0').parse().unwrap_or(0).min(999);
        (sec_str, millis)
    } else {
        (sec_str, 0u32)
    };
    let sec: u32 = sec_str.parse().ok()?;
    fn days_from_epoch(y: i32, m: u32, d: u32) -> i64 {
        let y = y as i64;
        let m = m as i64;
        let d = d as i64;
        let m = if m <= 2 { m + 9 } else { m - 3 };
        let y = if m <= 2 { y - 1 } else { y };
        let era = (if y >= 0 { y } else { y - 399 }) / 400;
        let yoe = y - era * 400;
        let doy = (153 * (m + 1) / 5 - 1) + d;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        era * 146097 + doe - 719468
    }
    let days = days_from_epoch(year, month, day);
    let total_seconds = days as u64 * 86400 + hour as u64 * 3600 + min as u64 * 60 + sec as u64;
    Some(total_seconds * 1000 + millis as u64)
}

// CSVField
#[derive(Clone, Debug)]
pub enum FieldScalar {
    Integer(i64),
    Float(f64),
    Bool(bool),
    Timestamp(u64),
    BigInt(i128),
    Null,
    String(String),
}

#[derive(Clone, Debug)]
pub struct CSVField {
    data: Arc<RawCSVData>,
    field_idx: usize,
    scalar: RefCell<Option<FieldScalar>>,
    type_: Cell<Option<DataType>>,
}

impl CSVField {
    pub(crate) fn new(data: Arc<RawCSVData>, field_idx: usize) -> Self {
        CSVField { data, field_idx, scalar: RefCell::new(None), type_: Cell::new(None) }
    }

    fn raw_sv(&self) -> &str {
        let field = &self.data.fields[self.field_idx];
        let realized_bytes: &[u8];
        if field.is_realized {
            realized_bytes = self.data.quote_arena.view(field.start, field.length);
        } else {
            realized_bytes = &self.data.data[field.start..field.start + field.length];
        }
        let ws = &self.data.ws_flags;
        let start = realized_bytes.iter().position(|&b| !ws[b as usize]);
        let end = realized_bytes.iter().rposition(|&b| !ws[b as usize]);
        match (start, end) {
            (Some(s), Some(e)) => std::str::from_utf8(&realized_bytes[s..=e]).unwrap_or(""),
            _ => "",
        }
    }

    fn ensure_classified(&self) {
        if self.type_.get().is_some() { return; }

        if let Some(scalars) = &self.data.field_scalars {
            if let Some(known) = scalars.get(self.field_idx).cloned() {
                let dt = match &known {
                    FieldScalar::Null => DataType::CSV_NULL,
                    FieldScalar::Integer(_) => {
                        // determine width
                        if let FieldScalar::Integer(val) = known {
                            if val >= i8::MIN as i64 && val <= i8::MAX as i64 { DataType::CSV_INT8 }
                            else if val >= i16::MIN as i64 && val <= i16::MAX as i64 { DataType::CSV_INT16 }
                            else if val >= i32::MIN as i64 && val <= i32::MAX as i64 { DataType::CSV_INT32 }
                            else { DataType::CSV_INT64 }
                        } else { unreachable!() }
                    },
                    FieldScalar::BigInt(_) => DataType::CSV_BIGINT,
                    FieldScalar::Float(_) => DataType::CSV_DOUBLE,
                    FieldScalar::Bool(_) => DataType::CSV_BOOL,
                    FieldScalar::Timestamp(_) => DataType::CSV_TIMESTAMP,
                    FieldScalar::String(_) => DataType::CSV_STRING,
                };
                self.type_.set(Some(dt));
                *self.scalar.borrow_mut() = Some(known);
                return;
            }
        }

        let sv = self.raw_sv();
        if sv.is_empty() {
            self.type_.set(Some(DataType::CSV_NULL));
            *self.scalar.borrow_mut() = None;
            return;
        }
        // Try integer
        if let Ok(val) = sv.parse::<i64>() {
            let dt = if val >= i8::MIN as i64 && val <= i8::MAX as i64 { DataType::CSV_INT8 }
                else if val >= i16::MIN as i64 && val <= i16::MAX as i64 { DataType::CSV_INT16 }
                else if val >= i32::MIN as i64 && val <= i32::MAX as i64 { DataType::CSV_INT32 }
                else { DataType::CSV_INT64 };
            self.type_.set(Some(dt));
            *self.scalar.borrow_mut() = Some(FieldScalar::Integer(val));
            return;
        }
        if let Ok(val) = sv.parse::<i128>() {
            self.type_.set(Some(DataType::CSV_BIGINT));
            *self.scalar.borrow_mut() = Some(FieldScalar::BigInt(val));
            return;
        }
        if let Ok(val) = sv.parse::<f64>() {
            self.type_.set(Some(DataType::CSV_DOUBLE));
            *self.scalar.borrow_mut() = Some(FieldScalar::Float(val));
            return;
        }
        if sv.eq_ignore_ascii_case("true") {
        self.type_.set(Some(DataType::CSV_BOOL));
        *self.scalar.borrow_mut() = Some(FieldScalar::Bool(true));
            return;
        }
        if sv.eq_ignore_ascii_case("false") {
        self.type_.set(Some(DataType::CSV_BOOL));
        *self.scalar.borrow_mut() = Some(FieldScalar::Bool(false));
            return;
        }
        if let Some(ts) = parse_date_to_epoch_ms(sv) {
            self.type_.set(Some(DataType::CSV_TIMESTAMP));
            *self.scalar.borrow_mut() = Some(FieldScalar::Timestamp(ts));
            return;
        }
        // fallback string
        self.type_.set(Some(DataType::CSV_STRING));
        *self.scalar.borrow_mut() = Some(FieldScalar::String(sv.to_string()));
    }

    pub fn get_sv(&self) -> &str { self.raw_sv() }

    pub fn type_(&self) -> DataType {
        self.ensure_classified();
        self.type_.get().unwrap()
    }

    pub fn get<T: crate::FromCSVField>(&self) -> Result<T, CsvError> {
        self.ensure_classified();
        T::from_csv_field(self).map_err(|e| CsvError::Conversion(e))
    }

    pub fn try_get<T: crate::TryFromCSVField>(&self, out: &mut T) -> bool {
        self.ensure_classified();
        T::try_from_csv_field(self, out)
    }

    pub fn as_<T: crate::FromCSVField>(&self) -> Result<T, CsvConversionError> {
        self.ensure_classified();
        T::from_csv_field(self)
    }

    pub fn is_null(&self) -> bool { self.type_() == DataType::CSV_NULL }
    pub fn is_str(&self) -> bool { self.type_() == DataType::CSV_STRING }
    pub fn is_num(&self) -> bool {
        matches!(self.type_(), DataType::CSV_INT8 | DataType::CSV_INT16 | DataType::CSV_INT32 | DataType::CSV_INT64 | DataType::CSV_DOUBLE | DataType::CSV_BIGINT)
    }
    pub fn is_int(&self) -> bool {
        matches!(self.type_(), DataType::CSV_INT8 | DataType::CSV_INT16 | DataType::CSV_INT32 | DataType::CSV_INT64)
    }
    pub fn is_float(&self) -> bool { self.type_() == DataType::CSV_DOUBLE }
    pub fn is_bool(&self) -> bool { self.type_() == DataType::CSV_BOOL }
    pub fn is_timestamp(&self) -> bool { self.type_() == DataType::CSV_TIMESTAMP }

    // scalar accessor for conversion traits
    pub(crate) fn scalar_value(&self) -> Option<FieldScalar> {
        self.scalar.borrow().clone()
    }

    pub fn try_parse_hex<T: HexIntegral + HexIntegralBounds>(&self, out: &mut T) -> bool {
        let sv = self.raw_sv();
        let s = if sv.len() >= 2 && sv.as_bytes()[0] == b'0' && (sv.as_bytes()[1] == b'x' || sv.as_bytes()[1] == b'X') {
            &sv[2..]
        } else {
            sv
        };
        if s.is_empty() {
            return false;
        }
        let (sign, digits) = if s.starts_with('-') {
            (-1i128, &s[1..])
        } else if s.starts_with('+') {
            (1i128, &s[1..])
        } else {
            (1i128, s)
        };
        if digits.is_empty() {
            return false;
        }
        let magnitude = match i128::from_str_radix(digits, 16) {
            Ok(v) => v,
            Err(_) => return false,
        };
        let parsed = sign * magnitude;
        if parsed < T::min_i128() || parsed > T::max_i128() {
            return false;
        }
        *out = T::checked_from_i128(parsed);
        true
    }



    pub fn try_parse_decimal(&self, decimal_symbol: char) -> Option<f64> {
        self.ensure_classified();
        let sv = self.raw_sv();
        // If field is empty or NULL, no parsing
        if sv.is_empty() || self.type_.get() == Some(DataType::CSV_NULL) {
            return None;
        }
        let current_type = self.type_.get().unwrap_or(DataType::CSV_STRING);
        // Integral types: return cached integer value as f64 (C++ does the same).
        if current_type == DataType::CSV_INT8 || current_type == DataType::CSV_INT16 || current_type == DataType::CSV_INT32 || current_type == DataType::CSV_INT64 {
            if let Some(scalar) = self.scalar.borrow().as_ref() {
                if let FieldScalar::Integer(val) = scalar {
                    return Some(*val as f64);
                }
            }
            return None;
        }
        // BIGINT: return cached BigInt value as f64 (C++ returns long double).
        if current_type == DataType::CSV_BIGINT {
            if let Some(scalar) = self.scalar.borrow().as_ref() {
                if let FieldScalar::BigInt(val) = scalar {
                    return Some(*val as f64);
                }
            }
            return None;
        }
        // DOUBLE, STRING, or UNKNOWN: attempt re-parse with decimal_symbol.
        if current_type == DataType::CSV_DOUBLE || current_type == DataType::CSV_STRING || self.type_.get().is_none() {
            let normalized = if decimal_symbol == '.' {
                sv.to_string()
            } else {
                // Only replace if the string actually contains the decimal_symbol.
                // C++ parse_float expects the number to use decimal_symbol if it's not '.'.
                if sv.contains(decimal_symbol) {
                    sv.replace(decimal_symbol, ".")
                } else {
                    // No decimal symbol, treat as parse failure.
                    if current_type == DataType::CSV_DOUBLE {
                        self.type_.set(Some(DataType::CSV_STRING));
                        *self.scalar.borrow_mut() = None;
                    }
                    return None;
                }
            };
            if let Ok(val) = normalized.parse::<f64>() {
                self.type_.set(Some(DataType::CSV_DOUBLE));
                *self.scalar.borrow_mut() = Some(FieldScalar::Float(val));
                return Some(val);
            } else {
                // On failure, downgrade DOUBLE to STRING (C++ behavior).
                if current_type == DataType::CSV_DOUBLE {
                    self.type_.set(Some(DataType::CSV_STRING));
                    *self.scalar.borrow_mut() = None;
                }
                // For STRING/UNKNOWN, keep type unchanged.
                return None;
            }
        }
        // Other types (e.g. BIGINT) return None.
        None
    }

    pub fn try_parse_timestamp_milliseconds(&self, out: &mut u64) -> bool {
        self.ensure_classified();
        match self.type_.get() {
            Some(DataType::CSV_TIMESTAMP) => {
                if let Some(FieldScalar::Timestamp(ts)) = self.scalar.borrow().as_ref() {
                    *out = *ts;
                    return true;
                }
                false
            }
            Some(DataType::CSV_INT8) | Some(DataType::CSV_INT16) | Some(DataType::CSV_INT32) | Some(DataType::CSV_INT64) => {
                if let Some(scalar) = self.scalar.borrow().as_ref() {
                    if let FieldScalar::Integer(val) = scalar {
                        if *val >= 0 {
                            *out = *val as u64;
                            return true;
                        }
                    }
                }
                false
            }
            _ => false,
        }
    }
}

impl std::cmp::PartialEq for CSVField {
    fn eq(&self, other: &Self) -> bool {
        self.raw_sv() == other.raw_sv()
    }
}

impl std::cmp::PartialEq<f64> for CSVField {
    fn eq(&self, other: &f64) -> bool {
        self.ensure_classified();
        if self.type_() == DataType::CSV_BIGINT {
            return false;
        }
        if !self.is_num() {
            return false;
        }
        let val = self.as_::<f64>().unwrap_or(0.0);
        (val - other).abs() <= 0.000001
    }
}
macro_rules! impl_partial_eq_integer {
    ($t:ty) => {
        impl std::cmp::PartialEq<$t> for CSVField {
            fn eq(&self, other: &$t) -> bool {
                self.ensure_classified();
                if self.type_() == DataType::CSV_BIGINT {
                    return false;
                }
                if !self.is_num() {
                    return false;
                }
                match self.scalar_value() {
                    Some(FieldScalar::Integer(val)) => {
                        (*other as i128) == (val as i128)
                    }
                    _ => {
                        let val = self.as_::<f64>().unwrap_or(0.0);
                        (val - *other as f64).abs() <= 0.000001
                    }
                }
            }
        }
    };
}

macro_rules! impl_partial_eq_float {
    ($t:ty) => {
        impl std::cmp::PartialEq<$t> for CSVField {
            fn eq(&self, other: &$t) -> bool {
                self.ensure_classified();
                if self.type_() == DataType::CSV_BIGINT {
                    return false;
                }
                if !self.is_num() {
                    return false;
                }
                let val = self.as_::<f64>().unwrap_or(0.0);
                (val - *other as f64).abs() <= 0.000001
            }
        }
    };
}

impl_partial_eq_float!(f32);
impl_partial_eq_integer!(i8);
impl_partial_eq_integer!(i16);
impl_partial_eq_integer!(i32);
impl_partial_eq_integer!(i64);
impl_partial_eq_integer!(u8);
impl_partial_eq_integer!(u16);
impl_partial_eq_integer!(u32);
impl_partial_eq_integer!(u64);
impl_partial_eq_integer!(usize);

// Conversion traits
pub trait FromCSVField: Sized {
    fn from_csv_field(field: &CSVField) -> Result<Self, CsvConversionError>;
}

pub trait TryFromCSVField: Sized {
    fn try_from_csv_field(field: &CSVField, out: &mut Self) -> bool;
}

impl<T: FromCSVField> TryFromCSVField for T {
    fn try_from_csv_field(field: &CSVField, out: &mut Self) -> bool {
        match T::from_csv_field(field) {
            Ok(val) => { *out = val; true }
            Err(_) => false,
        }
    }
}

pub fn is_equal(a: f64, b: f64, epsilon: f64) -> bool {
    (a - b).abs() <= epsilon
}

macro_rules! impl_from_csv_int {
    ($t:ty) => {
        impl FromCSVField for $t {
            fn from_csv_field(field: &CSVField) -> Result<Self, CsvConversionError> {
                match field.scalar_value() {
                    Some(FieldScalar::Float(_)) => Err(CsvConversionError::FloatToInt),
                    Some(FieldScalar::BigInt(_)) => Err(CsvConversionError::Overflow),
                    Some(FieldScalar::Integer(val)) => {
                        if val < (<$t>::MIN as i64) || val > (<$t>::MAX as i64) {
                            Err(CsvConversionError::Overflow)
                        } else {
                            Ok(val as $t)
                        }
                    }
                    _ => Err(CsvConversionError::NotANumber),
                }
            }
        }
    };
}

macro_rules! impl_from_csv_uint {
    ($t:ty) => {
        impl FromCSVField for $t {
            fn from_csv_field(field: &CSVField) -> Result<Self, CsvConversionError> {
                match field.scalar_value() {
                    Some(FieldScalar::Float(_)) => Err(CsvConversionError::FloatToInt),
                    Some(FieldScalar::BigInt(_)) => Err(CsvConversionError::Overflow),
                    Some(FieldScalar::Integer(val)) => {
                        if val < 0 {
                            Err(CsvConversionError::NegativeToUnsigned)
                        } else if (val as u128) > (<$t>::MAX as u128) {
                            Err(CsvConversionError::Overflow)
                        } else {
                            Ok(val as $t)
                        }
                    }
                    _ => Err(CsvConversionError::NotANumber),
                }
            }
        }
    };
}

impl_from_csv_int!(i8);
impl_from_csv_int!(i16);
impl_from_csv_int!(i32);
impl_from_csv_int!(i64);
impl_from_csv_uint!(u8);
impl_from_csv_uint!(u16);
impl_from_csv_uint!(u32);
impl_from_csv_uint!(u64);

impl FromCSVField for f32 {
    fn from_csv_field(field: &CSVField) -> Result<Self, CsvConversionError> {
        match field.scalar_value() {
            Some(FieldScalar::Integer(val)) => Ok(val as f32),
            Some(FieldScalar::Float(val)) => Ok(val as f32),
            Some(FieldScalar::BigInt(_)) => Err(CsvConversionError::Overflow),
            _ => Err(CsvConversionError::NotANumber),
        }
    }
}

impl FromCSVField for f64 {
    fn from_csv_field(field: &CSVField) -> Result<Self, CsvConversionError> {
        match field.scalar_value() {
            Some(FieldScalar::Integer(val)) => Ok(val as f64),
            Some(FieldScalar::Float(val)) => Ok(val),
            Some(FieldScalar::BigInt(_)) => Err(CsvConversionError::Overflow),
            _ => Err(CsvConversionError::NotANumber),
        }
    }
}

impl FromCSVField for String {
    fn from_csv_field(field: &CSVField) -> Result<Self, CsvConversionError> {
        Ok(field.get_sv().to_string())
    }
}

impl FromCSVField for bool {
    fn from_csv_field(field: &CSVField) -> Result<Self, CsvConversionError> {
        match field.scalar_value() {
            Some(FieldScalar::Bool(val)) => Ok(val),
            _ => Err(CsvConversionError::NotANumber),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_try_parse_decimal_double_reparse() {
        // Field "2.718" will be classified as CSV_DOUBLE
        let mut reader = crate::utility::parse_no_header("2.718\n").expect("parse");
        let row = reader.read_row().expect("read_row").expect("row exists");
        let field = row.index(0).expect("field");
        // First parse with '.' should succeed
        assert!(field.try_parse_decimal('.').is_some());
        assert_eq!(field.type_(), DataType::CSV_DOUBLE);
        // Second parse with ',' should fail and downgrade to STRING
        assert!(field.try_parse_decimal(',').is_none());
        assert_eq!(field.type_(), DataType::CSV_STRING);
        // String content preserved
        assert_eq!(field.get_sv(), "2.718");
    }

    #[test]
    fn test_try_parse_decimal_integer() {
        let mut reader = crate::utility::parse_no_header("42\n").expect("parse");
        let row = reader.read_row().expect("read_row").expect("row exists");
        let field = row.index(0).expect("field");
        assert_eq!(field.try_parse_decimal('.'), Some(42.0));
    }
}
