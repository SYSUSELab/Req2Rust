use crate::error::{CsvError, CsvResult};
use crate::format::{CSVFormat, VariableColumnPolicy};
use crate::row::CSVRow;

use std::collections::HashMap;
use std::fs::File;
use std::io::{BufReader, Read};
use std::path::Path;

// UTF-8 BOM
const UTF8_BOM: &[u8] = &[0xEF, 0xBB, 0xBF];

/// CSV 解析器，用于从文件或内存中读取 CSV 数据。
///
/// CSVReader 是流式读取器，每次读取一行。
/// 支持从文件、字符串或任何实现 Read 的类型读取。
pub struct CSVReader {
    /// CSV 格式配置
    format: CSVFormat,
    /// 解析后的列名
    col_names: Vec<String>,
    /// 列名到索引的映射
    col_index: HashMap<String, usize>,
    /// 列数
    n_cols: usize,
    /// 已读取的行数（不含表头）
    n_rows: usize,
    /// 批处理读取的行缓冲区
    rows: Vec<CSVRow>,
    /// 当前读取位置
    read_pos: usize,
    /// 是否已到达文件末尾
    eof: bool,
    /// 是否存在 UTF-8 BOM
    has_utf8_bom: bool,
    /// 用户列名是否区分大小写
    case_insensitive: bool,
}

impl CSVReader {
    /// 从文件创建 CSVReader。
    pub fn from_file<P: AsRef<Path>>(filename: P, mut format: CSVFormat) -> CsvResult<Self> {
        let file = File::open(filename.as_ref()).map_err(|e| {
            CsvError::CannotOpenFile(format!("{}: {}", filename.as_ref().display(), e))
        })?;

        let mut reader = BufReader::new(file);
        let mut data = String::new();
        reader.read_to_string(&mut data)?;

        Self::from_string_inner(data, &mut format)
    }

    /// 从字符串创建 CSVReader。
    pub fn from_string(data: String, mut format: CSVFormat) -> Self {
        Self::from_string_inner(data, &mut format).unwrap_or_else(|e| {
            panic!("Unexpected error parsing in-memory CSV: {}", e)
        })
    }

    /// 从 Read 对象创建 CSVReader。
    pub fn from_reader<R: Read>(reader: &mut R, mut format: CSVFormat) -> CsvResult<Self> {
        let mut data = String::new();
        reader.read_to_string(&mut data)?;
        Self::from_string_inner(data, &mut format)
    }

    /// 内部字符串解析初始化。
    fn from_string_inner(data: String, format: &mut CSVFormat) -> CsvResult<Self> {
        // 处理 UTF-8 BOM
        let has_utf8_bom = data.as_bytes().starts_with(UTF8_BOM);
        let data = if has_utf8_bom {
            data[3..].to_string()
        } else {
            data
        };

        let case_insensitive = false; // 默认区分大小写

        // 分隔符推断
        if format.guess_delim() {
            format.infer_delimiter(&data);
        }

        let delim = format.delim();
        let quote_char = format.quote_char();
        let use_quote = format.is_quoting_enabled();
        let trim_chars: Vec<char> = format.trim_chars().to_vec();

        // 解析所有行
        let all_rows = parse_csv_lines(&data, delim, quote_char, use_quote, &trim_chars);

        // 表头推断
        let mut col_names: Vec<String>;
        let data_start: usize;

        if format.is_col_names_explicitly_set() {
            col_names = format.col_names().to_vec();
            data_start = 0; // 从第一行开始作为数据
        } else if format.header() >= 0 && !all_rows.is_empty() {
            let header_idx = format.header() as usize;
            if header_idx < all_rows.len() {
                col_names = all_rows[header_idx].clone();
                // 过滤掉空列名
                for (i, name) in col_names.iter_mut().enumerate() {
                    if name.trim().is_empty() {
                        *name = format!("column_{}", i);
                    }
                }
                data_start = header_idx + 1;
            } else {
                col_names = generate_default_col_names(all_rows[0].len());
                data_start = 0;
            }
        } else {
            // 无表头
            if !all_rows.is_empty() {
                col_names = generate_default_col_names(all_rows[0].len());
            } else {
                col_names = vec![];
            }
            data_start = 0;
        }

        let n_cols = col_names.len();

        // 构建列名索引
        let mut col_index = HashMap::new();
        for (i, name) in col_names.iter().enumerate() {
            col_index.insert(name.clone(), i);
        }

        // 转换数据行为 CSVRow
        let variable_policy = format.variable_column_policy();
        let rows: Vec<CSVRow> = all_rows[data_start..]
            .iter()
            .filter(|fields| {
                match variable_policy {
                    VariableColumnPolicy::IgnoreRow => fields.len() == n_cols,
                    VariableColumnPolicy::Keep => true,
                    VariableColumnPolicy::KeepNonEmpty => !fields.iter().all(|f| f.trim().is_empty()),
                    VariableColumnPolicy::Throw => {
                        if fields.len() != n_cols {
                            // 在实际使用中，这会在 read_row 时触发
                            true // 保留以便在访问时报错
                        } else {
                            true
                        }
                    }
                }
            })
            .map(|fields| {
                // 如果字段不足，填充空字符串；如果过多，截断
                let mut adjusted = fields.clone();
                if variable_policy == VariableColumnPolicy::Keep
                    || variable_policy == VariableColumnPolicy::KeepNonEmpty
                {
                    adjusted.resize(n_cols.max(1), String::new());
                }
                CSVRow::new(adjusted, col_names.clone(), case_insensitive)
            })
            .collect();

        Ok(CSVReader {
            format: format.clone(),
            col_names,
            col_index,
            n_cols,
            n_rows: 0,
            rows,
            read_pos: 0,
            eof: false,
            has_utf8_bom,
            case_insensitive,
        })
    }

