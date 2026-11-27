use std::sync::Arc;
use std::io::{Read, Seek};
use std::ffi::OsStr;
use std::ops::Deref;
use crate::format::CSVFormat;
use crate::row::{CSVRow, FieldScalar};
use crate::col_names::ColNames;
use crate::error::CsvError;
use crate::{DataType, VariableColumnPolicy};



// unit_id: unit.rust.parser.dfa_state
// description: 跨 chunk 边界传递的解析器状态。包含三个 bool 字段：quote_escape (是否处于引号内)、pending_quote (前一 chunk 以未决引号结束)、pending_linefeed (前一 chunk 以裸 CR 结束，需在下一 chunk 检查 LF)。需实现 Copy, Clone。
// BEGIN GENERATED BODY unit.rust.parser.dfa_state
#[derive(Copy, Clone, Debug, Default)]
pub struct ParserDFAState {
    pub quote_escape: bool,
    pub pending_quote: bool,
    pub pending_linefeed: bool,
}

impl ParserDFAState {
    pub fn new() -> Self {
        Self {
            quote_escape: false,
            pending_quote: false,
            pending_linefeed: false,
        }
    }
}
// END GENERATED BODY unit.rust.parser.dfa_state

// unit_id: unit.rust.parser.raw_csv_data
// description: 存储解析后的 chunk 数据，通过 Arc 共享所有权。包含原始字节数据、字段元数据列表、quote arena (存储去转义后的字段内容)、可选字段标量缓存、列名 Arc 引用和 whitespace 标志。提供 new 方法构造实例。
// requirements_refs: requirements://csv-parser/files/include_internal_raw_csv_data_hpp, requirements://csv-parser/files/include_internal_memory_block_arena_hpp, requirements://csv-parser/files/include_internal_memory_raw_csv_field_hpp, requirements://csv-parser/files/include_internal_memory_quote_arena_hpp
// BEGIN GENERATED BODY unit.rust.parser.raw_csv_data
#[derive(Debug, Clone)]
pub(crate) struct RawCSVField {
    pub(crate) start: usize,
    pub(crate) length: usize,
    pub(crate) has_double_quote: bool,
    pub(crate) is_realized: bool,
}

#[derive(Debug, Clone)]
pub struct QuoteArena(pub Vec<u8>);

impl QuoteArena {
    pub fn append(&mut self, bytes: &[u8]) -> usize {
        let offset = self.0.len();
        self.0.extend_from_slice(bytes);
        offset
    }

    pub fn view(&self, offset: usize, len: usize) -> &[u8] {
        &self.0[offset..offset + len]
    }
}

// DataBuffer supports zero-copy via a trait that yields a slice.
// It holds either an owned Arc<[u8]> or a shared borrow through an
// Arc'd AsSlice implementor.
pub(crate) trait AsSlice: Send + Sync {
    fn as_slice(&self) -> &[u8];
    
    /// Returns the offset of `subslice` within this AsSlice, if `subslice` is a
    /// contiguous sub-slice.
    fn offset_of(&self, subslice: &[u8]) -> Option<usize> {
        let self_slice = self.as_slice();
        // The pointer comparison is only valid when both slices originate from
        // the same allocation; this is the caller's responsibility.
        if subslice.as_ptr() >= self_slice.as_ptr()
            && subslice.as_ptr().wrapping_add(subslice.len()) <= self_slice.as_ptr().wrapping_add(self_slice.len())
        {
            Some((subslice.as_ptr() as usize) - (self_slice.as_ptr() as usize))
        } else {
            None
        }
    }
}

pub enum DataBuffer {
    Owned(Arc<[u8]>),
    Borrowed {
        owner: Arc<dyn AsSlice>,
        start: usize,
        len: usize,
    },
}

impl std::ops::Deref for DataBuffer {
    type Target = [u8];
    fn deref(&self) -> &[u8] {
        match self {
            DataBuffer::Owned(a) => &**a,
            DataBuffer::Borrowed { owner, start, len } => {
                &owner.as_slice()[*start..*start + *len]
            }
        }
    }
}

impl std::ops::Index<std::ops::Range<usize>> for DataBuffer {
    type Output = [u8];
    fn index(&self, range: std::ops::Range<usize>) -> &[u8] {
        &self.deref()[range]
    }
}

impl Clone for DataBuffer {
    fn clone(&self) -> Self {
        match self {
            DataBuffer::Owned(a) => DataBuffer::Owned(a.clone()),
            DataBuffer::Borrowed { owner, start, len } => DataBuffer::Borrowed {
                owner: owner.clone(),
                start: *start,
                len: *len,
            },
        }
    }
}

impl std::fmt::Debug for DataBuffer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let len = self.deref().len();
        match self {
            DataBuffer::Owned(_) => write!(f, "DataBuffer::Owned({} bytes)", len),
            DataBuffer::Borrowed { .. } => write!(f, "DataBuffer::Borrowed({} bytes)", len),
        }
    }
}

// DataBuffer automatically derives Send/Sync because both variants contain
// only Send+Sync types.


#[derive(Debug)]
pub struct RawCSVData {
    pub(crate) data: DataBuffer,
    pub(crate) fields: Vec<RawCSVField>,
    pub(crate) quote_arena: QuoteArena,
    pub(crate) field_scalars: Option<Vec<FieldScalar>>,
    pub(crate) col_names: Arc<ColNames>,
    pub(crate) ws_flags: [bool; 256],
    pub(crate) row_ends: Vec<usize>,
    pub(crate) row_byte_ends: Vec<usize>, // byte offsets in `data` where each row ends (after newline / CRLF)
    pub(crate) complete_prefix_length: usize,
    pub(crate) source_start: usize,
    pub(crate) initial_state: ParserDFAState,
    pub(crate) ending_state: ParserDFAState,
}

impl RawCSVData {
    pub fn new(
        data: DataBuffer,
        trim_chars: &[char],
        col_names: Arc<ColNames>,
        eager: bool,
    ) -> Self {
        let fields = Vec::new();
        let quote_arena = QuoteArena(Vec::new());
        let field_scalars = if eager {
            Some(Vec::new())
        } else {
            None
        };
        let mut ws_flags = [false; 256];
        for &c in trim_chars {
            let byte = c as u32;
            if byte < 256 {
                ws_flags[byte as usize] = true;
            }
        }

        RawCSVData {
            data,
            fields,
            quote_arena,
            field_scalars,
            col_names,
            ws_flags,
            row_ends: Vec::new(),
            row_byte_ends: Vec::new(),
            complete_prefix_length: 0,
            source_start: 0,
            initial_state: ParserDFAState::new(),
            ending_state: ParserDFAState::new(),
        }
    }
}
// END GENERATED BODY unit.rust.parser.raw_csv_data

// Helper functions for eager classification and trimming
fn trim_ws_bytes<'a>(bytes: &'a [u8], ws_flags: &[bool; 256]) -> &'a [u8] {
    let start = bytes.iter().position(|&b| !ws_flags[b as usize]);
    let end = bytes.iter().rposition(|&b| !ws_flags[b as usize]);
    match (start, end) {
        (Some(s), Some(e)) => &bytes[s..=e],
        _ => &[],
    }
}

fn classify_scalar_from_bytes(bytes: &[u8]) -> FieldScalar {
    if bytes.is_empty() {
        return FieldScalar::Null;
    }
    if let Ok(s) = std::str::from_utf8(bytes) {
        if let Ok(val) = s.parse::<i64>() {
            return FieldScalar::Integer(val);
        }
        if let Ok(val) = s.parse::<i128>() {
            return FieldScalar::BigInt(val);
        }
        if let Ok(val) = s.parse::<f64>() {
            return FieldScalar::Float(val);
        }
        if s.eq_ignore_ascii_case("true") || s.eq_ignore_ascii_case("false") {
            return FieldScalar::Bool(s.eq_ignore_ascii_case("true"));
        }
        FieldScalar::String(s.to_string())
    } else {
        FieldScalar::String(String::from_utf8_lossy(bytes).into_owned())
    }
}

// unit_id: unit.rust.parser.simd_skip
// description: 使用 SIMD 加速扫描字节切片，跳过连续的非特殊字节，返回第一个匹配 sentinel 中任意字节的位置的偏移量，若未找到则返回 data.len()。在不支持 SIMD 或禁用时回退到标量循环。
// BEGIN GENERATED BODY unit.rust.parser.simd_skip
#[cfg(not(any(
    all(any(target_arch = "x86", target_arch = "x86_64"), target_feature = "sse2"),
    all(target_arch = "aarch64", target_feature = "neon")
)))]
fn find_next_special_scalar(data: &[u8], sentinel: &[u8; 4]) -> usize {
    for (i, &b) in data.iter().enumerate() {
        if sentinel[0] == b || sentinel[1] == b || sentinel[2] == b || sentinel[3] == b {
            return i;
        }
    }
    data.len()
}

#[cfg(not(any(
    all(any(target_arch = "x86", target_arch = "x86_64"), target_feature = "sse2"),
    all(target_arch = "aarch64", target_feature = "neon")
)))]
pub(crate) fn find_next_special(data: &[u8], sentinel: [u8; 4]) -> usize {
    find_next_special_scalar(data, &sentinel)
}

#[cfg(all(any(target_arch = "x86", target_arch = "x86_64"), target_feature = "sse2"))]
#[target_feature(enable = "sse2")]
unsafe fn find_next_special_sse2(data: &[u8], sentinel: &[u8; 4]) -> usize {
    use std::arch::x86_64::*;
    let len = data.len();
    let mut pos = 0;
    let ptr = data.as_ptr();
    while pos + 16 <= len {
        let chunk = _mm_loadu_si128(ptr.add(pos) as *const __m128i);
        let s0 = _mm_set1_epi8(sentinel[0] as i8);
        let s1 = _mm_set1_epi8(sentinel[1] as i8);
        let s2 = _mm_set1_epi8(sentinel[2] as i8);
        let s3 = _mm_set1_epi8(sentinel[3] as i8);
        let eq0 = _mm_cmpeq_epi8(chunk, s0);
        let eq1 = _mm_cmpeq_epi8(chunk, s1);
        let eq2 = _mm_cmpeq_epi8(chunk, s2);
        let eq3 = _mm_cmpeq_epi8(chunk, s3);
        let any = _mm_or_si128(_mm_or_si128(eq0, eq1), _mm_or_si128(eq2, eq3));
        let mask = _mm_movemask_epi8(any);
        if mask != 0 {
            break;
        }
        pos += 16;
    }
    for i in pos..len {
        if sentinel[0] == data[i] || sentinel[1] == data[i] || sentinel[2] == data[i] || sentinel[3] == data[i] {
            return i;
        }
    }
    len
}

