use crate::error::{CsvError, CsvResult};
use std::collections::HashSet;

/// 变长列的处理策略。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VariableColumnPolicy {
    /// 抛出错误
    Throw = -1,
    /// 忽略该行（默认）
    IgnoreRow = 0,
    /// 保留该行
    Keep = 1,
    /// 保留非空行
    KeepNonEmpty = 2,
}

/// 格式推断结果。
#[derive(Debug, Clone)]
pub struct GuessResult {
    /// 推断的分隔符
    pub delim: char,
    /// 推断的表头行号（负数表示无表头）
    pub header_row: i32,
    /// 推断的列数
    pub n_cols: usize,
}

/// CSV 解析格式配置。
///
/// 用于配置 CSV 解析器的分隔符、引号、表头等行为。
#[derive(Debug, Clone)]
pub struct CSVFormat {
    /// 可能的分隔符列表
    possible_delimiters: Vec<char>,
    /// 要修剪的空白字符
    trim_chars: Vec<char>,
    /// 表头行号（负数表示无表头）
    header: i32,
    /// 是否显式设置了表头
    header_explicitly_set: bool,
    /// 是否禁用引号
    no_quote: bool,
    /// 引号字符
    quote_char: char,
    /// 列名（覆盖表头推断）
    col_names: Vec<String>,
    /// 是否显式设置了列名
    col_names_explicitly_set: bool,
    /// 变长列处理策略
    variable_column_policy: VariableColumnPolicy,
    /// 块大小（字节）
    chunk_size: usize,
}

impl Default for CSVFormat {
    fn default() -> Self {
        CSVFormat {
            possible_delimiters: vec![','],
            trim_chars: vec![],
            header: 0,
            header_explicitly_set: false,
            no_quote: false,
            quote_char: '"',
            col_names: vec![],
            col_names_explicitly_set: false,
            variable_column_policy: VariableColumnPolicy::IgnoreRow,
            chunk_size: 10_000_000, // 10MB 默认
        }
    }
}

impl CSVFormat {
    /// 创建用于格式推断的默认配置。
    ///
    /// 预先填入常用分隔符 `, | \t ; ^` 和引号 `"`。
    pub fn guess_csv() -> Self {
        CSVFormat {
            possible_delimiters: vec![',', '|', '\t', ';', '^'],
            trim_chars: vec![],
            header: 0,
            header_explicitly_set: false,
            no_quote: false,
            quote_char: '"',
            col_names: vec![],
            col_names_explicitly_set: false,
            variable_column_policy: VariableColumnPolicy::IgnoreRow,
            chunk_size: 10_000_000,
        }
    }

    /// 设置分隔符（单个，禁用分隔符推断）。
    pub fn delimiter(mut self, delim: char) -> CsvResult<Self> {
        self.possible_delimiters = vec![delim];
        self.assert_no_char_overlap()?;
        Ok(self)
    }

    /// 设置可能的多个分隔符（启用分隔符推断）。
    pub fn delimiters(mut self, delims: &[char]) -> CsvResult<Self> {
        self.possible_delimiters = delims.to_vec();
        self.assert_no_char_overlap()?;
        Ok(self)
    }

    /// 设置需要修剪的空白字符。
    pub fn trim(mut self, chars: &[char]) -> CsvResult<Self> {
        self.trim_chars = chars.to_vec();
        self.assert_no_char_overlap()?;
        Ok(self)
    }

    /// 设置引号字符。
    pub fn quote(mut self, q: char) -> CsvResult<Self> {
        self.quote_char = q;
        self.assert_no_char_overlap()?;
        Ok(self)
    }

    /// 启用或禁用引号。
    pub fn use_quote(mut self, use_q: bool) -> Self {
        self.no_quote = !use_q;
        self
    }

    /// 设置列名（覆盖表头推断）。
    pub fn column_names(mut self, names: &[String]) -> Self {
        self.col_names = names.to_vec();
        self.col_names_explicitly_set = true;
        self
    }

    /// 设置表头行号（负数表示无表头）。
    pub fn header_row(mut self, row: i32) -> Self {
        self.header = row;
        self.header_explicitly_set = true;
        self
    }

    /// 告知解析器此 CSV 没有表头行。
    pub fn no_header(mut self) -> Self {
        self.header = -1;
        self.header_explicitly_set = true;
        self
    }

    /// 设置变长列处理策略。
    pub fn variable_columns(mut self, policy: VariableColumnPolicy) -> Self {
        self.variable_column_policy = policy;
        self
    }

    /// 设置块大小（字节）。
    pub fn with_chunk_size(mut self, size: usize) -> CsvResult<Self> {
        if size < 500 * 1024 {
            return Err(CsvError::InvalidChunkSize(format!(
                "Chunk size must be at least {} bytes (500KB). Provided: {}",
                500 * 1024,
                size
            )));
        }
        self.chunk_size = size;
        Ok(self)
    }

    // --- 访问器 ---

    /// 返回当前分隔符。如果有多个候选分隔符，返回第一个。
    pub fn delim(&self) -> char {
        self.possible_delimiters.first().copied().unwrap_or(',')
    }

    /// 返回所有候选分隔符。
    pub fn possible_delimiters(&self) -> &[char] {
        &self.possible_delimiters
    }

