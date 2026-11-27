pub use crate::*;

// Implement CSVFormat builder with validation (char overlap, chunk size), header/column name interactions, threading flags.

use crate::error::{CsvError, CsvConversionError};
use crate::{VariableColumnPolicy, ColumnNamePolicy};
use std::result::Result;


// unit_id: unit.rust.format.csv_format_struct
// description: 定义 CSVFormat 结构体，封装所有 CSV 解析配置参数。字段均为私有，仅通过 builder 方法修改。包含两个额外的私有互斥标志 header_explicitly_set 和 col_names_explicitly_set，用于正确实现 header_row 和 column_names 的相互覆盖。提供 Default 实现以设置合理的初始值。
// requirements_refs: requirements://csv-parser/files/include_internal_csv_format_hpp
// BEGIN GENERATED BODY unit.rust.format.csv_format_struct
#[derive(Clone)]
pub struct CSVFormat {
    pub delimiter: Option<char>,
    pub possible_delimiters: Vec<char>,
    pub trim_chars: Vec<char>,
    pub quote_char: char,
    pub no_quote: bool,
    pub col_names: Vec<String>,
    pub header: i32,
    pub header_explicitly_set: bool,
    pub col_names_explicitly_set: bool,
    pub variable_column_policy: VariableColumnPolicy,
    pub column_name_policy: ColumnNamePolicy,
    pub chunk_size: usize,
    pub threading: bool,
    pub speculative_parallel_threads: usize,
    pub speculative_parallel_min_bytes: usize,
    pub eager_field_classification: bool,
}

impl Default for CSVFormat {
    fn default() -> Self {
        CSVFormat {
            delimiter: None,
            possible_delimiters: vec![','],
            trim_chars: vec![],
            quote_char: '"',
            no_quote: false,
            col_names: vec![],
            header: 0,
            header_explicitly_set: false,
            col_names_explicitly_set: false,
            variable_column_policy: VariableColumnPolicy::IgnoreRow,
            column_name_policy: ColumnNamePolicy::Exact,
            chunk_size: 10_000_000,
            threading: true,
            speculative_parallel_threads: 0,
            speculative_parallel_min_bytes: 52_428_800,
            eager_field_classification: false,
        }
    }
}
// END GENERATED BODY unit.rust.format.csv_format_struct

// unit_id: unit.rust.format.assert_no_char_overlap
// description: 验证分隔符、引号和修剪字符之间没有重叠。如果任何字符出现在多个集合中，返回 CsvError::CharOverlap 并提供冲突字符列表。
// BEGIN GENERATED BODY unit.rust.format.assert_no_char_overlap
fn assert_no_char_overlap(delimiters: &[char], quote: char, trim: &[char]) -> Result<(), crate::error::CsvError> {
    use std::collections::HashSet;
    let trim_set: HashSet<_> = trim.iter().cloned().collect();
    let delim_set: HashSet<_> = delimiters.iter().cloned().collect();
    let mut offending_set = HashSet::new();
    for &c in &delim_set {
        if trim_set.contains(&c) {
            offending_set.insert(c);
        }
    }
    if delim_set.contains(&quote) || trim_set.contains(&quote) {
        offending_set.insert(quote);
    }
    if offending_set.is_empty() {
        Ok(())
    } else {
        let offenders: Vec<char> = offending_set.into_iter().collect();
        Err(crate::error::CsvError::CharOverlap { offending: offenders })
    }
}
// END GENERATED BODY unit.rust.format.assert_no_char_overlap

// unit_id: unit.rust.format.validate_chunk_size
// description: 验证 chunk 大小在允许范围内 [500 KB, u32::MAX]。若不在范围内，返回 CsvError::InvalidChunkSize。
// BEGIN GENERATED BODY unit.rust.format.validate_chunk_size
fn validate_chunk_size(size: usize) -> Result<(), crate::error::CsvError> {
    const CSV_CHUNK_SIZE_FLOOR: usize = 500 * 1024; // 500KB
    const CSV_CHUNK_SIZE_MAX: usize = u32::MAX as usize;
    if size < CSV_CHUNK_SIZE_FLOOR || size > CSV_CHUNK_SIZE_MAX {
        Err(crate::error::CsvError::InvalidChunkSize {
            min: CSV_CHUNK_SIZE_FLOOR,
            max: CSV_CHUNK_SIZE_MAX,
            got: size,
        })
    } else {
        Ok(())
    }
}
// END GENERATED BODY unit.rust.format.validate_chunk_size