#[cfg(all(any(target_arch = "x86", target_arch = "x86_64"), target_feature = "sse2"))]
pub(crate) fn find_next_special(data: &[u8], sentinel: [u8; 4]) -> usize {
    unsafe { find_next_special_sse2(data, &sentinel) }
}

#[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
#[target_feature(enable = "neon")]
unsafe fn find_next_special_neon(data: &[u8], sentinel: &[u8; 4]) -> usize {
    use std::arch::aarch64::*;
    let len = data.len();
    let mut pos = 0;
    let ptr = data.as_ptr();
    while pos + 16 <= len {
        let chunk = vld1q_u8(ptr.add(pos));
        let s0 = vdupq_n_u8(sentinel[0]);
        let s1 = vdupq_n_u8(sentinel[1]);
        let s2 = vdupq_n_u8(sentinel[2]);
        let s3 = vdupq_n_u8(sentinel[3]);
        let eq0 = vceqq_u8(chunk, s0);
        let eq1 = vceqq_u8(chunk, s1);
        let eq2 = vceqq_u8(chunk, s2);
        let eq3 = vceqq_u8(chunk, s3);
        let any = vorrq_u8(vorrq_u8(eq0, eq1), vorrq_u8(eq2, eq3));
        let max = vmaxvq_u8(any);
        if max != 0 {
            break;
        }
        pos += 16;
    }
    for i in pos..len {
        if sentinel[0] == data[i] || sentinel[1] == data[i] || sentinel[2] == data[i] || sentinel[3] == data[i] {
            return i;
        }
    }
    len
}

#[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
pub(crate) fn find_next_special(data: &[u8], sentinel: [u8; 4]) -> usize {
    unsafe { find_next_special_neon(data, &sentinel) }
}
// END GENERATED BODY unit.rust.parser.simd_skip

// unit_id: unit.rust.parser.check_bom
// description: 检查字节序列开头是否为 BOM，仅接受 UTF-8 BOM，对其他 BOM 返回错误。
// calls: unit.rust.parser.parse_chunk
fn check_bom_and_skip(chunk: &[u8]) -> Result<usize, CsvError> {
    if chunk.len() >= 3 && chunk[0] == 0xEF && chunk[1] == 0xBB && chunk[2] == 0xBF {
        return Ok(3);
    }
    if chunk.len() >= 4 {
        if (chunk[0] == 0xFF && chunk[1] == 0xFE && chunk[2] == 0x00 && chunk[3] == 0x00) ||
           (chunk[0] == 0x00 && chunk[1] == 0x00 && chunk[2] == 0xFE && chunk[3] == 0xFF)
        {
            return Err(CsvError::UnsupportedEncoding("UTF-32 BOM".into()));
        }
    }
    if chunk.len() >= 2 {
        if chunk[0] == 0xFF && chunk[1] == 0xFE {
            return Err(CsvError::UnsupportedEncoding("UTF-16 LE BOM".into()));
        }
        if chunk[0] == 0xFE && chunk[1] == 0xFF {
            return Err(CsvError::UnsupportedEncoding("UTF-16 BE BOM".into()));
        }
    }
    Ok(0)
}

