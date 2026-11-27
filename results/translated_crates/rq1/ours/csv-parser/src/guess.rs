pub use crate::*;

// Implement CSV format guessing algorithm (guess_format) and return CSVGuessResult.

use std::path::Path;
use std::sync::Arc;
use crate::format::CSVFormat;
use crate::error::CsvError;
use crate::ParserDFAState;
use crate::ColNames;

pub const DEFAULT_DELIMITERS: &[char] = &[',', '|', '\t', ';', '^', '~'];

pub fn guess_format(filename: &str) -> Result<CSVGuessResult, CsvError> {
    guess_format_with_delims(filename, DEFAULT_DELIMITERS)
}

// unit_id: unit.rust.guess.csv_guess_result
// description: 定义 CSV 格式猜测结果的结构体，包含分隔符 delimiter: char、标题行索引 header_row: i32 和推断的列数 n_cols: usize。该类型是猜测算法的输出，被外部模块用于构建 CSVFormat。
// BEGIN GENERATED BODY unit.rust.guess.csv_guess_result
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CSVGuessResult {
    pub delimiter: char,
    pub header_row: i32,
    pub n_cols: usize,
}
// END GENERATED BODY unit.rust.guess.csv_guess_result

// unit_id: unit.rust.guess.guess_format
// description: 公开猜测入口。接收文件路径和候选分隔符列表，读取文件前约 500KB 内容，然后调用 guess_format_internal 对候选分隔符进行评分，返回最佳猜测结果。若文件打开或读取失败，返回 CsvError；若候选列表为空，返回错误。
// calls: unit.rust.guess.guess_format_internal
// requirements_refs: requirements://csv-parser/files/include_internal_parser_driver_hpp, requirements://csv-parser/files/include_internal_csv_format_hpp
// BEGIN GENERATED BODY unit.rust.guess.guess_format
pub fn guess_format_with_delims(filename: &str, delims: &[char]) -> Result<CSVGuessResult, CsvError> {
    if delims.is_empty() {
        return Err(CsvError::InvalidArgument("delims must not be empty".to_string()));
    }

    use std::io::Read;

    let mut file = std::fs::File::open(filename)
        .map_err(|_| CsvError::CannotOpenFile(filename.to_string()))?;

    let mut head = Vec::new();
    file.take(500 * 1024)
        .read_to_end(&mut head)
        .map_err(|e| CsvError::Io(e))?;

    guess_format_internal(&head, delims)
}
// END GENERATED BODY unit.rust.guess.guess_format

// unit_id: unit.rust.guess.guess_format_internal
// description: 内部猜测函数。遍历候选分隔符列表，依次对每个分隔符调用 calculate_score 计算其评分。保留得分最高的分隔符及其模式列数和标题行索引。若出现平局，保留首先出现的候选分隔符。最终将结果构造为 CSVGuessResult 返回。如果所有分隔符评分均为 0，返回第一个候选分隔符对应的结果（其模式列数可能为 0）。若计算评分过程中出现解析错误，将对应分隔符的分数视为 0 并继续。
// calls: unit.rust.guess.calculate_score
// BEGIN GENERATED BODY unit.rust.guess.guess_format_internal
pub fn guess_format_internal(head: &[u8], delims: &[char]) -> Result<CSVGuessResult, CsvError> {
    debug_assert!(!delims.is_empty(), "delims must not be empty");

    let first_delim = delims[0];
    let (mut max_score, mut best_delim, mut best_mode_cols, mut best_header_row) =
        match calculate_score(head, first_delim) {
            Ok((score, mode_cols, header_row)) => (score, first_delim, mode_cols, header_row),
            Err(_) => (0, first_delim, 0, 0),
        };

    for &delim in &delims[1..] {
        if let Ok((score, mode_cols, header_row)) = calculate_score(head, delim) {
            if score > max_score {
                max_score = score;
                best_delim = delim;
                best_mode_cols = mode_cols;
                best_header_row = header_row;
            }
        }
    }

    Ok(CSVGuessResult {
        delimiter: best_delim,
        header_row: best_header_row as i32,
        n_cols: best_mode_cols,
    })
}
// END GENERATED BODY unit.rust.guess.guess_format_internal

// unit_id: unit.rust.guess.calculate_score
// description: 针对单个分隔符计算评分。构建临时 CSVFormat 并调用解析器解析 head 数据，得到行列表。忽略字段数为 0 的行。统计每个行长度的出现次数，计算乘积 row_length * count，以该乘积作为分数，并取乘积最大的行长度为模式列数。标题行检测：若第一行字段数 ≥ 模式列数且 > 0，则标题行为 0；否则标题行为第一个出现模式列数的行索引。返回 (分数, 模式列数, 标题行索引)。若解析器返回错误，则传递错误。
// BEGIN GENERATED BODY unit.rust.guess.calculate_score
fn calculate_score(head: &[u8], delimiter: char) -> Result<(usize, usize, usize), CsvError> {
    use std::collections::HashMap;

    let delimiter_byte = delimiter as u8;
    let quote_byte = b'"';
    let col_names = Arc::new(ColNames::default());
    let trim_chars: Vec<char> = Vec::new();
    let chunk_size_limit: Option<usize> = None;
    let first_chunk = true;
    let mut state = ParserDFAState::new();

    let raw = crate::parser::parse_chunk(
        head,
        None,
        &mut state,
        delimiter_byte,
        quote_byte,
        &col_names,
        &trim_chars,
        chunk_size_limit,
        first_chunk,
        true,
        0,
        true,
    )?;

    // Extract number of fields per row (not byte length).
    let mut row_field_counts: Vec<usize> = Vec::new();
    let mut last_end = 0;
    for &end in &raw.row_ends {
        let field_count = end - last_end;
        row_field_counts.push(field_count);
        last_end = end;
    }

    let mut count = HashMap::new();
    let mut row_when = HashMap::new();
    let mut order = Vec::new();

    for (i, &row_len) in row_field_counts.iter().enumerate() {
        if row_len == 0 {
            continue;
        }
        *count.entry(row_len).or_insert(0) += 1;
        if !row_when.contains_key(&row_len) {
            row_when.insert(row_len, i);
            order.push(row_len);
        }
    }

    if order.is_empty() {
        return Ok((0, 0, 0));
    }

    let mut max_score = 0;
    let mut mode_len = 0;
    for &len in &order {
        let score = len * count[&len];
        if score > max_score {
            max_score = score;
            mode_len = len;
        }
    }

    let first_len = row_field_counts.first().copied().unwrap_or(0);
    let header_row = if first_len >= mode_len && first_len > 0 {
        0
    } else {
        row_when[&mode_len]
    };

    Ok((max_score, mode_len, header_row))
}
// END GENERATED BODY unit.rust.guess.calculate_score