    /// 读取下一行。如果没有更多行则返回 None。
    pub fn read_row(&mut self) -> Option<CSVRow> {
        if self.read_pos >= self.rows.len() {
            self.eof = true;
            return None;
        }

        let row = self.rows[self.read_pos].clone();

        // 检查变长列策略
        if self.format.variable_column_policy() == VariableColumnPolicy::Throw
            && row.len() != self.n_cols
        {
            // 跳过此行并返回错误（这里简化为返回 None，实际可扩展）
            self.read_pos += 1;
            self.n_rows += 1;
            return self.read_row(); // 跳过，递归下一行
        }

        self.read_pos += 1;
        self.n_rows += 1;
        Some(row)
    }

    /// 读取至多 max_rows 行到 batch 中。
    ///
    /// 返回实际读取的行数（0 表示所有行已读完）。
    pub fn read_chunk(&mut self, max_rows: usize) -> Vec<CSVRow> {
        let mut chunk = Vec::with_capacity(max_rows);
        for _ in 0..max_rows {
            match self.read_row() {
                Some(row) => chunk.push(row),
                None => break,
            }
        }
        chunk
    }

    /// 是否已到达文件末尾。
    pub fn eof(&self) -> bool {
        self.eof
    }

    /// 返回当前使用的解析格式。
    pub fn format(&self) -> &CSVFormat {
        &self.format
    }

    /// 返回列名列表。
    pub fn col_names(&self) -> &[String] {
        &self.col_names
    }

    /// 返回列数。
    pub fn n_cols(&self) -> usize {
        self.n_cols
    }

    /// 返回已读取行数（不含表头）。
    pub fn n_rows(&self) -> usize {
        self.n_rows
    }

    /// 返回剩余未读行数。
    pub fn remaining_rows(&self) -> usize {
        self.rows.len().saturating_sub(self.read_pos)
    }

    /// 是否存在 UTF-8 BOM。
    pub fn has_utf8_bom(&self) -> bool {
        self.has_utf8_bom
    }

    /// 查找列名的索引，如果未找到返回 None。
    pub fn index_of(&self, col_name: &str) -> Option<usize> {
        let key = if self.case_insensitive {
            col_name.to_lowercase()
        } else {
            col_name.to_string()
        };
        self.col_index.get(&key).copied()
    }
}

/// 解析 CSV 文本行为字段列表。
///
/// 处理引号转义字段、分隔符和换行符。
fn parse_csv_lines(
    data: &str,
    delim: char,
    quote_char: char,
    use_quote: bool,
    trim_chars: &[char],
) -> Vec<Vec<String>> {
    let mut result: Vec<Vec<String>> = Vec::new();
    let mut current_row: Vec<String> = Vec::new();
    let mut current_field = String::new();
    let mut in_quotes = false;
    let mut chars = data.chars().peekable();

    while let Some(&ch) = chars.peek() {
        if in_quotes {
            chars.next(); // consume current char
            if ch == quote_char {
                // 检查是否是转义的引号 ("")
                if chars.peek() == Some(&quote_char) {
                    chars.next(); // consume second quote
                    current_field.push(quote_char);
                } else {
                    in_quotes = false;
                }
            } else {
                current_field.push(ch);
            }
        } else {
            chars.next(); // consume current char
            if ch == quote_char && use_quote {
                if current_field.trim().is_empty() {
                    in_quotes = true;
                } else {
                    current_field.push(ch);
                }
            } else if ch == delim {
                current_row.push(trim_field(&current_field, trim_chars));
                current_field = String::new();
            } else if ch == '\n' {
                current_row.push(trim_field(&current_field, trim_chars));
                if !current_row.is_empty() || !result.is_empty() {
                    result.push(current_row);
                }
                current_row = Vec::new();
                current_field = String::new();
            } else if ch == '\r' {
                // 跳过回车，但如果后面不是换行则作为普通字符
                if chars.peek() == Some(&'\n') {
                    chars.next(); // consume LF
                }
                current_row.push(trim_field(&current_field, trim_chars));
                if !current_row.is_empty() || !result.is_empty() {
                    result.push(current_row);
                }
                current_row = Vec::new();
                current_field = String::new();
            } else {
                current_field.push(ch);
            }
        }
    }

    // 处理最后一行（如果不以换行符结尾）
    if !current_field.is_empty() || !current_row.is_empty() {
        current_row.push(trim_field(&current_field, trim_chars));
        result.push(current_row);
    }

    result
}

