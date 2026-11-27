pub use crate::*;

// Provide convenience functions (parse, parse_no_header, parse_unsafe), user-defined literals equivalents, and utility inspectors (get_file_info, get_col_names).

use std::fs;
use std::io::{self, Read};
use std::sync::Arc;
use crate::reader::CSVReader;
use crate::format::CSVFormat;
use crate::row::CSVRow;
use crate::col_names::ColNames;
use crate::error::CsvError;
use crate::dataframe::{DataFrame, ColumnView};
use crate::DataFrameExecutor;
use std::collections::HashMap;


// unit_id: unit.rust.utility.csvfileinfo
// description: 定义 get_file_info 返回的文件信息结构体，包含文件名、列名、分隔符、行数、列数、解析工作线程数和猜测诊断信息。
// requirements_refs: requirements://csv-parser/files/include_internal_csv_utility_hpp
// BEGIN GENERATED BODY unit.rust.utility.csvfileinfo
pub struct CSVFileInfo {
    pub filename: String,
    pub col_names: Vec<String>,
    pub delim: char,
    pub n_rows: usize,
    pub n_cols: usize,
    pub parse_worker_count: usize,
    pub speculative_diagnostics: String,
}
// END GENERATED BODY unit.rust.utility.csvfileinfo

// unit_id: unit.rust.utility.read_file_head
// description: 内部辅助函数：打开指定文件，读取最多 500KB 的内容并返回 UTF-8 字符串。用于 get_col_names 获取文件头部数据。
// BEGIN GENERATED BODY unit.rust.utility.read_file_head
fn read_file_head(filename: &str) -> Result<String, CsvError> {
    use std::io::Read;
    let max_size = 500 * 1024;
    let mut file = std::fs::File::open(filename)
        .map_err(|e| CsvError::CannotOpenFile(format!("{}: {}", filename, e)))?;
    let mut buffer = Vec::new();
    file.take(max_size as u64)
        .read_to_end(&mut buffer)
        .map_err(|e| CsvError::CannotOpenFile(format!("Failed to read file: {}", e)))?;
    String::from_utf8(buffer)
        .map_err(|e| CsvError::CannotOpenFile(format!("Invalid UTF-8 in {}: {}", filename, e)))
}
// END GENERATED BODY unit.rust.utility.read_file_head

// unit_id: unit.rust.utility.parse
// description: 安全解析函数：将输入字符串内容复制到内部缓冲区，创建一个拥有所有权的流，然后构造 CSVReader。若未提供 format，则让 CSVReader 自动猜测格式。返回的 CSVReader 不依赖原始输入，调用方可立即释放或重用原始内存。可能因内存分配失败或格式构建错误返回 CsvError。
// requirements_refs: requirements://csv-parser/files/include_internal_csv_utility_hpp
// BEGIN GENERATED BODY unit.rust.utility.parse
pub fn parse(input: &str, format: Option<CSVFormat>) -> Result<CSVReader, CsvError> {
    let bytes = input.as_bytes().to_vec();
    let cursor = std::io::Cursor::new(bytes);
    let stream: Box<dyn std::io::Read + Send> = Box::new(cursor);
    CSVReader::new_from_stream(stream, format)
}
// END GENERATED BODY unit.rust.utility.parse

// unit_id: unit.rust.utility.parse_static
/// Parses CSV input from a static string without copying, using the original input's memory.
/// Safe because the input has static lifetime.
// BEGIN GENERATED BODY unit.rust.utility.parse_static
pub fn parse_static(input: &'static str, format: Option<CSVFormat>) -> Result<CSVReader, CsvError> {
    let bytes: &'static [u8] = input.as_bytes();
    let cursor = std::io::Cursor::new(bytes);
    let stream: Box<dyn std::io::Read + Send> = Box::new(cursor);
    CSVReader::new_from_stream(stream, format)
}
// END GENERATED BODY unit.rust.utility.parse_static

// unit_id: unit.rust.utility.parse_no_header
// description: 便捷解析函数：假设输入没有标题行。内部创建一个默认 CSVFormat，设置 header_row 为 -1，然后委托给 parse 安全复制解析。返回的 CSVReader 已配置为无标题行，可能使用生成的列名。
// calls: unit.rust.utility.parse
// requirements_refs: requirements://csv-parser/files/include_internal_csv_utility_hpp
// BEGIN GENERATED BODY unit.rust.utility.parse_no_header
pub fn parse_no_header(input: &str) -> Result<CSVReader, CsvError> {
    let mut fmt = CSVFormat::default();
    fmt.header_row(-1);
    parse(input, Some(fmt))
}
// END GENERATED BODY unit.rust.utility.parse_no_header

// unit_id: unit.rust.utility.get_col_names
// description: 获取 CSV 文件的列名。通过读取文件前 500KB 头部数据并使用 parse_unsafe 临时解析，不读取整个文件。若 format 为 None，则自动猜测。返回列名向量。如果文件打开失败或解析错误，返回 CsvError。
// calls: unit.rust.utility.read_file_head, unit.rust.utility.parse_unsafe
// requirements_refs: requirements://csv-parser/files/include_internal_csv_utility_hpp
// BEGIN GENERATED BODY unit.rust.utility.get_col_names
pub fn get_col_names(filename: &str, format: Option<CSVFormat>) -> Result<Vec<String>, CsvError> {
    let head = read_file_head(filename)?;
    let reader = parse(head.as_str(), format)?;
    let col_names = reader.get_col_names().to_vec();
    Ok(col_names)
}
// END GENERATED BODY unit.rust.utility.get_col_names