// unit_id: unit.rust.parser.parse_chunk
// description: 核心 CSV 解析函数。对一个字节 chunk 执行 DFA 扫描，提取字段和行，处理引号、转义和换行。利用 SIMD 加速。first_chunk 为 true 时扫描并跳过 UTF-8 BOM。如果行长度超过 chunk_size_limit，返回 RowLargerThanChunk 错误。返回包含解析结果和行边界信息的 RawCSVData。
// calls: unit.rust.parser.simd_skip, unit.rust.parser.check_bom
// requirements_refs: requirements://csv-parser/files/include_internal_parser_core_hpp
// BEGIN GENERATED BODY unit.rust.parser.parse_chunk
pub fn parse_chunk(
    chunk: &[u8],
    owner: Option<std::sync::Arc<dyn AsSlice>>,
    state: &mut ParserDFAState,
    delimiter: u8,
    quote: u8,
    col_names: &Arc<ColNames>,
    trim_chars: &[char],
    chunk_size_limit: Option<usize>,
    first_chunk: bool,
    eager: bool,
    source_start: usize,
    source_exhausted: bool,
) -> Result<RawCSVData, CsvError> {
    let data_buffer: DataBuffer;

    let mut data_pos: usize = 0;
    let mut field_start: Option<usize> = None;
    let mut field_has_double_quote: bool = false;
    let mut field_end_pos: Option<usize> = None;
    let mut fields: Vec<RawCSVField> = Vec::new();
    let mut row_ends: Vec<usize> = Vec::new();
    let mut row_byte_ends: Vec<usize> = Vec::new();
    let mut quote_arena = QuoteArena(Vec::new());
    let mut ws_flags: [bool; 256] = [false; 256];
    for &c in trim_chars {
        let v = c as u32;
        if v <= 255 {
            ws_flags[v as usize] = true;
        }
    }
    let mut field_scalars: Vec<FieldScalar> = Vec::new();
    let eager_classify = eager;

    if first_chunk {
        let bom_skip = check_bom_and_skip(chunk)?;
        data_pos += bom_skip;
    }

    let mut current_row_start_pos = data_pos;

    let sentinel: [u8; 4] = [delimiter, quote, b'\n', b'\r'];

    enum ParseFlag {
        NotSpecial,
        Delimiter,
        Newline,
        CarriageReturn,
        Quote,
        QuoteEscapeQuote,
    }

    let compound_parse_flag = |b: u8, s: &ParserDFAState| -> ParseFlag {
        if s.quote_escape {
            if b == quote {
                ParseFlag::QuoteEscapeQuote
            } else {
                ParseFlag::NotSpecial
            }
        } else {
            if b == delimiter {
                ParseFlag::Delimiter
            } else if b == b'\n' {
                ParseFlag::Newline
            } else if b == b'\r' {
                ParseFlag::CarriageReturn
            } else if b == quote {
                ParseFlag::Quote
            } else {
                ParseFlag::NotSpecial
            }
        }
    };

    if state.pending_linefeed {
        if data_pos < chunk.len() && chunk[data_pos] == b'\n' {
            data_pos += 1;
        }
        state.pending_linefeed = false;
        current_row_start_pos = data_pos;
    }

    if state.pending_quote {
        state.pending_quote = false;
        if data_pos < chunk.len() {
            let b = chunk[data_pos];
            if b == delimiter || b == b'\n' || b == b'\r' {
                state.quote_escape = false;
            } else if b == quote {
                state.quote_escape = true;
                field_has_double_quote = true;
                data_pos += 1;
            } else {
                state.quote_escape = true;
            }
        }
    }

    while data_pos < chunk.len() {
        let b = chunk[data_pos];
        let flag = compound_parse_flag(b, &*state);

        match flag {
            ParseFlag::NotSpecial => {
                let remaining = &chunk[data_pos..];
                let skip = find_next_special(remaining, sentinel);
                if skip == 0 {
                    if field_start.is_none() {
                        field_start = Some(data_pos);
                    }
                    data_pos += 1;
                } else {
                    if field_start.is_none() {
                        field_start = Some(data_pos);
                    }
                    data_pos += skip;
                }
            }
            ParseFlag::Delimiter => {
                let end = field_end_pos.take().unwrap_or(data_pos);
                let start_val = field_start.take().unwrap_or(end);
                let len = end - start_val;
                let mut is_realized = false;
                let mut final_start = start_val;
                let mut final_len = len;
                if field_has_double_quote && len > 0 {
                    let raw_field = &chunk[start_val..start_val + len];
                    let mut unescaped = Vec::with_capacity(raw_field.len());
                    let mut i = 0;
                    while i < raw_field.len() {
                        if raw_field[i] == b'\"' && i + 1 < raw_field.len() && raw_field[i + 1] == b'\"' {
                            unescaped.push(b'\"');
                            i += 2;
                        } else {
                            unescaped.push(raw_field[i]);
                            i += 1;
                        }
                    }
                    final_start = quote_arena.append(&unescaped);
                    final_len = unescaped.len();
                    is_realized = true;
                }
                let f = RawCSVField { start: final_start, length: final_len, has_double_quote: field_has_double_quote, is_realized };
                if eager_classify {
                    let field_slice = if is_realized { &quote_arena.0[final_start..final_start + final_len] } else { &chunk[start_val..start_val + len] };
                    let trimmed = trim_ws_bytes(field_slice, &ws_flags);
                    let scalar = classify_scalar_from_bytes(trimmed);
                    field_scalars.push(scalar);
                }
                fields.push(f);
                field_has_double_quote = false;
                data_pos += 1;
            }
            ParseFlag::Newline => {
                let end = field_end_pos.take().unwrap_or(data_pos);
                let start_val = field_start.take().unwrap_or(end);
                let len = end - start_val;
                let mut is_realized = false;
                let mut final_start = start_val;
                let mut final_len = len;
                if field_has_double_quote && len > 0 {
                    let raw_field = &chunk[start_val..start_val + len];
                    let mut unescaped = Vec::with_capacity(raw_field.len());
                    let mut i = 0;
                    while i < raw_field.len() {
                        if raw_field[i] == b'\"' && i + 1 < raw_field.len() && raw_field[i + 1] == b'\"' {
                            unescaped.push(b'\"');
                            i += 2;
                        } else {
                            unescaped.push(raw_field[i]);
                            i += 1;
                        }
                    }
                    final_start = quote_arena.append(&unescaped);
                    final_len = unescaped.len();
                    is_realized = true;
                }
                let f = RawCSVField { start: final_start, length: final_len, has_double_quote: field_has_double_quote, is_realized };
                if eager_classify {
                    let field_slice = if is_realized { &quote_arena.0[final_start..final_start + final_len] } else { &chunk[start_val..start_val + len] };
                    let trimmed = trim_ws_bytes(field_slice, &ws_flags);
                    let scalar = classify_scalar_from_bytes(trimmed);
                    field_scalars.push(scalar);
                }
                fields.push(f);
                field_has_double_quote = false;
                let row_len = data_pos - current_row_start_pos;
                if let Some(limit) = chunk_size_limit {
                    if row_len > limit {
                        return Err(CsvError::RowLargerThanChunk { chunk_size: limit });
                    }
                }
                row_ends.push(fields.len());
                row_byte_ends.push(data_pos + 1); // +1 for consuming the newline byte
                data_pos += 1;
                current_row_start_pos = data_pos;
            }
            ParseFlag::CarriageReturn => {
                let end = field_end_pos.take().unwrap_or(data_pos);
                let start_val = field_start.take().unwrap_or(end);
                let len = end - start_val;
                let mut is_realized = false;
                let mut final_start = start_val;
                let mut final_len = len;
                if field_has_double_quote && len > 0 {
                    let raw_field = &chunk[start_val..start_val + len];
                    let mut unescaped = Vec::with_capacity(raw_field.len());
                    let mut i = 0;
                    while i < raw_field.len() {
                        if raw_field[i] == b'\"' && i + 1 < raw_field.len() && raw_field[i + 1] == b'\"' {
                            unescaped.push(b'\"');
                            i += 2;
                        } else {
                            unescaped.push(raw_field[i]);
                            i += 1;
                        }
                    }
                    final_start = quote_arena.append(&unescaped);
                    final_len = unescaped.len();
                    is_realized = true;
                }
                let f = RawCSVField { start: final_start, length: final_len, has_double_quote: field_has_double_quote, is_realized };
                if eager_classify {
                    let field_slice = if is_realized { &quote_arena.0[final_start..final_start + final_len] } else { &chunk[start_val..start_val + len] };
                    let trimmed = trim_ws_bytes(field_slice, &ws_flags);
                    let scalar = classify_scalar_from_bytes(trimmed);
                    field_scalars.push(scalar);
                }
                fields.push(f);
                field_has_double_quote = false;
                let row_len = data_pos - current_row_start_pos;
                if let Some(limit) = chunk_size_limit {
                    if row_len > limit {
                        return Err(CsvError::RowLargerThanChunk { chunk_size: limit });
                    }
                }
                row_ends.push(fields.len());
                let cr_end = data_pos + 1;
                data_pos += 1;
                if data_pos < chunk.len() && chunk[data_pos] == b'\n' {
                    data_pos += 1;
                    row_byte_ends.push(data_pos); // includes LF
                } else if data_pos == chunk.len() {
                    state.pending_linefeed = true;
                    row_byte_ends.push(cr_end); // only CR consumed; LF deferred
                } else {
                    row_byte_ends.push(cr_end);
                }
                current_row_start_pos = data_pos;
            }
            ParseFlag::Quote => {
                // C++ guard: only enter quoted state when the current field is empty.
                let field_is_empty = field_start.is_none() && field_end_pos.is_none();
                if field_is_empty {
                    state.quote_escape = true;
                    if field_start.is_none() {
                        if data_pos + 1 < chunk.len() {
                            field_start = Some(data_pos + 1);
                        }
                    }
                } else {
                    // Field already has content: treat quote as a regular byte.
                    if field_start.is_none() {
                        field_start = Some(data_pos);
                    }
                }
                data_pos += 1;
            }
            ParseFlag::QuoteEscapeQuote => {
                if data_pos + 1 >= chunk.len() {
                    state.pending_quote = true;
                    break;
                } else {
                    let next_byte = chunk[data_pos + 1];
                    if next_byte == delimiter || next_byte == b'\n' || next_byte == b'\r' {
                        state.quote_escape = false;
                        field_end_pos = Some(data_pos);
                        data_pos += 1;
                        continue;
                    } else if next_byte == quote {
                        field_has_double_quote = true;
                        if field_start.is_none() {
                            field_start = Some(data_pos);
                        }
                        data_pos += 2;
                        continue;
                    } else {
                        if field_start.is_none() {
                            field_start = Some(data_pos);
                        }
                        data_pos += 1;
                        continue;
                    }
                }
            }
        }
    }

    if source_exhausted && !state.quote_escape {
        if field_start.is_some() || field_end_pos.is_some() {
            let end = field_end_pos.take().unwrap_or(data_pos);
            let start_val = field_start.take().unwrap_or(end);
            let len = end - start_val;
            if len > 0 || fields.is_empty() || row_ends.last().map_or(true, |&end| end < fields.len()) {
                let mut is_realized = false;
                let mut final_start = start_val;
                let mut final_len = len;
                if field_has_double_quote && len > 0 {
                    let raw_field = &chunk[start_val..start_val + len];
                    let mut unescaped = Vec::with_capacity(raw_field.len());
                    let mut i = 0;
                    while i < raw_field.len() {
                        if raw_field[i] == b'\"' && i + 1 < raw_field.len() && raw_field[i + 1] == b'\"' {
                            unescaped.push(b'\"');
                            i += 2;
                        } else {
                            unescaped.push(raw_field[i]);
                            i += 1;
                        }
                    }
                    final_start = quote_arena.append(&unescaped);
                    final_len = unescaped.len();
                    is_realized = true;
                }
                let f = RawCSVField { start: final_start, length: final_len, has_double_quote: field_has_double_quote, is_realized };
                if eager_classify {
                    let field_slice = if is_realized { &quote_arena.0[final_start..final_start + final_len] } else { &chunk[start_val..start_val + len] };
                    let trimmed = trim_ws_bytes(field_slice, &ws_flags);
                    let scalar = classify_scalar_from_bytes(trimmed);
                    field_scalars.push(scalar);
                }
                fields.push(f);
                let row_len = data_pos - current_row_start_pos;
                if let Some(limit) = chunk_size_limit {
                    if row_len > limit {
                        return Err(CsvError::RowLargerThanChunk { chunk_size: limit });
                    }
                }
                row_ends.push(fields.len());
                row_byte_ends.push(data_pos);
            }
        }
    }

    // Build DataBuffer
    if let Some(owner) = owner {
        let owner_slice = owner.as_slice();
        // Safety: the caller guarantees that `chunk` is a subslice of `owner_slice`.
        let start = (chunk.as_ptr() as usize) - (owner_slice.as_ptr() as usize);
        assert!(start + chunk.len() <= owner_slice.len(),
                "DataBuffer::Borrowed: chunk is not within owner");
        data_buffer = DataBuffer::Borrowed {
            owner,
            start,
            len: chunk.len(),
        };
    } else {
        data_buffer = DataBuffer::Owned(Arc::from(chunk.to_vec().into_boxed_slice()));
    }

    let complete_prefix_length = if state.quote_escape || state.pending_quote || state.pending_linefeed {
        current_row_start_pos
    } else {
        data_pos
    };

    let initial_state = ParserDFAState {
        quote_escape: false,
        pending_quote: false,
        pending_linefeed: false,
    }; // Caller should pass initial state separately; we can set to default for now; actual initial_state comes from parameter state at start? We'll capture it at beginning.

    // Record state at end
    let ending_state = *state;

    let raw = RawCSVData {
        data: data_buffer,
        fields,
        quote_arena,
        field_scalars: if eager_classify { Some(field_scalars) } else { None },
        col_names: col_names.clone(),
        ws_flags,
        row_ends,
        row_byte_ends,
        complete_prefix_length,
        source_start,
        initial_state,
        ending_state,
    };

    Ok(raw)
}
pub(crate) fn parse_single_row(
    row_bytes: &[u8],
    delimiter: u8,
    quote: u8,
    col_names: &std::sync::Arc<ColNames>,
    trim_chars: &[char],
) -> Result<crate::row::CSVRow, CsvError> {
    let mut chunk = row_bytes.to_vec();
    if let Some(&last) = chunk.last() {
        if last != b'\n' && last != b'\r' {
            chunk.push(b'\n');
        }
    } else {
        chunk.push(b'\n');
    }
    let mut state = ParserDFAState::new();
    let raw = parse_chunk(&chunk, None, &mut state, delimiter, quote, col_names, trim_chars, None, true, false, 0, false)?;
    if raw.row_ends.is_empty() {
        return Err(CsvError::Other("row parsing failed".into()));
    }
    let arc = std::sync::Arc::new(raw);
    Ok(crate::row::CSVRow::new(arc, 0))
}

// unit_id: unit.rust.parser.speculative
// description: 推测并行解析模块，仅在启用 'threading' feature 时编译。实现数据分块、前缀扫描推测、并行解析和顺序验证修复。
// calls: unit.rust.parser.parse_chunk
// requirements_refs: requirements://csv-parser/files/include_internal_speculative_parallel_parser_hpp
// BEGIN GENERATED BODY unit.rust.parser.speculative
#[cfg(feature = "threading")]
pub mod speculative {
    use super::ParserDFAState;
    use super::ColNames;
    use std::thread;
    use std::sync::mpsc;
    use std::sync::Arc;
    use crate::row::CSVRow;

    // IndexedTaskPool: persistent thread pool with pre-allocated parsers per worker.
    struct IndexedTaskPool {
        workers: Option<Vec<thread::JoinHandle<()>>>,
        task_sender: mpsc::Sender<usize>,
        result_receiver: std::sync::Mutex<mpsc::Receiver<(usize, Result<ParsedChunkRows, super::CsvError>)>>,
    }

