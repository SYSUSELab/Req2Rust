//! CSV解析库，从 C++ csv-parser 库翻译而来。
//!
//! 提供 CSV 文件的读取、写入、类型转换等功能。
//!
//! # 快速开始
//!
//! ## 读取 CSV 文件
//!
//! ```no_run
//! use csv_parser::{CSVReader, CSVFormat};
//!
//! let mut reader = CSVReader::from_file("data.csv", CSVFormat::guess_csv()).unwrap();
//! while let Some(row) = reader.read_row() {
//!     println!("第一列: {:?}", row.get_str(0));
//!     println!("按名称: {:?}", row.get_str_by_name("column_name"));
//! }
//! ```
//!
//! ## 解析内存中的 CSV
//!
//! ```
//! use csv_parser::parse;
//!
//! let mut reader = parse("name,age\nAlice,30\nBob,25");
//! while let Some(row) = reader.read_row() {
//!     let age_str = &row[1];  // Index 返回 &str
//!     let age: i32 = age_str.parse().unwrap();
//!     println!("age = {}", age);
//! }
//! ```
//!
//! ## 写入 CSV
//!
//! ```
//! use csv_parser::{CSVWriter, make_csv_writer};
//!
//! let mut output = Vec::new();
//! let mut writer = make_csv_writer(&mut output);
//! writer.write_row(&["Name", "Age", "City"]);
//! writer.write_row(&["Alice", "30", "New York"]);
//! ```

pub mod data_type;
pub mod error;
pub mod field;
pub mod format;
pub mod reader;
pub mod row;
pub mod writer;

pub use data_type::DataType;
pub use error::{CsvError, CsvResult};
pub use field::CSVField;
pub use format::{CSVFormat, VariableColumnPolicy, GuessResult};
pub use reader::CSVReader;
pub use row::CSVRow;
pub use writer::{make_csv_writer, make_tsv_writer, CSVWriter, TSVWriter, DelimWriter};

use std::collections::HashMap;

/// CSV 文件的元数据信息。
#[derive(Debug, Clone)]
pub struct CSVFileInfo {
    /// 文件名
    pub filename: String,
    /// 列名列表
    pub col_names: Vec<String>,
    /// 分隔符
    pub delim: char,
    /// 行数
    pub n_rows: usize,
    /// 列数
    pub n_cols: usize,
}

/// 解析 CSV 字符串（带默认格式推断）。
///
/// 将输入字符串复制到内部缓冲区，安全用于任何来源的字符串。
pub fn parse(in_str: &str) -> CSVReader {
    CSVReader::from_string(in_str.to_string(), CSVFormat::guess_csv())
}

/// 解析 CSV 字符串，使用自定义格式。
pub fn parse_with_format(in_str: &str, format: CSVFormat) -> CSVReader {
    CSVReader::from_string(in_str.to_string(), format)
}

/// 解析无表头的 CSV 字符串。
pub fn parse_no_header(in_str: &str) -> CSVReader {
    CSVReader::from_string(in_str.to_string(), CSVFormat::default().header_row(-1))
}

/// 获取 CSV 文件的基本信息。
pub fn get_file_info(filename: &str) -> CsvResult<CSVFileInfo> {
    let mut reader = CSVReader::from_file(filename, CSVFormat::guess_csv())?;
    let col_names = reader.col_names().to_vec();
    let n_cols = col_names.len();
    let mut n_rows = 0;

    while reader.read_row().is_some() {
        n_rows += 1;
    }

    let delim = reader.format().delim();

    Ok(CSVFileInfo {
        filename: filename.to_string(),
        col_names,
        delim,
        n_rows,
        n_cols,
    })
}

/// 推断 CSV 文件中各列的数据类型。
///
/// 读取 reader 中的所有行，对每列的值进行类型推断。
pub fn csv_data_types(reader: &mut CSVReader) -> CsvResult<HashMap<String, DataType>> {
    let col_names = reader.col_names().to_vec();
    let n_cols = col_names.len();

    // 初始化每列的推断类型为 NULL（最宽松）
    let mut inferred: Vec<DataType> = vec![DataType::CSV_NULL; n_cols];

    while let Some(row) = reader.read_row() {
        for i in 0..n_cols {
            let field = row.get_str(i).unwrap_or("");
            let current_type = data_type::classify_field(field);
            // 类型升级：更具体的类型覆盖更宽松的类型
            if type_rank(current_type) > type_rank(inferred[i]) {
                inferred[i] = current_type;
            }
        }
    }

    let mut result = HashMap::new();
    for (i, col_name) in col_names.iter().enumerate() {
        result.insert(col_name.clone(), inferred[i]);
    }

    Ok(result)
}

/// 返回类型的"具体程度"排名，用于类型推断时选择最具体的类型。
fn type_rank(dt: DataType) -> u8 {
    match dt {
        DataType::CSV_NULL => 0,
        DataType::CSV_STRING => 1,
        DataType::CSV_BOOL => 2,
        DataType::CSV_INT8 => 3,
        DataType::CSV_INT16 => 4,
        DataType::CSV_INT32 => 5,
        DataType::CSV_INT64 => 6,
        DataType::CSV_BIGINT => 7,
        DataType::CSV_DOUBLE => 8,
        DataType::CSV_TIMESTAMP => 9,
        DataType::UNKNOWN => 0,
    }
}