// unit_id: unit.rust.utility.get_file_info
// description: 获取 CSV 文件的元数据信息：打开文件，使用自动猜测格式创建 CSVReader，完全消费所有行以收集统计信息，然后组装 CSVFileInfo 返回。不保留行数据。可能因文件无法打开、解析错误等返回 CsvError。
// requirements_refs: requirements://csv-parser/files/include_internal_csv_utility_hpp
// BEGIN GENERATED BODY unit.rust.utility.get_file_info
pub fn get_file_info(filename: &str) -> Result<CSVFileInfo, CsvError> {
    let mut reader = crate::reader::CSVReader::new(filename, None)?;
    let mut buffer = Vec::new();
    loop {
        let has_more = reader.read_chunk(&mut buffer, 50000)?;
        if !has_more {
            break;
        }
        buffer.clear();
    }
    let n_rows = reader.n_rows();
    let col_names: Vec<String> = reader.get_col_names().to_vec();
    let n_cols = col_names.len();
    let delim = reader.format().delimiter.unwrap_or(',');
    let parse_worker_count = reader.parse_worker_count();
    let speculative_diagnostics = reader.speculative_diagnostics().to_string();
    Ok(CSVFileInfo {
        filename: filename.to_string(),
        col_names,
        delim,
        n_rows,
        n_cols,
        parse_worker_count,
        speculative_diagnostics,
    })
}
// END GENERATED BODY unit.rust.utility.get_file_info

// unit_id: unit.rust.utility.csv_data_types
pub fn csv_data_types(reader: &mut CSVReader) -> Result<HashMap<String, DataType>, CsvError> {
    let col_names = reader.get_col_names().to_vec();
    let n_cols = col_names.len();
    if n_cols == 0 {
        return Ok(HashMap::new());
    }
    let mut column_types: Vec<Option<DataType>> = vec![None; n_cols];
    loop {
        match reader.read_row()? {
            Some(row) => {
                for i in 0..n_cols {
                    let field = row.index(i)?;
                    let ft = field.type_();
                    column_types[i] = Some(match column_types[i] {
                        Some(c) => widest_type(c, ft),
                        None => ft,
                    });
                }
            }
            None => break,
        }
    }
    let mut map = HashMap::new();
    for i in 0..n_cols {
        let t = column_types[i].unwrap_or(DataType::CSV_DOUBLE);
        map.insert(col_names[i].clone(), t);
    }
    Ok(map)
}

fn widest_type(a: DataType, b: DataType) -> DataType {
    fn prec(t: DataType) -> u32 {
        match t {
            DataType::CSV_STRING => 9,
            DataType::CSV_INT64 => 8,
            DataType::CSV_INT32 => 7,
            DataType::CSV_INT16 => 6,
            DataType::CSV_INT8 => 5,
            DataType::CSV_BOOL => 4,
            DataType::CSV_TIMESTAMP => 3,
            DataType::CSV_NULL => 2,
            DataType::CSV_DOUBLE => 1,
            _ => 0,
        }
    }
    if prec(a) >= prec(b) { a } else { b }
}

// unit_id: unit.rust.utility.chunk_parallel_apply
/// free function: reads chunks from reader, builds temporary DataFrames,
/// and calls column_parallel_apply on each chunk.
pub fn chunk_parallel_apply<K, F, S>(
    reader: &mut CSVReader,
    exec: &dyn DataFrameExecutor<K>,
    states: &mut [S],
    f: F,
    chunk_size: usize,
) -> Result<(), CsvError>
where
    F: Fn(ColumnView<'_>, &mut S) + Sync + Clone,
{
    if chunk_size == 0 {
        return Err(CsvError::Other("chunk_parallel_apply requires a non-zero chunk size".into()));
    }
    let col_names = reader.col_names_ptr();
    loop {
        let mut chunk_rows = Vec::new();
        let has_more = reader.read_chunk(&mut chunk_rows, chunk_size)?;
        if !has_more {
            break;
        }
        let df = DataFrame::<K>::from_rows_with_col_names(chunk_rows, col_names.clone());
        df.column_parallel_apply(exec, states, f.clone())?;
    }
    Ok(())
}

// unit_id: unit.rust.utility.csv_literal_macros
/// Macro to create a CSVReader from a string literal (with header).
/// Uses zero-copy parse_unsafe, safe because string literals have static lifetime.
#[macro_export]
macro_rules! csv_literal {
    ($s:expr) => {{
        $crate::utility::parse_static($s, None).expect("csv literal parse error")
    }};
}

/// Macro to create a CSVReader from a string literal (no header).
/// Uses zero-copy parse_unsafe and sets header_row(-1).
#[macro_export]
macro_rules! csv_literal_no_header {
    ($s:expr) => {{
        let mut fmt = $crate::format::CSVFormat::default();
        fmt.header_row(-1);
        $crate::utility::parse_static($s, Some(fmt)).expect("csv literal no header parse error")
    }};
}