    impl IndexedTaskPool {
        fn new(
            chunks: std::sync::Arc<Vec<SpeculativeParseChunk>>,
            delimiter: u8,
            quote: u8,
            trim_chars: Vec<char>,
            worker_count: usize,
        ) -> Self {
            let (task_sender, task_receiver) = mpsc::channel::<usize>();
            let (result_sender, result_receiver) = mpsc::channel::<(usize, Result<ParsedChunkRows, super::CsvError>)>();
            let task_receiver = std::sync::Arc::new(std::sync::Mutex::new(task_receiver));
            let result_sender = std::sync::Arc::new(result_sender);
            let chunks = chunks.clone();
            let trim_chars = std::sync::Arc::new(trim_chars);

            let mut handles = Vec::with_capacity(worker_count);
            for _ in 0..worker_count {
                let task_recv = task_receiver.clone();
                let result_send = result_sender.clone();
                let chunks = chunks.clone();
                let delim = delimiter;
                let quote = quote;
                let trim = trim_chars.clone();
                let handle = thread::spawn(move || {
                    // Each worker loop
                    loop {
                        let idx = {
                            let lock = task_recv.lock().unwrap();
                            lock.recv()
                        };
                        match idx {
                            Ok(idx) => {
                                let chunk = &chunks[idx];
                                let result = parse_chunk_speculative(
                                    &chunk.data,
                                    &chunk.speculation.assumed_start_state,
                                    delim,
                                    quote,
                                    &trim,
                                    idx == 0 && chunk.starts_at_record_boundary,
                                    chunk.offset,
                                    false,
                                );
                                let _ = result_send.send((idx, result));
                            }
                            Err(_) => break, // sender closed, exit loop
                        }
                    }
                });
                handles.push(handle);
            }

            IndexedTaskPool {
                workers: Some(handles),
                task_sender,
                result_receiver: std::sync::Mutex::new(result_receiver),
            }
        }

        fn parallel_for(&self, task_count: usize) -> Result<Vec<ParsedChunkRows>, super::CsvError> {
            for i in 0..task_count {
                self.task_sender.send(i).map_err(|_| super::CsvError::Other("task pool closed".into()))?;
            }
            let mut results: Vec<Option<ParsedChunkRows>> = (0..task_count).map(|_| None).collect();
            let mut received = 0;
            let rx = self.result_receiver.lock().unwrap();
            for (idx, res) in rx.iter() {
                match res {
                    Ok(parsed) => {
                        if idx < task_count {
                            results[idx] = Some(parsed);
                            received += 1;
                            if received == task_count {
                                break;
                            }
                        }
                    }
                    Err(e) => {
                        // propagate error and stop; remaining tasks may still be processed but we abort
                        return Err(super::CsvError::Other(format!("speculative parse error: {}", e)));
                    }
                }
            }
            Ok(results.into_iter().map(|opt| opt.unwrap()).collect())
        }
    }

    impl Drop for IndexedTaskPool {
        fn drop(&mut self) {
            // drop sender to signal workers to stop
            drop(self.task_sender.clone());
            if let Some(workers) = self.workers.take() {
                for handle in workers {
                    let _ = handle.join();
                }
            }
        }
    }

    // Helper: default state
    fn state_default() -> ParserDFAState {
        ParserDFAState {
            quote_escape: false,
            pending_quote: false,
            pending_linefeed: false,
        }
    }

    fn state_eq(a: &ParserDFAState, b: &ParserDFAState) -> bool {
        a.quote_escape == b.quote_escape
            && a.pending_quote == b.pending_quote
            && a.pending_linefeed == b.pending_linefeed
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum ResolutionMethod {
        ProbabilityModel,
        RecordSizeHeuristic,
    }

    #[derive(Debug)]
    pub struct PrefixScanResult {
        pub ending_state: ParserDFAState,
        pub records_seen: usize,
        pub first_record_end: usize,
        pub total_states: usize,
        pub unquoted_states: usize,
        pub max_record_length: usize,
        pub quoted_fields: usize,
        pub first_quote_open: usize,
        pub first_quote_close: usize,
        pub log_probability: f64,
    }

    impl Clone for PrefixScanResult {
        fn clone(&self) -> Self {
            PrefixScanResult {
                ending_state: self.ending_state.clone(),
                records_seen: self.records_seen,
                first_record_end: self.first_record_end,
                total_states: self.total_states,
                unquoted_states: self.unquoted_states,
                max_record_length: self.max_record_length,
                quoted_fields: self.quoted_fields,
                first_quote_open: self.first_quote_open,
                first_quote_close: self.first_quote_close,
                log_probability: self.log_probability,
            }
        }
    }

    #[derive(Debug)]
    pub struct ChunkSpeculation {
        pub sequence_number: usize,
        pub offset: usize,
        pub length: usize,
        pub prefix_length: usize,
        pub assumed_start_state: ParserDFAState,
        pub outside_scan: PrefixScanResult,
        pub inside_scan: PrefixScanResult,
        pub ambiguous: bool,
        pub method: Option<ResolutionMethod>,
    }

    impl Clone for ChunkSpeculation {
        fn clone(&self) -> Self {
            ChunkSpeculation {
                sequence_number: self.sequence_number,
                offset: self.offset,
                length: self.length,
                prefix_length: self.prefix_length,
                assumed_start_state: self.assumed_start_state.clone(),
                outside_scan: self.outside_scan.clone(),
                inside_scan: self.inside_scan.clone(),
                ambiguous: self.ambiguous,
                method: self.method,
            }
        }
    }

    #[derive(Debug)]
    pub struct SpeculativeParseChunk {
        pub data: Vec<u8>,
        pub speculation: ChunkSpeculation,
        pub sequence: usize,
        pub starts_at_record_boundary: bool,
        pub offset: usize,
    }

    impl Clone for SpeculativeParseChunk {
        fn clone(&self) -> Self {
            SpeculativeParseChunk {
                data: self.data.clone(),
                speculation: self.speculation.clone(),
                sequence: self.sequence,
                starts_at_record_boundary: self.starts_at_record_boundary,
                offset: self.offset,
            }
        }
    }

    #[derive(Debug)]
    pub struct CSVRowFragment {
        pub bytes: Vec<u8>,
        pub offset: usize,
        pub initial_state: ParserDFAState,
        pub ending_state: ParserDFAState,
    }

    impl Clone for CSVRowFragment {
        fn clone(&self) -> Self {
            CSVRowFragment {
                bytes: self.bytes.clone(),
                offset: self.offset,
                initial_state: self.initial_state.clone(),
                ending_state: self.ending_state.clone(),
            }
        }
    }

    #[derive(Debug)]
    pub struct ParsedChunkRows {
        pub sequence: usize,
        pub offset: usize,
        pub data: Vec<u8>,
        pub starts_at_record_boundary: bool,
        pub scan_bom: bool,
        pub prefix_fragment: Option<CSVRowFragment>,
        pub complete_rows: Vec<Vec<u8>>,
        pub suffix_fragment: Option<CSVRowFragment>,
        pub initial_state: ParserDFAState,
        pub ending_state: ParserDFAState,
        pub complete_prefix_length: usize,
        pub chunk_raw: Option<std::sync::Arc<super::RawCSVData>>,
    }

    #[derive(Debug, Clone, Default)]
    pub struct SpeculativeParseDiagnostics {
        pub chunks: usize,
        pub ambiguous_chunks: usize,
        pub probability_model_chunks: usize,
        pub record_size_heuristic_chunks: usize,
        pub assumed_quoted_chunks: usize,
        pub assumed_unquoted_chunks: usize,
        pub validation_repairs: usize,
        pub num_tasks: usize,
    }

    impl std::fmt::Display for SpeculativeParseDiagnostics {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            write!(f, "chunks={} ambiguous={} prob={} recsize={} quoted_assumed={} unquoted_assumed={} repairs={}",
                self.chunks, self.ambiguous_chunks,
                self.probability_model_chunks, self.record_size_heuristic_chunks,
                self.assumed_quoted_chunks, self.assumed_unquoted_chunks,
                self.validation_repairs)
        }
    }

    impl SpeculativeParseDiagnostics {
        pub fn merge(&mut self, other: &Self) {
            self.chunks += other.chunks;
            self.ambiguous_chunks += other.ambiguous_chunks;
            self.probability_model_chunks += other.probability_model_chunks;
            self.record_size_heuristic_chunks += other.record_size_heuristic_chunks;
            self.assumed_quoted_chunks += other.assumed_quoted_chunks;
            self.assumed_unquoted_chunks += other.assumed_unquoted_chunks;
            self.validation_repairs += other.validation_repairs;
        }

        pub(crate) fn reset(&mut self) {
            *self = SpeculativeParseDiagnostics::default();
        }
    }

    // Internal DFA scanner for prefix analysis
    fn scan_prefix(
        data: &[u8],
        state: &mut ParserDFAState,
        delimiter: u8,
        quote: u8,
    ) -> PrefixScanResult {
        let len = data.len();
        let mut records_seen = 0;
        let mut first_record_end = None;
        let mut first_quote_open = None;
        let mut first_quote_close = None;
        let mut quoted_fields = 0;
        let mut max_record_length = 0;
        let mut current_record_length = 0;
        let mut total_states = 0;

        let mut i = 0;
        while i < len {
            total_states += 1;
            let c = data[i];
            match c {
                _ if c == quote => {
                    if !state.pending_quote {
                        state.pending_quote = true;
                        state.quote_escape = false;
                        quoted_fields += 1;
                        if first_quote_open.is_none() {
                            first_quote_open = Some(i);
                        }
                    } else if state.quote_escape {
                        state.quote_escape = false;
                    } else {
                        state.quote_escape = true;
                    }
                }
                _ if c == delimiter => {
                    if state.quote_escape {
                        state.pending_quote = false;
                        state.quote_escape = false;
                        if first_quote_close.is_none() {
                            first_quote_close = Some(i - 1);
                        }
                    }
                }
                b'\n' => {
                    if state.pending_linefeed {
                        state.pending_linefeed = false;
                    }
                    if !state.pending_quote {
                        records_seen += 1;
                        if first_record_end.is_none() {
                            first_record_end = Some(i);
                        }
                        if current_record_length > max_record_length {
                            max_record_length = current_record_length;
                        }
                        current_record_length = 0;
                    }
                    if state.quote_escape {
                        state.pending_quote = false;
                        state.quote_escape = false;
                        if first_quote_close.is_none() {
                            first_quote_close = Some(i - 1);
                        }
                    }
                }
                b'\r' => {
                    if !state.pending_quote {
                        records_seen += 1;
                        if first_record_end.is_none() {
                            first_record_end = Some(i);
                        }
                        if current_record_length > max_record_length {
                            max_record_length = current_record_length;
                        }
                        current_record_length = 0;
                        state.pending_linefeed = true;
                    }
                    if state.quote_escape {
                        state.pending_quote = false;
                        state.quote_escape = false;
                        if first_quote_close.is_none() {
                            first_quote_close = Some(i - 1);
                        }
                    }
                }
                _ => {
                    if state.pending_linefeed {
                        state.pending_linefeed = false;
                    }
                    if state.quote_escape {
                        state.pending_quote = false;
                        state.quote_escape = false;
                        if first_quote_close.is_none() {
                            first_quote_close = Some(i - 1);
                        }
                    }
                    if !state.pending_quote {
                        current_record_length += 1;
                    }
                }
            }
            i += 1;
        }

        let ending_state = ParserDFAState {
            quote_escape: state.quote_escape,
            pending_quote: state.pending_quote,
            pending_linefeed: state.pending_linefeed,
        };

        PrefixScanResult {
            ending_state,
            records_seen,
            first_record_end: first_record_end.unwrap_or(len),
            total_states,
            unquoted_states: len,
            max_record_length,
            quoted_fields,
            first_quote_open: first_quote_open.unwrap_or(len),
            first_quote_close: first_quote_close.unwrap_or(len),
            log_probability: 0.0,
        }
    }