    /// 是否启用引号。
    pub fn is_quoting_enabled(&self) -> bool {
        !self.no_quote
    }

    /// 返回引号字符。
    pub fn quote_char(&self) -> char {
        self.quote_char
    }

    /// 返回表头行号。
    pub fn header(&self) -> i32 {
        self.header
    }

    /// 返回需修剪的空白字符。
    pub fn trim_chars(&self) -> &[char] {
        &self.trim_chars
    }

    /// 返回显式设置的列名。
    pub fn col_names(&self) -> &[String] {
        &self.col_names
    }

    /// 返回变长列处理策略。
    pub fn variable_column_policy(&self) -> VariableColumnPolicy {
        self.variable_column_policy
    }

    /// 返回块大小。
    pub fn chunk_size(&self) -> usize {
        self.chunk_size
    }

    /// 是否启用分隔符推断。
    pub fn guess_delim(&self) -> bool {
        self.possible_delimiters.len() > 1
    }

    /// 是否显式设置了表头。
    pub fn is_header_explicitly_set(&self) -> bool {
        self.header_explicitly_set
    }

    /// 是否显式设置了列名。
    pub fn is_col_names_explicitly_set(&self) -> bool {
        self.col_names_explicitly_set
    }

    /// 从输入数据中推断分隔符。
    pub fn infer_delimiter(&mut self, sample: &str) {
        if self.possible_delimiters.len() <= 1 {
            return;
        }

        // 计数每个候选分隔符在样本中出现的次数，选出现次数最多且一致的
        let mut best_delim = self.possible_delimiters[0];
        let mut best_score = 0u64;
        let mut best_consistency = 0u64;

        for &cand in &self.possible_delimiters {
            let lines: Vec<&str> = sample.lines().collect();
            if lines.len() < 2 {
                continue;
            }

            let counts: Vec<usize> = lines
                .iter()
                .map(|line| line.chars().filter(|&c| c == cand).count())
                .collect();

            if counts.iter().any(|&c| c == 0) {
                continue; // 必须每行都有
            }

            let first = counts[0];
            let all_same = counts.iter().all(|&c| c == first);
            if !all_same {
                continue;
            }

            let score = first as u64 * lines.len() as u64;
            let consistency = if all_same { 1 } else { 0 };

            if score > best_score || (score == best_score && consistency > best_consistency) {
                best_score = score;
                best_delim = cand;
                best_consistency = consistency;
            }
        }

        self.possible_delimiters = vec![best_delim];
    }

    /// 从输入数据中推断表头。
    pub fn infer_header(&mut self, first_row: &[String]) {
        if self.header_explicitly_set || self.col_names_explicitly_set {
            return;
        }

        if self.header >= 0 && !first_row.is_empty() {
            // 检查第一行是否看起来像表头（所有字段都是非空字符串且不全是数字）
            let looks_like_header = first_row.iter().all(|f| {
                let trimmed = f.trim();
                !trimmed.is_empty() && trimmed.parse::<f64>().is_err()
            });

            if looks_like_header {
                self.col_names = first_row.to_vec();
                self.header = 0;
            } else {
                // 第一行看起来像数据，没有表头
                self.header = -1;
            }
        }
    }

    /// 检查分隔符、引号、空白字符之间是否有冲突。
    fn assert_no_char_overlap(&self) -> CsvResult<()> {
        let mut offenders = HashSet::new();

        // 检查引号与分隔符
        if self.possible_delimiters.contains(&self.quote_char) {
            offenders.insert(self.quote_char);
        }

        // 检查空白字符与引号
        if self.trim_chars.contains(&self.quote_char) {
            offenders.insert(self.quote_char);
        }

        // 检查空白字符与分隔符
        for &delim in &self.possible_delimiters {
            if self.trim_chars.contains(&delim) {
                offenders.insert(delim);
            }
        }

        if !offenders.is_empty() {
            let chars: Vec<String> = offenders.iter().map(|c| format!("'{}'", c)).collect();
            return Err(CsvError::CharOverlap(format!(
                "Overlap between quote, delimiter, and whitespace characters: {}",
                chars.join(", ")
            )));
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_format() {
        let fmt = CSVFormat::default();
        assert_eq!(fmt.delim(), ',');
        assert!(fmt.is_quoting_enabled());
        assert_eq!(fmt.header(), 0);
    }

    #[test]
    fn test_guess_csv() {
        let fmt = CSVFormat::guess_csv();
        assert_eq!(fmt.possible_delimiters().len(), 5);
        assert!(fmt.guess_delim());
    }

    #[test]
    fn test_char_overlap_error() {
        let result = CSVFormat::default().delimiter('"');
        assert!(result.is_err());
    }

    #[test]
    fn test_custom_delimiter() {
        let fmt = CSVFormat::default().delimiter('|').unwrap();
        assert_eq!(fmt.delim(), '|');
        assert!(!fmt.guess_delim());
    }

    #[test]
    fn test_no_header() {
        let fmt = CSVFormat::default().no_header();
        assert_eq!(fmt.header(), -1);
    }

    #[test]
    fn test_infer_delimiter() {
        let mut fmt = CSVFormat::guess_csv();
        fmt.infer_delimiter("a,b,c\nd,e,f\n");
        assert_eq!(fmt.delim(), ',');
    }
}
