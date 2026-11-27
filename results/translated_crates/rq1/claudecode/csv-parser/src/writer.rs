use std::fs::File;
use std::io::{self, Write};

/// 分隔符写入器，用于写入由分隔符分隔的文本文件。
///
/// 泛型参数：
/// - W: 输出流类型
/// - DELIM: 分隔符字符
/// - QUOTE: 引号字符
pub struct DelimWriter<W: Write, const DELIM: char, const QUOTE: char> {
    /// 输出流
    writer: W,
    /// 是否使用最小引号（仅对需要转义的字段加引号）
    quote_minimal: bool,
    /// 是否在每次写入后自动刷新
    auto_flush: bool,
    /// 批处理缓冲区
    buffer: Vec<u8>,
}

/// CSV 写入器（分隔符=逗号，引号=双引号）。
pub type CSVWriter<W> = DelimWriter<W, ',', '"'>;

/// TSV 写入器（分隔符=制表符，引号=双引号）。
pub type TSVWriter<W> = DelimWriter<W, '\t', '"'>;

/// 创建 CSV 写入器。
pub fn make_csv_writer<W: Write>(writer: W) -> CSVWriter<W> {
    CSVWriter::new(writer)
}

/// 创建 TSV 写入器。
pub fn make_tsv_writer<W: Write>(writer: W) -> TSVWriter<W> {
    TSVWriter::new(writer)
}

impl<W: Write, const DELIM: char, const QUOTE: char> DelimWriter<W, DELIM, QUOTE> {
    /// 创建新的 DelimWriter。
    pub fn new(writer: W) -> Self {
        DelimWriter {
            writer,
            quote_minimal: true,
            auto_flush: true,
            buffer: Vec::with_capacity(64 * 1024),
        }
    }

    /// 设置是否使用最小引号。
    pub fn set_quote_minimal(mut self, minimal: bool) -> Self {
        self.quote_minimal = minimal;
        self
    }

    /// 设置是否自动刷新。
    pub fn set_auto_flush(mut self, auto_flush: bool) -> Self {
        self.auto_flush = auto_flush;
        self
    }

    /// 写入一行数据。
    ///
    /// 参数可以是字符串切片数组、Vec<String> 等。
    pub fn write_row(&mut self, row: &[&str]) -> io::Result<()> {
        self.append_range_fields(row.iter().copied());
        self.end_record();
        self.finish_write_call()
    }

    /// 写入多行数据。
    pub fn write_rows<R: AsRef<[String]>>(&mut self, rows: &[R]) -> io::Result<()> {
        for row in rows {
            let fields: Vec<&str> = row.as_ref().iter().map(|s| s.as_str()).collect();
            self.append_range_fields(fields.into_iter());
            self.end_record();
        }
        self.finish_write_call()
    }

    /// 写入多行字符串数据（每行是字段数组）。
    pub fn write_str_rows(&mut self, rows: &[&[&str]]) -> io::Result<()> {
        for row in rows {
            self.append_range_fields(row.iter().copied());
            self.end_record();
        }
        self.finish_write_call()
    }

    /// 刷新缓冲区和输出流。
    pub fn flush(&mut self) -> io::Result<()> {
        self.flush_buffer()?;
        self.writer.flush()
    }

    /// 将字段值写入（含必要的转义和引号）。
    fn write_field(&mut self, field: &str) {
        let needs_quoting = self.field_needs_quoting(field);

        if needs_quoting || !self.quote_minimal {
            self.buffer.push(QUOTE as u8);
            for ch in field.chars() {
                if ch == QUOTE {
                    // 转义引号：双写
                    self.buffer.push(QUOTE as u8);
                    self.buffer.push(QUOTE as u8);
                } else {
                    // 写入 UTF-8 字节
                    let mut buf = [0u8; 4];
                    let encoded = ch.encode_utf8(&mut buf);
                    self.buffer.extend_from_slice(encoded.as_bytes());
                }
            }
            self.buffer.push(QUOTE as u8);
        } else {
            self.buffer.extend_from_slice(field.as_bytes());
        }
    }

    /// 判断字段是否需要加引号。
    fn field_needs_quoting(&self, field: &str) -> bool {
        field.contains(QUOTE)
            || field.contains(DELIM)
            || field.contains('\n')
            || field.contains('\r')
    }