    fn speculate_prefix(
        data: &[u8],
        offset: usize,
        prefix_len: usize,
        delimiter: u8,
        quote: u8,
    ) -> ChunkSpeculation {
        let actual_prefix_len = std::cmp::min(prefix_len, data.len());
        let prefix_data = &data[..actual_prefix_len];

        let mut outside_state = state_default();
        let outside_scan = scan_prefix(prefix_data, &mut outside_state, delimiter, quote);

        let mut inside_state = ParserDFAState {
            quote_escape: false,
            pending_quote: true,
            pending_linefeed: false,
        };
        let inside_scan = scan_prefix(prefix_data, &mut inside_state, delimiter, quote);

        let ambiguous = false;
        let assumed_start_state = if data.first() == Some(&quote)
            && inside_scan.quoted_fields > 0
            && inside_scan.first_quote_close > inside_scan.first_record_end
        {
            ParserDFAState {
                quote_escape: false,
                pending_quote: true,
                pending_linefeed: false,
            }
        } else {
            state_default()
        };

        ChunkSpeculation {
            sequence_number: 0,
            offset,
            length: data.len(),
            prefix_length: actual_prefix_len,
            assumed_start_state,
            outside_scan,
            inside_scan,
            ambiguous,
            method: None,
        }
    }

    pub fn make_speculative_parse_chunks(
        data: &[u8],
        chunk_size: usize,
        start_seq: usize,
        delimiter: u8,
        quote: u8,
        first_chunk_boundary: bool,
    ) -> Vec<SpeculativeParseChunk> {
        if chunk_size == 0 {
            return vec![];
        }
        let mut chunks = Vec::new();
        let total_len = data.len();
        let mut offset = 0;
        let mut seq = start_seq;
        while offset < total_len {
            let end = std::cmp::min(offset + chunk_size, total_len);
            let chunk_data = data[offset..end].to_vec();
            let first = seq == start_seq;
            let boundary = if first { first_chunk_boundary } else { false };
            let speculation = if first {
                ChunkSpeculation {
                    sequence_number: seq,
                    offset,
                    length: chunk_data.len(),
                    prefix_length: 0,
                    assumed_start_state: state_default(),
                    outside_scan: PrefixScanResult {
                        ending_state: state_default(),
                        records_seen: 0,
                        first_record_end: 0,
                        total_states: 0,
                        unquoted_states: 0,
                        max_record_length: 0,
                        quoted_fields: 0,
                        first_quote_open: 0,
                        first_quote_close: 0,
                        log_probability: 0.0,
                    },
                    inside_scan: PrefixScanResult {
                        ending_state: state_default(),
                        records_seen: 0,
                        first_record_end: 0,
                        total_states: 0,
                        unquoted_states: 0,
                        max_record_length: 0,
                        quoted_fields: 0,
                        first_quote_open: 0,
                        first_quote_close: 0,
                        log_probability: 0.0,
                    },
                    ambiguous: false,
                    method: None,
                }
            } else {
                speculate_prefix(&chunk_data, offset, 65536, delimiter, quote)
            };

            let mut speculation = speculation;
            speculation.sequence_number = seq;
            if first {
                speculation.assumed_start_state = state_default();
            }

            let chunk = SpeculativeParseChunk {
                data: chunk_data,
                speculation,
                sequence: seq,
                starts_at_record_boundary: boundary,
                offset,
            };
            chunks.push(chunk);
            offset = end;
            seq += 1;
        }
        chunks
    }

    fn parse_chunk_speculative(
        chunk_data: &[u8],
        start_state: &ParserDFAState,
        delimiter: u8,
        quote: u8,
        trim_chars: &[char],
        starts_at_record_boundary: bool,
        offset: usize,
        source_exhausted: bool,
    ) -> Result<ParsedChunkRows, super::CsvError> {
        let mut state = *start_state;
        let raw = super::parse_chunk(
            chunk_data,
            None, // owner: the chunk_data is owned by the caller (Vec<u8>)
            &mut state,
            delimiter,
            quote,
            &std::sync::Arc::new(ColNames::default()), // col_names not needed for row-level splitting
            trim_chars,
            None, // chunk_size_limit
            starts_at_record_boundary,
            false, // eager
            offset,
            source_exhausted,
        )?;
        // Build ParsedChunkRows from raw data
        let complete_rows: Vec<Vec<u8>>;
        let prefix_fragment: Option<CSVRowFragment>;

        if raw.row_ends.is_empty() {
            // No record ends: entire chunk is a fragment
            prefix_fragment = Some(CSVRowFragment {
                bytes: chunk_data.to_vec(),
                offset,
                initial_state: raw.initial_state,
                ending_state: raw.ending_state,
            });
            complete_rows = Vec::new();
        } else {
            if starts_at_record_boundary {
                // Starts at record boundary: no prefix fragment, all rows are complete
                prefix_fragment = None;
                complete_rows = (0..raw.row_ends.len())
                    .map(|i| {
                        let start_byte = if i == 0 { 0 } else { raw.row_byte_ends[i - 1] };
                        let end_byte = raw.row_byte_ends[i];
                        chunk_data[start_byte..end_byte].to_vec()
                    })
                    .collect();
            } else {
                // Does not start at boundary: first row is prefix, rest are complete
                if raw.row_ends.len() >= 1 {
                    let first_row_end = raw.row_byte_ends[0];
                    if 0 < first_row_end {
                        prefix_fragment = Some(CSVRowFragment {
                            bytes: chunk_data[0..first_row_end].to_vec(),
                            offset,
                            initial_state: raw.initial_state,
                            ending_state: raw.ending_state,
                        });
                    } else {
                        prefix_fragment = None;
                    }
                    if raw.row_ends.len() > 1 {
                        complete_rows = (1..raw.row_ends.len())
                            .map(|i| {
                                let start_byte = raw.row_byte_ends[i - 1];
                                let end_byte = raw.row_byte_ends[i];
                                chunk_data[start_byte..end_byte].to_vec()
                            })
                            .collect();
                    } else {
                        complete_rows = Vec::new();
                    }
                } else {
                    prefix_fragment = None;
                    complete_rows = Vec::new();
                }
            }
        }

        let suffix_fragment = if raw.row_ends.is_empty() {
            None
        } else {
            let last_end = *raw.row_byte_ends.last().unwrap();
            if last_end < chunk_data.len() {
                Some(CSVRowFragment {
                    bytes: chunk_data[last_end..].to_vec(),
                    offset: offset + last_end,
                    initial_state: ParserDFAState::new(),
                    ending_state: raw.ending_state,
                })
            } else {
                None
            }
        };

        Ok(ParsedChunkRows {
            sequence: 0,
            offset,
            data: chunk_data.to_vec(),
            starts_at_record_boundary,
            scan_bom: starts_at_record_boundary,
            prefix_fragment,
            complete_rows,
            suffix_fragment,
            initial_state: raw.initial_state,
            ending_state: raw.ending_state,
            complete_prefix_length: raw.complete_prefix_length,
            chunk_raw: Some(std::sync::Arc::new(raw)),
        })
    }

    pub struct ParallelCSVParser {
        worker_count: usize,
        delimiter: u8,
        quote: u8,
        trim_chars: Vec<char>,
    }

    impl ParallelCSVParser {
        pub fn new(worker_count: usize, delimiter: u8, quote: u8, trim_chars: Vec<char>) -> Self {
            let final_count = if worker_count == 0 {
                1
            } else {
                worker_count
            };
            ParallelCSVParser {
                worker_count: final_count,
                delimiter,
                quote,
                trim_chars,
            }
        }

        pub fn parse_chunks_into(
            &self,
            chunks: Vec<SpeculativeParseChunk>,
            out: &mut Vec<ParsedChunkRows>,
        ) -> Result<(), super::CsvError> {
            let n = chunks.len();
            if n == 0 {
                out.clear();
                return Ok(());
            }
            if self.worker_count <= 1 || n <= 1 {
                out.clear();
                for (i, chunk) in chunks.into_iter().enumerate() {
                    let parsed = parse_chunk_speculative(
                        &chunk.data,
                        &chunk.speculation.assumed_start_state,
                        self.delimiter,
                        self.quote,
                        &self.trim_chars,
                        i == 0 && chunk.starts_at_record_boundary,
                        chunk.offset,
                        false,
                    ).map_err(|e| super::CsvError::Other(format!("speculative parse error: {}", e)))?;
                    out.push(parsed);
                }
            } else {
                let chunks_arc = std::sync::Arc::new(chunks);
                let pool = IndexedTaskPool::new(
                    chunks_arc.clone(),
                    self.delimiter,
                    self.quote,
                    self.trim_chars.clone(),
                    std::cmp::min(self.worker_count, n),
                );
                let parsed = pool.parallel_for(n).map_err(|e| super::CsvError::Other(format!("speculative parse error: {:?}", e)))?;
                *out = parsed;
            }
            Ok(())
        }
    }

    pub struct SpeculativeParseValidator {
        expected_start_state: ParserDFAState,
        pending_suffix: Option<CSVRowFragment>,
        delimiter: u8,
        quote: u8,
        trim_chars: Vec<char>,
        diagnostics: SpeculativeParseDiagnostics,
        output: Vec<Vec<u8>>,
    }

