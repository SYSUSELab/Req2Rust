#![allow(missing_docs, non_snake_case, non_camel_case_types, non_upper_case_globals, dead_code, unused_imports, unused_variables, unused_mut)]

// crate root: declares public modules, re-exports key types, defines base enums (DataType, VariableColumnPolicy, ColumnNamePolicy).


// unit_id: unit.rust.lib.datatype
// description: 定义跨crate使用的字段标量类型枚举。变体覆盖空值、字符串、8/16/32/64位整数、大整数、双精度浮点、布尔和时间戳，供CSVField分类和转换使用。各变体命名适应Rust CamelCase风格，派生常用trait以支持模式匹配、散列和比较。
// requirements_refs: requirements://csv-parser/files/include_csv_hpp
// BEGIN GENERATED BODY unit.rust.lib.datatype
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DataType {
    CSV_NULL,
    CSV_STRING,
    CSV_INT8,
    CSV_INT16,
    CSV_INT32,
    CSV_INT64,
    CSV_BIGINT,
    CSV_DOUBLE,
    CSV_BOOL,
    CSV_TIMESTAMP,
}
// END GENERATED BODY unit.rust.lib.datatype

// unit_id: unit.rust.lib.variable_column_policy
// description: 定义可变列数策略枚举，控制解析器如何处理列数与多数行不同的行。变体：IgnoreRow（默认，丢弃不匹配行），Keep（保留所有行），KeepNonEmpty（仅保留非空不匹配行），Throw（遇到不匹配行抛出错误）。提供Default实现以匹配原始默认行为。
// requirements_refs: requirements://csv-parser/files/include_csv_hpp
// BEGIN GENERATED BODY unit.rust.lib.variable_column_policy
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VariableColumnPolicy {
    /// Drop rows with mismatched column counts (default).
    IgnoreRow,
    /// Keep all rows regardless of column count mismatch.
    Keep,
    /// Keep only non-empty rows with mismatched column counts.
    KeepNonEmpty,
    /// Throw an error when encountering a row with deviating column count.
    Throw,
}

impl Default for VariableColumnPolicy {
    fn default() -> Self {
        VariableColumnPolicy::IgnoreRow
    }
}
// END GENERATED BODY unit.rust.lib.variable_column_policy

// unit_id: unit.rust.lib.column_name_policy
// description: 定义列名查找时的大小写敏感性策略。变体：Exact（默认，严格大小写匹配），CaseInsensitive（忽略大小写）。实现Default以初始为Exact，与原始库行为一致。
// requirements_refs: requirements://csv-parser/files/include_csv_hpp
// BEGIN GENERATED BODY unit.rust.lib.column_name_policy
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColumnNamePolicy {
    Exact,
    CaseInsensitive,
}

impl Default for ColumnNamePolicy {
    fn default() -> Self {
        ColumnNamePolicy::Exact
    }
}
// END GENERATED BODY unit.rust.lib.column_name_policy

// unit_id: unit.rust.lib.re_exports
// description: 声明所有子模块并重新导出关键公共类型，提供扁平化的crate公共接口。外部用户可通过crate root直接访问CSVReader, CSVWriter, DataFrame等核心类型。模块声明对应src/下的各源文件，re‑exports聚合分散在各模块中的公共符号。
// requirements_refs: requirements://csv-parser/files/include_csv_hpp
// BEGIN GENERATED BODY unit.rust.lib.re_exports
pub use error::CsvError;
pub use error::CsvConversionError;
pub use format::CSVFormat;
pub use col_names::ColNames;
pub use row::CSVRow;
pub use row::CSVField;
pub use reader::CSVReader;
pub use writer::CSVWriter;
pub use dataframe::DataFrame;
pub use dataframe::DataFrameRow;
pub use dataframe::DataFrameCell;
pub use dataframe::DuplicateKeyPolicy;
pub use parser::ParserDFAState;
pub use parser::RawCSVData;
pub use guess::CSVGuessResult;
pub use utility::parse;
pub use utility::parse_no_header;
pub use utility::parse_static;
pub use utility::get_file_info;
pub use utility::get_col_names;
pub use utility::csv_data_types;
// END GENERATED BODY unit.rust.lib.re_exports

#[path = "col_names.rs"]
pub mod col_names;
pub use col_names::*;

#[path = "dataframe.rs"]
pub mod dataframe;
pub use dataframe::*;

#[path = "error.rs"]
pub mod error;
pub use error::*;

#[path = "format.rs"]
pub mod format;
pub use format::*;

#[path = "guess.rs"]
pub mod guess;
pub use guess::*;

#[path = "parser.rs"]
pub mod parser;
pub use parser::*;

#[path = "reader.rs"]
pub mod reader;
pub use reader::*;

#[path = "row.rs"]
pub mod row;
pub use row::*;

#[path = "utility.rs"]
pub mod utility;
pub use utility::*;

#[path = "parallel_state.rs"]
pub mod parallel_state;
pub use parallel_state::*;

#[path = "writer.rs"]
pub mod writer;
pub use writer::*;

pub trait DataFrameExecutor<K> {
    fn execute(&self, row: &crate::DataFrameRow<'_, K>) -> Result<(), crate::CsvError> {
        Ok(())
    }
    fn parallel_for(&self, task_count: usize, f: &dyn Fn(usize)) -> Result<(), crate::CsvError>;
}