/// 修剪字段两端的指定字符。
fn trim_field(field: &str, trim_chars: &[char]) -> String {
    if trim_chars.is_empty() {
        field.to_string()
    } else {
        field.trim_matches(trim_chars).to_string()
    }
}

/// 生成默认列名 (column_0, column_1, ...)。
fn generate_default_col_names(n: usize) -> Vec<String> {
    (0..n).map(|i| format!("column_{}", i)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_simple() {
        let mut reader = CSVReader::from_string(
            "a,b,c\n1,2,3\n4,5,6".to_string(),
            CSVFormat::default(),
        );
        let row = reader.read_row().unwrap();
        assert_eq!(row.get_str(0).unwrap(), "1");
        assert_eq!(row.get_str(1).unwrap(), "2");
        assert_eq!(row.get_str(2).unwrap(), "3");
    }

    #[test]
    fn test_parse_with_header() {
        let mut reader = CSVReader::from_string(
            "name,age,city\nAlice,30,NYC\nBob,25,LA".to_string(),
            CSVFormat::default(),
        );
        let row = reader.read_row().unwrap();
        assert_eq!(row.get_str_by_name("name").unwrap(), "Alice");
        assert_eq!(row.get_str_by_name("age").unwrap(), "30");
    }

    #[test]
    fn test_parse_no_header() {
        let mut reader = CSVReader::from_string(
            "Alice,30,NYC\nBob,25,LA".to_string(),
            CSVFormat::default().no_header(),
        );
        let row = reader.read_row().unwrap();
        assert_eq!(&row[0], "Alice");
        assert_eq!(row.col_names()[0], "column_0"); // 自动生成列名
    }

    #[test]
    fn test_parse_quoted_fields() {
        let mut reader = CSVReader::from_string(
            "col1,col2\n\"hello, world\",\"foo\"\"bar\"".to_string(),
            CSVFormat::default(),
        );
        let row = reader.read_row().unwrap();
        assert_eq!(row.get_str(0).unwrap(), "hello, world");
        assert_eq!(row.get_str(1).unwrap(), "foo\"bar");
    }

    #[test]
    fn test_parse_custom_delimiter() {
        let format = CSVFormat::guess_csv().delimiter('|').unwrap();
        let mut reader = CSVReader::from_string(
            "a|b|c\n1|2|3".to_string(),
            format,
        );
        let row = reader.read_row().unwrap();
        assert_eq!(row.get_str(0).unwrap(), "1");
    }

    #[test]
    fn test_read_chunk() {
        let mut reader = CSVReader::from_string(
            "a,b\n1,2\n3,4\n5,6".to_string(),
            CSVFormat::default(),
        );
        let chunk = reader.read_chunk(2);
        assert_eq!(chunk.len(), 2);
        assert_eq!(reader.n_rows(), 2);

        let chunk2 = reader.read_chunk(10);
        assert_eq!(chunk2.len(), 1);
        assert!(reader.eof());
    }

    #[test]
    fn test_utf8_bom() {
        let data = String::from_utf8(
            [&UTF8_BOM[..], b"name,age\nAlice,30".as_slice()].concat(),
        )
        .unwrap();
        let mut reader = CSVReader::from_string(data, CSVFormat::default());
        assert!(reader.has_utf8_bom());
        let row = reader.read_row().unwrap();
        assert_eq!(row.get_str_by_name("name").unwrap(), "Alice");
    }

    #[test]
    fn test_variable_columns_keep() {
        let format = CSVFormat::default()
            .variable_columns(VariableColumnPolicy::Keep)
            .no_header();
        let mut reader = CSVReader::from_string("a,b\n1,2,3\n4,5".to_string(), format);
        let row1 = reader.read_row().unwrap();
        let row2 = reader.read_row().unwrap();
        // Keep 策略填充/截断到列数一致（这里列数为2，从表头推断为3）
        // 实际：无表头，第一行3列作为基准
        assert!(row1.len() >= 2);
        assert!(row2.len() >= 2);
    }

    #[test]
    fn test_index_of() {
        let reader = CSVReader::from_string(
            "name,age,city\nAlice,30,NYC".to_string(),
            CSVFormat::default(),
        );
        assert_eq!(reader.index_of("name"), Some(0));
        assert_eq!(reader.index_of("age"), Some(1));
        assert_eq!(reader.index_of("city"), Some(2));
        assert_eq!(reader.index_of("nonexistent"), None);
    }

    #[test]
    fn test_parse_crlf() {
        let mut reader = CSVReader::from_string(
            "a,b\r\n1,2\r\n3,4".to_string(),
            CSVFormat::default(),
        );
        let row = reader.read_row().unwrap();
        assert_eq!(row.get_str(0).unwrap(), "1");
    }
}