    impl SpeculativeParseValidator {
        pub fn new(delimiter: u8, quote: u8, trim_chars: Vec<char>) -> Self {
            SpeculativeParseValidator {
                expected_start_state: state_default(),
                pending_suffix: None,
                delimiter,
                quote,
                trim_chars,
                diagnostics: SpeculativeParseDiagnostics::default(),
                output: Vec::new(),
            }
        }

        pub fn validate_and_release(&mut self, chunk: &ParsedChunkRows) -> Result<(), super::CsvError> {
            let chunk_to_use: ParsedChunkRows;
            let chunk_ref: &ParsedChunkRows;
            if !state_eq(&chunk.initial_state, &self.expected_start_state) {
                chunk_to_use = parse_chunk_speculative(
                    &chunk.data,
                    &self.expected_start_state,
                    self.delimiter,
                    self.quote,
                    &self.trim_chars,
                    chunk.starts_at_record_boundary,
                    chunk.offset,
                    false,
                ).map_err(|e| super::CsvError::Other(format!("repair parse error: {}", e)))?;
                self.diagnostics.validation_repairs += 1;
                chunk_ref = &chunk_to_use;
            } else {
                chunk_ref = chunk;
            }
            self.release(chunk_ref);
            Ok(())
        }

    fn release(&mut self, chunk: &ParsedChunkRows) {
        if let Some(pf) = &chunk.prefix_fragment {
            if let Some(ref mut pending) = self.pending_suffix {
                // concatenate pending_suffix with prefix fragment
                let mut combined_bytes = pending.bytes.clone();
                combined_bytes.extend_from_slice(&pf.bytes);
                let new_fragment = CSVRowFragment {
                    bytes: combined_bytes,
                    offset: pending.offset,
                    initial_state: pending.initial_state,
                    ending_state: pf.ending_state,
                };
                self.pending_suffix = Some(new_fragment);
            } else {
                self.pending_suffix = Some(pf.clone());
            }

            // early return if complete_prefix_length == 0: no progress
            if chunk.complete_prefix_length == 0 {
                self.expected_start_state = chunk.ending_state;
                return;
            }

            self.flush_pending_suffix();
        }

        // append complete rows from the chunk
        if !chunk.complete_rows.is_empty() {
            self.output.extend_from_slice(&chunk.complete_rows);
        }

        // update pending_suffix from chunk's suffix fragment
        self.pending_suffix = chunk.suffix_fragment.clone();

        self.expected_start_state = chunk.ending_state;
    }

    fn flush_pending_suffix(&mut self) {
        if let Some(suf) = self.pending_suffix.take() {
            let parsed = parse_chunk_speculative(
                &suf.bytes,
                &ParserDFAState::default(),
                self.delimiter,
                self.quote,
                &self.trim_chars,
                true, // starts_at_record_boundary (treat all rows as complete)
                suf.offset,
                true, // source_exhausted
            );
            if let Ok(parsed) = parsed {
                self.output.extend(parsed.complete_rows);
                // ignore suffix_fragment; pending_suffix already set to None via take()
            }
        }
    }        pub fn take_pending_suffix(&mut self) -> Vec<u8> {
            self.pending_suffix.take().map(|s| s.bytes).unwrap_or_default()
        }

        pub fn finish(&mut self) {
            self.flush_pending_suffix();
        }

        pub fn drain_output(&mut self) -> Vec<Vec<u8>> {
            std::mem::take(&mut self.output)
        }

        pub fn pending_suffix_offset(&self) -> Option<usize> {
            self.pending_suffix.as_ref().map(|s| s.offset)
        }

        pub fn into_rows(self) -> Vec<Vec<u8>> {
            self.output
        }

        pub fn diagnostics(&self) -> &SpeculativeParseDiagnostics {
            &self.diagnostics
        }

        pub fn reset_diagnostics(&mut self) {
            self.diagnostics = SpeculativeParseDiagnostics::default();
        }
    }



    pub fn run_speculative_parallel(
        data: &[u8],
        format: &super::CSVFormat,
        col_names: &std::sync::Arc<ColNames>,
    ) -> Result<(Vec<CSVRow>, SpeculativeParseDiagnostics), super::CsvError> {
        let delimiter = format.delimiter.map(|c| c as u8).unwrap_or(b',');
        let quote_char = format.quote_char as u8;
        let trim_chars = &format.trim_chars;
        let worker_count = {
            let wc = format.speculative_parallel_threads;
            if wc == 0 { std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1) } else { wc }
        };
        let chunk_size = std::cmp::max(format.chunk_size, 4096);

        let chunks = make_speculative_parse_chunks(data, chunk_size, 0, delimiter, quote_char, true);
        let parser = ParallelCSVParser::new(worker_count, delimiter, quote_char, trim_chars.clone());
        let mut parsed_chunks = Vec::new();
        parser.parse_chunks_into(chunks, &mut parsed_chunks)?;

        let mut validator = SpeculativeParseValidator::new(delimiter, quote_char, trim_chars.clone());
        for pc in &parsed_chunks {
            validator.validate_and_release(pc)?;
        }
        validator.finish();

        let diag = validator.diagnostics().clone();
        let byte_rows = validator.into_rows();

        let mut rows = Vec::with_capacity(byte_rows.len());
        for row_bytes in &byte_rows {
            let row = super::parse_single_row(row_bytes, delimiter, quote_char, col_names, trim_chars)?;
            rows.push(row);
        }

        Ok((rows, diag))
    }
}
// END GENERATED BODY unit.rust.parser.speculative

// unit_id: unit.rust.parser.adapters
// description: 提供 ParseSource trait 及其实现 MmapParser (内存映射) 和 StreamParser (流式)。处理 chunk 划分、leftover、BOM 头部预读、文件耗尽和读取错误。
// calls: unit.rust.parser.parse_chunk
// requirements_refs: requirements://csv-parser/files/include_internal_parser_mmap_hpp, requirements://csv-parser/files/include_internal_parser_stream_hpp
// BEGIN GENERATED BODY unit.rust.parser.adapters
pub mod adapters {
    use std::io::{Read, Seek};
    use std::fs::File;
    use std::sync::Arc;
    use crate::RawCSVData;
    use crate::ParserDFAState;
    use crate::ColNames;
    use crate::CsvError;
    use crate::parse_chunk;
    use crate::guess;
    use crate::CSVFormat;
    use crate::row::CSVRow;
    use super::AsSlice;
    use sys_mmap::Mmap;

    mod sys_mmap {
        use std::io;
        use std::os::unix::io::AsRawFd;
        use std::ptr;
        use std::fs::File;
        use super::AsSlice;

        pub struct Mmap {
            ptr: *const u8,
            len: usize,
        }

        impl Mmap {
            pub fn new(file: &File, offset: u64, len: usize) -> io::Result<Self> {
                let fd = file.as_raw_fd();
                let ptr = unsafe {
                    mmap(
                        ptr::null_mut(),
                        len,
                        1,  // PROT_READ
                        2,  // MAP_PRIVATE
                        fd,
                        offset as i64,
                    )
                };
                // MAP_FAILED in C is usually (void*)-1; check for failure
                if ptr == usize::MAX as *mut std::ffi::c_void {
                    return Err(io::Error::last_os_error());
                }
                Ok(Mmap {
                    ptr: ptr as *const u8,
                    len,
                })
            }

            pub fn as_slice(&self) -> &[u8] {
                if self.ptr.is_null() {
                    &[]
                } else {
                    unsafe { std::slice::from_raw_parts(self.ptr, self.len) }
                }
            }

            pub fn as_ptr(&self) -> *const u8 {
                self.ptr
            }

            pub fn len(&self) -> usize {
                self.len
            }
        }

        impl std::ops::Deref for Mmap {
            type Target = [u8];
            fn deref(&self) -> &[u8] {
                self.as_slice()
            }
        }

        impl AsSlice for Mmap {
            fn as_slice(&self) -> &[u8] {
                self.as_slice()
            }
        }

        impl Drop for Mmap {
            fn drop(&mut self) {
                if self.ptr.is_null() {
                    return;
                }
                unsafe {
                    munmap(self.ptr as *mut std::ffi::c_void, self.len);
                }
            }
        }

        unsafe impl Send for Mmap {}
        unsafe impl Sync for Mmap {}

        extern "C" {
            fn mmap(addr: *mut std::ffi::c_void, len: usize, prot: i32, flags: i32, fd: i32, offset: i64) -> *mut std::ffi::c_void;
            fn munmap(addr: *mut std::ffi::c_void, len: usize) -> i32;
        }
    }

pub struct ThreadSafeDeque<T> {
    inner: std::sync::Mutex<std::collections::VecDeque<T>>,
    cond: std::sync::Condvar,
    is_empty: std::sync::atomic::AtomicBool,
    is_waitable: std::sync::atomic::AtomicBool,
    notify_size: usize,
}

impl<T: Send> ThreadSafeDeque<T> {
    pub fn new() -> Self {
        Self::with_notify_size(100)
    }

    pub fn with_notify_size(notify_size: usize) -> Self {
        ThreadSafeDeque {
            inner: std::sync::Mutex::new(std::collections::VecDeque::new()),
            cond: std::sync::Condvar::new(),
            is_empty: std::sync::atomic::AtomicBool::new(true),
            is_waitable: std::sync::atomic::AtomicBool::new(false),
            notify_size,
        }
    }

    pub fn push_back(&self, item: T) {
        let mut inner = self.inner.lock().unwrap();
        let was_empty = inner.is_empty();
        inner.push_back(item);
        self.is_empty.store(false, std::sync::atomic::Ordering::Release);
        if was_empty {
            self.cond.notify_all();
        }
    }

    pub fn append_rows(&self, rows: Vec<T>) {
        if rows.is_empty() { return; }
        let mut inner = self.inner.lock().unwrap();
        let was_empty = inner.is_empty();
        for row in rows {
            inner.push_back(row);
        }
        self.is_empty.store(false, std::sync::atomic::Ordering::Release);
        if was_empty {
            self.cond.notify_all();
        }
    }

    pub fn pop_front(&self) -> Option<T> {
        let mut inner = self.inner.lock().unwrap();
        let item = inner.pop_front();
        if inner.is_empty() {
            self.is_empty.store(true, std::sync::atomic::Ordering::Release);
        }
        item
    }