    /// 追加一行字段（不结束记录）。
    fn append_range_fields<'a>(&mut self, fields: impl Iterator<Item = &'a str>) {
        let mut first = true;
        for field in fields {
            if !first {
                self.buffer.push(DELIM as u8);
            }
            first = false;
            self.write_field(field);
        }
    }

    /// 结束一条记录。
    fn end_record(&mut self) {
        self.buffer.push(b'\n');
    }

    /// 完成写入调用（根据 auto_flush 决定是否刷新）。
    fn finish_write_call(&mut self) -> io::Result<()> {
        if self.auto_flush {
            self.flush_buffer()?;
            self.writer.flush()?;
        } else if self.buffer.len() >= 64 * 1024 {
            self.flush_buffer()?;
        }
        Ok(())
    }

    /// 将缓冲区写入底层流。
    fn flush_buffer(&mut self) -> io::Result<()> {
        if !self.buffer.is_empty() {
            self.writer.write_all(&self.buffer)?;
            self.buffer.clear();
        }
        Ok(())
    }
}

impl<W: Write, const DELIM: char, const QUOTE: char> Drop for DelimWriter<W, DELIM, QUOTE> {
    fn drop(&mut self) {
        let _ = self.flush();
    }
}

/// 创建写入文件的 CSVWriter。
pub fn create_csv_file_writer(filename: &str) -> io::Result<CSVWriter<File>> {
    let file = File::create(filename)?;
    Ok(CSVWriter::new(file))
}

/// 创建写入文件的 TSVWriter。
pub fn create_tsv_file_writer(filename: &str) -> io::Result<TSVWriter<File>> {
    let file = File::create(filename)?;
    Ok(TSVWriter::new(file))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_write_simple() {
        let mut output = Vec::new();
        {
            let mut writer = make_csv_writer(&mut output);
            writer.write_row(&["a", "b", "c"]).unwrap();
            writer.write_row(&["1", "2", "3"]).unwrap();
        }
        let result = String::from_utf8(output).unwrap();
        assert_eq!(result, "a,b,c\n1,2,3\n");
    }

    #[test]
    fn test_write_quoted() {
        let mut output = Vec::new();
        {
            let mut writer = make_csv_writer(&mut output);
            writer.write_row(&["hello, world", "foo\"bar"]).unwrap();
        }
        let result = String::from_utf8(output).unwrap();
        assert_eq!(result, "\"hello, world\",\"foo\"\"bar\"\n");
    }

    #[test]
    fn test_write_newline_in_field() {
        let mut output = Vec::new();
        {
            let mut writer = make_csv_writer(&mut output);
            writer.write_row(&["line1\nline2", "normal"]).unwrap();
        }
        let result = String::from_utf8(output).unwrap();
        assert_eq!(result, "\"line1\nline2\",normal\n");
    }

    #[test]
    fn test_write_tsv() {
        let mut output = Vec::new();
        {
            let mut writer = make_tsv_writer(&mut output);
            writer.write_row(&["a", "b", "c"]).unwrap();
        }
        let result = String::from_utf8(output).unwrap();
        assert_eq!(result, "a\tb\tc\n");
    }

    #[test]
    fn test_write_rows() {
        let mut output = Vec::new();
        {
            let mut writer = make_csv_writer(&mut output);
            let rows: Vec<String> = vec!["x,y".to_string(), "z".to_string()];
            writer.write_rows(&[rows]).unwrap();
        }
        let result = String::from_utf8(output).unwrap();
        assert_eq!(result, "\"x,y\",z\n");
    }

    #[test]
    fn test_write_str_rows() {
        let mut output = Vec::new();
        {
            let mut writer = make_csv_writer(&mut output);
            writer.write_str_rows(&[
                &["Name", "Age"],
                &["Alice", "30"],
            ]).unwrap();
        }
        let result = String::from_utf8(output).unwrap();
        assert_eq!(result, "Name,Age\nAlice,30\n");
    }

    #[test]
    fn test_quote_minimal_false() {
        let mut output = Vec::new();
        {
            let mut writer = make_csv_writer(&mut output).set_quote_minimal(false);
            writer.write_row(&["simple", "field"]).unwrap();
        }
        let result = String::from_utf8(output).unwrap();
        assert_eq!(result, "\"simple\",\"field\"\n");
    }
}