// unit_id: unit.rust.format.builder_methods
// description: 实现 CSVFormat 的所有 builder 方法，提供流畅的 API 用于配置解析参数。包括字符设置（delimiter, trim, quote）及其重叠检查，头部/列名互斥，变量列策略，列名查找策略，chunk 大小验证，线程和 speculative 并行设置，以及预设工厂 guess_csv。所有字符设置方法返回 Result<&mut Self, CsvError> 以传播重叠错误，chunk_size 返回 Result<&mut Self, CsvError> 以传播范围错误，其他方法返回 &mut Self。
// calls: unit.rust.format.assert_no_char_overlap, unit.rust.format.validate_chunk_size
// requirements_refs: requirements://csv-parser/files/include_internal_csv_format_hpp
// BEGIN GENERATED BODY unit.rust.format.builder_methods
impl CSVFormat {
    pub fn delimiter(&mut self, c: char) -> Result<&mut Self, crate::CsvError> {
        self.delimiter = Some(c);
        self.possible_delimiters = vec![c];
        assert_no_char_overlap(&self.possible_delimiters, self.quote_char, &self.trim_chars)?;
        Ok(self)
    }

    pub fn delimiter_vec(&mut self, delims: &[char]) -> Result<&mut Self, crate::CsvError> {
        self.delimiter = None;
        self.possible_delimiters = delims.to_vec();
        assert_no_char_overlap(&self.possible_delimiters, self.quote_char, &self.trim_chars)?;
        Ok(self)
    }

    pub fn trim(&mut self, chars: &[char]) -> Result<&mut Self, crate::CsvError> {
        self.trim_chars = chars.to_vec();
        assert_no_char_overlap(&self.possible_delimiters, self.quote_char, &self.trim_chars)?;
        Ok(self)
    }

    pub fn quote(&mut self, c: char) -> Result<&mut Self, crate::CsvError> {
        self.quote_char = c;
        self.no_quote = false;
        assert_no_char_overlap(&self.possible_delimiters, self.quote_char, &self.trim_chars)?;
        Ok(self)
    }

    pub fn column_names(&mut self, names: Vec<String>) -> &mut Self {
        self.col_names = names;
        self.header = -1;
        self.col_names_explicitly_set = true;
        self
    }

    pub fn header_row(&mut self, row: i32) -> &mut Self {
        if row < 0 {
            self.variable_column_policy = crate::VariableColumnPolicy::Keep;
        }
        self.header = row;
        self.header_explicitly_set = true;
        self.col_names.clear();
        self.col_names_explicitly_set = false;
        self
    }

    pub fn no_header(&mut self) -> &mut Self {
        self.header_row(-1)
    }

    pub fn variable_columns(&mut self, policy: crate::VariableColumnPolicy) -> &mut Self {
        self.variable_column_policy = policy;
        self
    }

    pub fn column_name_policy(&mut self, policy: crate::ColumnNamePolicy) -> &mut Self {
        self.column_name_policy = policy;
        self
    }

    pub fn set_chunk_size(&mut self, size: usize) -> Result<&mut Self, crate::CsvError> {
        validate_chunk_size(size)?;
        self.chunk_size = size;
        Ok(self)
    }

    pub fn set_threading(&mut self, enabled: bool) -> &mut Self {
        self.threading = enabled;
        self
    }

    /// Set the worker count used by speculative parallel parsing.
    /// A value of 0 means "choose automatically" when the reader is created (using
    /// `std::thread::available_parallelism()`, falling back to 1).
    pub fn speculative_parallel_threads(&mut self, n: usize) -> &mut Self {
        self.speculative_parallel_threads = n;
        self
    }

    pub fn speculative_parallel_min_bytes(&mut self, bytes: usize) -> &mut Self {
        self.speculative_parallel_min_bytes = bytes;
        self
    }

    pub fn eager_field_classification(&mut self, enabled: bool) -> &mut Self {
        self.eager_field_classification = enabled;
        self
    }

    pub fn guess_csv() -> Self {
        let mut fmt = CSVFormat::default();
        fmt.possible_delimiters = vec![',', '|', '\t', ';', '^'];
        fmt.quote_char = '"';
        fmt.header = 0;
        fmt.header_explicitly_set = false;
        fmt
    }

    /// Returns the chunk size.
    pub fn chunk_size(&self) -> usize {
        self.chunk_size
    }

    /// Returns whether threading is enabled.
    pub fn threading(&self) -> bool {
        self.threading
    }
}
// END GENERATED BODY unit.rust.format.builder_methods