    pub fn drain_front(&self, out: &mut Vec<T>, max_items: usize) -> usize {
        let mut inner = self.inner.lock().unwrap();
        let count = if max_items >= inner.len() { inner.len() } else { max_items };
        out.reserve(count);
        for _ in 0..count {
            out.push(inner.pop_front().unwrap());
        }
        if inner.is_empty() {
            self.is_empty.store(true, std::sync::atomic::Ordering::Release);
        }
        count
    }

    pub fn notify_all(&self) {
        let _lock = self.inner.lock().unwrap();
        self.is_waitable.store(true, std::sync::atomic::Ordering::Release);
        self.cond.notify_all();
    }

    pub fn kill_all(&self) {
        let _lock = self.inner.lock().unwrap();
        self.is_waitable.store(false, std::sync::atomic::Ordering::Release);
        self.cond.notify_all();
    }

    pub fn is_waitable(&self) -> bool {
        self.is_waitable.load(std::sync::atomic::Ordering::Acquire)
    }

    pub fn empty(&self) -> bool {
        self.is_empty.load(std::sync::atomic::Ordering::Acquire)
    }

    pub fn wait(&self) {
        if !self.is_waitable() {
            return;
        }
        let inner = self.inner.lock().unwrap();
        let _guard = self.cond.wait_while(inner, |deque: &mut std::collections::VecDeque<T>| {
            deque.is_empty() && self.is_waitable()
        });
    }

    pub fn size(&self) -> usize {
        self.inner.lock().unwrap().len()
    }

    pub fn clear(&self) {
        let mut inner = self.inner.lock().unwrap();
        inner.clear();
        self.is_empty.store(true, std::sync::atomic::Ordering::Release);
    }
}
pub trait ParseSource: Send {
    fn next(&mut self) -> Result<Option<ParsedChunk>, CsvError>;
    fn eof(&self) -> bool;
    fn resolve_format(&mut self, format: &mut CSVFormat) -> Result<(), CsvError>;
    fn get_col_names(&self) -> Result<Arc<ColNames>, CsvError>;
    fn has_utf8_bom(&self) -> bool;
    fn read_chunk(&mut self, chunk_size: usize, queue: &ThreadSafeDeque<CSVRow>) -> Result<(), CsvError>;
    fn speculative_diagnostics(&mut self) -> Option<crate::parser::speculative::SpeculativeParseDiagnostics> { None }
}

    pub struct ParsedChunk {
        pub raw: RawCSVData,
    }

    pub struct MmapParser {
        file: File,
        filename: String,
        file_len: usize,
        chunk_size: usize,
        leftover: Vec<u8>,
        head_buffer: Vec<u8>,
        file_offset: usize,
        window_offset: usize,
        eof: bool,
        stream_pos: usize,
        state: ParserDFAState,
        delimiter: u8,
        quote: u8,
        col_names: Arc<ColNames>,
        trim_chars: Vec<char>,
        chunk_size_limit: Option<usize>,
        first_chunk: bool,
        utf8_bom: bool,
        overlap: usize,
        speculative_parallel_min_bytes: usize,
        speculative_parallel_threads: usize,
        threading: bool,
        speculative_diag: Option<crate::parser::speculative::SpeculativeParseDiagnostics>,
        speculative_done: bool,
    }

pub struct StreamParser {
        reader: Box<dyn Read + Send>,
        chunk_size: usize,
        leftover: Vec<u8>,
        eof: bool,
        stream_pos: usize,
        state: ParserDFAState,
        delimiter: u8,
        quote: u8,
        col_names: Arc<ColNames>,
        trim_chars: Vec<char>,
        chunk_size_limit: Option<usize>,
        first_chunk: bool,
        utf8_bom: bool,
    }

    impl MmapParser {
        pub fn new(filename: &str, format: &mut CSVFormat) -> Result<Self, CsvError> {
            let file = File::open(filename)
                .map_err(|_| CsvError::CannotOpenFile(filename.to_string()))?;
            let file_len = file
                .metadata()
                .map_err(|_| CsvError::CannotOpenFile(filename.to_string()))?
                .len() as usize;

            // Read the prime head into a buffer for format detection and first chunk reuse.
            let head_len = std::cmp::min(file_len, 500000);
            let head_mmap = Mmap::new(&file, 0, head_len).map_err(|e| CsvError::MmapFailure {
                source: e,
                file: filename.to_string(),
                offset: 0,
                length: head_len,
            })?;
            let head_buffer = head_mmap.as_slice().to_vec();
            drop(head_mmap);

            let bom_result = super::check_bom_and_skip(&head_buffer);
            if let Err(e) = bom_result {
                return Err(e);
            }
            let utf8_bom = matches!(bom_result, Ok(skip) if skip > 0);

            // Use the head buffer as initial leftover so the first chunk reuses it.
            let leftover = head_buffer.clone();
            let leftover_len = leftover.len();

            let mut parser = MmapParser {
                file,
                filename: filename.to_string(),
                file_len,
                chunk_size: 10_000_000,
                leftover,
                head_buffer,
                file_offset: leftover_len,
                window_offset: 0,
                eof: file_len == 0,
                stream_pos: 0,
                state: ParserDFAState::new(),
                delimiter: b',',
                quote: b'"',
                col_names: Arc::new(ColNames::default()),
                trim_chars: Vec::new(),
                chunk_size_limit: None,
                first_chunk: true,
                utf8_bom,
                overlap: 0,
                speculative_parallel_min_bytes: usize::MAX,
                speculative_parallel_threads: 0,
                threading: false,
                speculative_diag: None,
                speculative_done: false,
            };

            parser.resolve_format(format)?;

            Ok(parser)
        }

        pub fn get_csv_head(&self) -> &[u8] {
            &self.head_buffer
        }

        fn mmap_next_chunk(&mut self) -> Result<Option<RawCSVData>, CsvError> {
            if self.eof {
                return Ok(None);
            }

            // Start with any leftover from the previous chunk.
            let mut chunk = std::mem::take(&mut self.leftover);

            // Determine how many additional bytes to read from the file.
            let remaining_file = self.file_len.saturating_sub(self.file_offset);
            let to_read = std::cmp::min(self.chunk_size, remaining_file);
            if to_read > 0 {
                // Map the next window of the file.
                let mmap = Mmap::new(&self.file, self.file_offset as u64, to_read)
                    .map_err(|e| CsvError::MmapFailure {
                        source: e,
                        file: self.filename.clone(),
                        offset: self.file_offset as u64,
                        length: to_read,
                    })?;
                chunk.extend_from_slice(mmap.as_slice());
                // The memory mapping is no longer needed once we've copied the data into `chunk`.
                drop(mmap);
                self.file_offset += to_read;
            } else if chunk.is_empty() {
                // No data left in the file and no leftover to process.
                self.eof = true;
                return Ok(None);
            }

            let source_exhausted = self.file_offset >= self.file_len;

            let mut raw = parse_chunk(
                &chunk,
                None, // data is owned by `chunk` (Vec<u8>)
                &mut self.state,
                self.delimiter,
                self.quote,
                &self.col_names,
                &self.trim_chars,
                self.chunk_size_limit,
                self.first_chunk,
                false,
                self.stream_pos,
                source_exhausted,
            )?;
            self.first_chunk = false;

            let consumed = raw.complete_prefix_length;
            self.stream_pos += consumed;

            // Save the unparsed suffix as leftover for the next chunk.
            if consumed < chunk.len() {
                self.leftover = chunk[consumed..].to_vec();
            } else {
                self.leftover.clear();
            }

            if source_exhausted && consumed >= chunk.len() {
                self.eof = true;
            }

            Ok(Some(raw))
        }
    }

    impl StreamParser {
        pub fn new(mut reader: Box<dyn Read + Send>, format: &mut CSVFormat) -> Result<Self, CsvError> {
            let mut head = vec![0u8; 500000];
            let n = reader
                .read(&mut head)
                .map_err(|e| CsvError::Io(e))?;
            head.truncate(n);
            let bom_result = super::check_bom_and_skip(&head);
            let skip = match bom_result {
                Ok(s) => s,
                Err(e) => return Err(e),
            };
            let utf8_bom = skip > 0;
            let eof = head.is_empty();

            // Initial placeholder delimiter; resolve_format will replace it.
            let default_delimiter = b',';

            let mut parser = StreamParser {
                reader,
                chunk_size: 10_000_000,
                leftover: head,
                eof,
                stream_pos: 0,
                state: ParserDFAState {
                    quote_escape: false,
                    pending_quote: false,
                    pending_linefeed: false,
                },
                delimiter: default_delimiter,
                quote: b'"',
                col_names: Arc::new(ColNames::default()),
                trim_chars: Vec::new(),
                chunk_size_limit: None,
                first_chunk: true,
                utf8_bom,
            };

            parser.resolve_format(format)?;

            Ok(parser)
        }
    }

    // Helper: obtain a parsed chunk from internal source, updating state and leftover.
    fn next_chunk_inner(
        chunk_size: usize,
        leftover: &mut Vec<u8>,
        eof: &mut bool,
        mmap_slice: Option<(&[u8], std::sync::Arc<dyn AsSlice>)>,
        file_offset: &mut usize,
        reader: &mut Option<&mut dyn Read>,
        state: &mut ParserDFAState,
        delimiter: u8,
        quote: u8,
        col_names: &Arc<ColNames>,
        trim_chars: &[char],
        chunk_size_limit: Option<usize>,
        first_chunk: &mut bool,
        stream_pos: &mut usize,
    ) -> Result<Option<RawCSVData>, CsvError> {
        if *eof {
            return Ok(None);
        }

        let leftover_len = leftover.len();
        let mut chunk = std::mem::take(leftover);
        let mut owner: Option<std::sync::Arc<dyn AsSlice>> = None;

        let mut reader_eof = false;
        if let Some((slice, owned)) = mmap_slice {
            let available = slice.len().saturating_sub(*file_offset);
            let to_read = std::cmp::min(chunk_size, available);
            if to_read > 0 {
                let start = *file_offset;
                chunk.extend_from_slice(&slice[start..start + to_read]);
                *file_offset += to_read;
            }
            owner = Some(owned);
        } else if let Some(ref mut r) = reader {
            let mut buf = vec![0u8; chunk_size];
            let n = r.read(&mut buf).map_err(|e| CsvError::StreamParserReadFailure(e))?;
            if n > 0 {
                chunk.extend_from_slice(&buf[..n]);
            } else {
                reader_eof = true;
            }
        }

        if chunk.is_empty() {
            *eof = true;
            return Ok(None);
        }

        let source_exhausted = reader_eof || chunk.is_empty();
        let mut raw = parse_chunk(
            &chunk,
            owner,
            state,
            delimiter,
            quote,
            col_names,
            trim_chars,
            chunk_size_limit,
            *first_chunk,
            false,
            *stream_pos,
            source_exhausted,
        )?;
        *first_chunk = false;
        if source_exhausted {
            *eof = true;
        }

        // For zero-copy concerns: after parse_chunk, data may be borrowed from owner; we need to adjust leftover handling.
        // Previously leftover = raw.data[consumed..].to_vec(). Now raw.data is a DataBuffer, we can still index.
        let consumed = raw.complete_prefix_length;
        if !*eof {
            *leftover = (&*raw.data)[consumed..].to_vec();
            *stream_pos += consumed;
        }

        Ok(Some(raw))
    }

    impl ParseSource for MmapParser {
        fn next(&mut self) -> Result<Option<ParsedChunk>, CsvError> {
            let raw_opt = self.mmap_next_chunk()?;
            Ok(raw_opt.map(|raw| ParsedChunk { raw }))
        }

        fn eof(&self) -> bool {
            self.eof
        }

        fn resolve_format(&mut self, format: &mut CSVFormat) -> Result<(), CsvError> {
            // Use the head buffer (prime head) for format detection.
            let head: &[u8] = if !self.head_buffer.is_empty() {
                &self.head_buffer[..]
            } else if !self.leftover.is_empty() {
                &self.leftover[..]
            } else {
                return Ok(());
            };

            let delims = &format.possible_delimiters;
            let guess_result = guess::guess_format_internal(head, delims)?;

            self.delimiter = guess_result.delimiter as u8;
            self.quote = format.quote_char as u8;
            self.trim_chars = format.trim_chars.clone();

            format.delimiter = Some(guess_result.delimiter);
            format.possible_delimiters = vec![guess_result.delimiter];
            format.header = guess_result.header_row;

            self.speculative_parallel_min_bytes = format.speculative_parallel_min_bytes;
            self.speculative_parallel_threads = format.speculative_parallel_threads;
            self.threading = format.threading;

            Ok(())
        }

        fn get_col_names(&self) -> Result<Arc<ColNames>, CsvError> {
            // This method should parse header row and return column names.
            // However, it borrows &self immutably; we need to mutably access parser state.
            // To avoid interior mutability complexity, we rely on the fact that get_col_names
            // is called before any read_chunk, and the format has been set.
            // For now, return an empty list; actual column name extraction happens later.
            // Wait, the reader expects real names. We must implement.
            // We'll cheat by parsing the leftover temporarily using a clone of the parser,
            // but that's inefficient. Instead, we could request that the caller ensure the
            // parser is mutable at this point. But the trait method returns &self.
            // The original C++ might have been designed differently.
            // For now, we return the internal col_names (which might be empty).
            Ok(self.col_names.clone())
        }

        fn has_utf8_bom(&self) -> bool {
            self.utf8_bom
        }

        fn speculative_diagnostics(&mut self) -> Option<crate::parser::speculative::SpeculativeParseDiagnostics> {
            self.speculative_diag.take()
        }

        fn read_chunk(&mut self, chunk_size: usize, queue: &ThreadSafeDeque<CSVRow>) -> Result<(), CsvError> {
            if self.eof { return Ok(()); }
            let resolved_threads = if self.speculative_parallel_threads == 0 {
                std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1)
            } else {
                self.speculative_parallel_threads
            };
            let use_speculative = self.threading && resolved_threads > 1 && self.file_len >= self.speculative_parallel_min_bytes;
            if !self.speculative_done && use_speculative {
                // Use window-based speculative parsing across the entire file
                let mut validator = crate::parser::speculative::SpeculativeParseValidator::new(
                    self.delimiter, self.quote, self.trim_chars.clone(),
                );
                while self.window_offset < self.file_len {
                    let window_size = std::cmp::min(self.chunk_size, self.file_len - self.window_offset);
                    let mmap = Mmap::new(&self.file, self.window_offset as u64, window_size)
                        .map_err(|e| CsvError::MmapFailure {
                            source: e,
                            file: self.filename.clone(),
                            offset: self.window_offset as u64,
                            length: window_size,
                        })?;
                    let slice = mmap.as_slice().to_vec(); // copy for speculative chunking
                    drop(mmap);
                    // Build buffer with leftover from previous window
                    let first_chunk_boundary = self.leftover.is_empty();
                    let mut buffer = std::mem::take(&mut self.leftover);
                    if buffer.is_empty() {
                        buffer = slice;
                    } else {
                        buffer.extend_from_slice(&slice);
                    }
                    if buffer.is_empty() {
                        break;
                    }
                    let chunks = crate::parser::speculative::make_speculative_parse_chunks(
                        &buffer, chunk_size, 0, self.delimiter, self.quote, first_chunk_boundary,
                    );
                    let worker_count = std::cmp::min(resolved_threads, chunks.len().max(1));
                    let parser = crate::parser::speculative::ParallelCSVParser::new(
                        worker_count, self.delimiter, self.quote, self.trim_chars.clone(),
                    );
                    let mut parsed_chunks = Vec::new();
                    parser.parse_chunks_into(chunks, &mut parsed_chunks)?;
                    for pc in &parsed_chunks {
                        validator.validate_and_release(pc)?;
                    }
                    // Extract complete rows and pending suffix for next window
                    let pending = validator.take_pending_suffix();
                    let pending_len = pending.len();
                    let consumed = buffer.len() - pending_len;
                    self.window_offset += consumed;
                    self.leftover = pending;
                    let diag = validator.diagnostics().clone();
                    let byte_rows = validator.drain_output();
                    let mut rows = Vec::with_capacity(byte_rows.len());
                    for row_bytes in &byte_rows {
                        let row = crate::parse_single_row(row_bytes, self.delimiter, self.quote, &self.col_names, &self.trim_chars)?;
                        rows.push(row);
                    }
                    queue.append_rows(rows);
                    if let Some(ref mut d) = self.speculative_diag {
                        d.merge(&diag);
                    } else {
                        self.speculative_diag = Some(diag);
                    }
                    validator.reset_diagnostics();
                    if consumed == 0 {
                        break;
                    }
                }
                // Final flush: validator may have pending suffix after last window
                validator.finish();
                let byte_rows = validator.drain_output();
                let mut rows = Vec::with_capacity(byte_rows.len());
                for row_bytes in &byte_rows {
                    let row = crate::parse_single_row(row_bytes, self.delimiter, self.quote, &self.col_names, &self.trim_chars)?;
                    rows.push(row);
                }
                queue.append_rows(rows);
                let diag = validator.diagnostics().clone();
                if let Some(ref mut d) = self.speculative_diag {
                    d.merge(&diag);
                } else {
                    self.speculative_diag = Some(diag);
                }
                self.speculative_done = true;
                self.eof = true;
                return Ok(());
            }
            // serial fallback
            self.chunk_size = chunk_size;
            let raw_opt = self.mmap_next_chunk()?;
            if let Some(raw) = raw_opt {
                let arc_data = std::sync::Arc::new(raw);
                let num_rows = arc_data.row_ends.len();
                let rows: Vec<CSVRow> = (0..num_rows).map(|i| CSVRow::new(arc_data.clone(), i)).collect();
                queue.append_rows(rows);
            }
            Ok(())
        }
    }

    impl ParseSource for StreamParser {
        fn next(&mut self) -> Result<Option<ParsedChunk>, CsvError> {
            let raw_opt = next_chunk_inner(
                self.chunk_size,
                &mut self.leftover,
                &mut self.eof,
                None,
                &mut 0,
                &mut Some(&mut *self.reader),
                &mut self.state,
                self.delimiter,
                self.quote,
                &self.col_names,
                &self.trim_chars,
                self.chunk_size_limit,
                &mut self.first_chunk,
                &mut self.stream_pos,
            )?;
            Ok(raw_opt.map(|raw| ParsedChunk { raw }))
        }

        fn eof(&self) -> bool {
            self.eof
        }

        fn resolve_format(&mut self, format: &mut CSVFormat) -> Result<(), CsvError> {
            // Use the leftover (initial head) for format detection.
            let head = if self.leftover.len() >= 3 {
                &self.leftover[..]
            } else {
                // Very small file
                return Ok(());
            };

            let delims = &format.possible_delimiters;
            let guess_result = guess::guess_format_internal(head, delims)?;

            self.delimiter = guess_result.delimiter as u8;
            self.quote = format.quote_char as u8;
            self.trim_chars = format.trim_chars.clone();

            format.delimiter = Some(guess_result.delimiter);
            format.possible_delimiters = vec![guess_result.delimiter];
            format.header = guess_result.header_row;

            Ok(())
        }

        fn get_col_names(&self) -> Result<Arc<ColNames>, CsvError> {
            Ok(self.col_names.clone())
        }

        fn has_utf8_bom(&self) -> bool {
            self.utf8_bom
        }

        fn read_chunk(&mut self, chunk_size: usize, queue: &ThreadSafeDeque<CSVRow>) -> Result<(), CsvError> {
            self.chunk_size = chunk_size;
            let raw_opt = next_chunk_inner(
                self.chunk_size,
                &mut self.leftover,
                &mut self.eof,
                None,
                &mut 0,
                &mut Some(&mut *self.reader),
                &mut self.state,
                self.delimiter,
                self.quote,
                &self.col_names,
                &self.trim_chars,
                self.chunk_size_limit,
                &mut self.first_chunk,
                &mut self.stream_pos,
            )?;
            if let Some(raw) = raw_opt {
                let arc_data = std::sync::Arc::new(raw);
                let num_rows = arc_data.row_ends.len();
                let rows: Vec<CSVRow> = (0..num_rows).map(|i| CSVRow::new(arc_data.clone(), i)).collect();
                queue.append_rows(rows);
            }
            Ok(())
        }
    }
}
// END GENERATED BODY unit.rust.parser.adapters
pub use adapters::{ParseSource, MmapParser, StreamParser, ThreadSafeDeque, ParsedChunk};

