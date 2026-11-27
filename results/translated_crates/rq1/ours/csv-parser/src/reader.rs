pub use crate::*;

// Implement CSVReader constructors, row consumption, background scheduler, and thread management.

use std::sync::{Arc, Mutex, Condvar};
use std::thread;
use std::io::{Read, Seek};
use crate::format::CSVFormat;
use crate::col_names::ColNames;
use crate::row::CSVRow;
use crate::error::CsvError;
use crate::parser::{ParseSource, ThreadSafeDeque};


// unit_id: unit.rust.reader.struct
// description: 定义 CSVReader 结构体，持有解析器、调度器、行队列、格式、列名、行计数、EOF 标志和 UTF-8 BOM 标志等字段。字段名和类型必须与全局共享模型一致，并在 Rust 中使用对应类型，如 Box<dyn ParseSource>、Box<dyn CSVReadScheduler>、Arc<ColNames> 等。结构体不可复制、不可克隆；移动语义由 Rust 默认实现，析构行为由独立的 Drop 实现单元提供。
// requirements_refs: requirements://csv-parser/files/include_internal_csv_reader_hpp
// BEGIN GENERATED BODY unit.rust.reader.struct
/// Moving CSVReader while a background thread is active is not supported; the scheduler is joined in Drop.
/// Moving a reader with an active background thread may cause panics or data races.
pub struct CSVReader {
    scheduler: Box<dyn CSVReadScheduler>,
    parser: std::sync::Arc<std::sync::Mutex<Box<dyn crate::parser::ParseSource>>>,
    row_queue: std::sync::Arc<ThreadSafeDeque<crate::row::CSVRow>>,
    format: crate::format::CSVFormat,
    col_names: std::sync::Arc<crate::col_names::ColNames>,
    n_rows: usize,
    n_cols: usize,
    eof: bool,
    utf8_bom: bool,
    speculative_diag: Option<crate::parser::speculative::SpeculativeParseDiagnostics>,
}
// END GENERATED BODY unit.rust.reader.struct

// unit_id: unit.rust.reader.scheduler_trait
// description: 定义解析调度器的统一接口，允许 CSVReader 通过动态分发选择同步或异步执行解析任务。方法包括 run 提交任务（不阻塞）、join 等待完成和 take_exception_if_any 获取并清除捕获的线程异常。该 Trait 必须是 object-safe 的。
// requirements_refs: requirements://csv-parser/files/include_internal_parser_scheduler_hpp
// BEGIN GENERATED BODY unit.rust.reader.scheduler_trait
pub trait CSVReadScheduler {
    fn run(&mut self, task: Box<dyn FnOnce() -> Result<(), CsvError> + Send>);
    fn join(&mut self);
    fn take_exception_if_any(&mut self) -> Option<CsvError>;
    fn is_blocking(&self) -> bool;
}
// END GENERATED BODY unit.rust.reader.scheduler_trait

// unit_id: unit.rust.reader.sync_scheduler
// description: 同步调度器实现，直接在当前线程执行任务；无后台线程，join 和 take_exception 为空操作。
// requirements_refs: requirements://csv-parser/files/include_internal_parser_scheduler_hpp
// BEGIN GENERATED BODY unit.rust.reader.sync_scheduler
pub struct SyncScheduler {
    exception: Option<CsvError>,
}

impl SyncScheduler {
    pub fn new() -> Self {
        SyncScheduler { exception: None }
    }
}

impl CSVReadScheduler for SyncScheduler {
    fn run(&mut self, task: Box<dyn FnOnce() -> Result<(), CsvError> + Send + 'static>) {
        match task() {
            Ok(()) => {}
            Err(e) => self.exception = Some(e),
        }
    }

    fn join(&mut self) {
        // intentionally empty
    }

    fn take_exception_if_any(&mut self) -> Option<CsvError> {
        self.exception.take()
    }

    fn is_blocking(&self) -> bool {
        false
    }
}
// END GENERATED BODY unit.rust.reader.sync_scheduler

// unit_id: unit.rust.reader.threaded_scheduler
// description: 线程调度器实现，在单独线程中运行解析任务；支持 join 等待线程完成，并捕获线程 panics 存储为异常，通过 take_exception_if_any 传播给调用者。内部需要适当同步（如 Arc<Mutex>）来安全传递异常。
// requirements_refs: requirements://csv-parser/files/include_internal_parser_scheduler_hpp
// BEGIN GENERATED BODY unit.rust.reader.threaded_scheduler
pub struct ThreadedScheduler {
    thread: Option<std::thread::JoinHandle<()>>,
    exception: std::sync::Arc<std::sync::Mutex<Option<CsvError>>>,
}

impl ThreadedScheduler {
    pub fn new() -> Self {
        ThreadedScheduler {
            thread: None,
            exception: std::sync::Arc::new(std::sync::Mutex::new(None)),
        }
    }
}

impl crate::reader::CSVReadScheduler for ThreadedScheduler {
    fn run(&mut self, task: Box<dyn FnOnce() -> Result<(), CsvError> + Send + 'static>) {
        self.join();
        *self.exception.lock().unwrap() = None;
        let exception = std::sync::Arc::clone(&self.exception);
        let handle = std::thread::spawn(move || {
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| task()));
            match result {
                Ok(Ok(())) => {}
                Ok(Err(e)) => {
                    *exception.lock().unwrap() = Some(e);
                }
                Err(panic) => {
                    let msg = if let Some(s) = panic.downcast_ref::<String>() {
                        s.clone()
                    } else if let Some(&s) = panic.downcast_ref::<&str>() {
                        s.to_owned()
                    } else {
                        format!("{:?}", panic)
                    };
                    let err = CsvError::Other(format!("Thread panicked: {}", msg));
                    *exception.lock().unwrap() = Some(err);
                }
            }
        });
        self.thread = Some(handle);
    }

    fn join(&mut self) {
        if let Some(handle) = self.thread.take() {
            let _ = handle.join();
        }
    }

    fn take_exception_if_any(&mut self) -> Option<CsvError> {
        self.exception.lock().unwrap().take()
    }

    fn is_blocking(&self) -> bool {
        true
    }
}
// END GENERATED BODY unit.rust.reader.threaded_scheduler

// unit_id: unit.rust.reader.constructors
// description: 实现 `new` 和 `new_from_stream` 两个公开构造函数。`new` 接受文件路径和可选格式，根据平台是否支持内存映射选择 MmapParser 或 StreamParser，执行初始元数据读取以解析格式、列名和 BOM 标志。`new_from_stream` 接受 Box<dyn Read> 流，使用 StreamParser 进行流式解析。二者均初始化调度器并返回 Result<Self, CsvError>。失败路径包括文件无法打开、格式无效、初始解析错误等，返回相应的 CsvError 变体。
// requirements_refs: requirements://csv-parser/files/include_internal_csv_reader_hpp, requirements://csv-parser/files/include_internal_parser_mmap_hpp, requirements://csv-parser/files/include_internal_parser_stream_hpp
// BEGIN GENERATED BODY unit.rust.reader.constructors
impl CSVReader {
    pub fn new(filename: &str, format: Option<crate::format::CSVFormat>) -> Result<Self, crate::error::CsvError> {
        let mut rust_format = format.unwrap_or_else(crate::format::CSVFormat::guess_csv);
        let mut parser: Box<dyn crate::parser::ParseSource> = {
            #[cfg(not(target_arch = "wasm32"))]
            {
                Box::new(crate::parser::MmapParser::new(filename, &mut rust_format)?)
            }
            #[cfg(target_arch = "wasm32")]
            {
                let file = std::fs::File::open(filename)
                    .map_err(|_| crate::error::CsvError::CannotOpenFile(filename.to_string()))?;
                Box::new(crate::parser::StreamParser::new(Box::new(file), &mut rust_format)?)
            }
        };
        let col_names = parser.get_col_names()?;
        let utf8_bom = parser.has_utf8_bom();
        let row_queue = ThreadSafeDeque::new();
        let parser = std::sync::Arc::new(std::sync::Mutex::new(parser));
        let row_queue = std::sync::Arc::new(row_queue);
        let mut scheduler: Box<dyn CSVReadScheduler> = if cfg!(feature = "threading") && rust_format.threading {
            Box::new(ThreadedScheduler::new())
        } else {
            Box::new(SyncScheduler::new())
        };
        let chunk_size = rust_format.chunk_size;
        let p = parser.clone();
        let q = row_queue.clone();
        let task: Box<dyn FnOnce() -> Result<(), CsvError> + Send> = Box::new(move || {
            let mut parser_guard = p.lock().unwrap();
            parser_guard.read_chunk(chunk_size, &*q)
        });
        scheduler.run(task);
        scheduler.join();
        if let Some(err) = scheduler.take_exception_if_any() {
            return Err(err);
        }
        if col_names.names.is_empty() {
            return Err(crate::error::CsvError::Other("CSV file must contain at least a header row".into()));
        }
        let n_cols = col_names.names.len();
        Ok(CSVReader {
            scheduler,
            parser,
            row_queue,
            format: rust_format,
            col_names,
            n_rows: 0,
            n_cols,
            eof: false,
            utf8_bom,
            speculative_diag: None,
        })
    }
}

impl CSVReader {
    pub fn new_from_stream(stream: Box<dyn std::io::Read + Send>, format: Option<crate::format::CSVFormat>) -> Result<Self, crate::error::CsvError> {
        let mut resolved_format = format.unwrap_or_else(crate::format::CSVFormat::guess_csv);
        let mut parser: Box<dyn crate::parser::ParseSource> = Box::new(crate::parser::StreamParser::new(stream, &mut resolved_format)?);
        let col_names = parser.get_col_names()?;
        let utf8_bom = parser.has_utf8_bom();
        let row_queue = ThreadSafeDeque::new();
        let parser = std::sync::Arc::new(std::sync::Mutex::new(parser));
        let row_queue = std::sync::Arc::new(row_queue);
        let mut scheduler: Box<dyn CSVReadScheduler> = if cfg!(feature = "threading") && resolved_format.threading {
            Box::new(ThreadedScheduler::new())
        } else {
            Box::new(SyncScheduler::new())
        };
        let chunk_size = resolved_format.chunk_size;
        let p = parser.clone();
        let q = row_queue.clone();
        let task: Box<dyn FnOnce() -> Result<(), CsvError> + Send> = Box::new(move || {
            let mut parser_guard = p.lock().unwrap();
            parser_guard.read_chunk(chunk_size, &*q)
        });
        scheduler.run(task);
        scheduler.join();
        if let Some(err) = scheduler.take_exception_if_any() {
            return Err(err);
        }
        let n_cols = col_names.names.len();
        Ok(CSVReader {
            scheduler,
            parser,
            row_queue,
            format: resolved_format,
            col_names,
            n_rows: 0,
            n_cols,
            eof: false,
            utf8_bom,
            speculative_diag: None,
        })
    }

    pub fn into_reader(mut self) -> Result<Self, CsvError> {
        self.scheduler.join();
        if let Some(err) = self.scheduler.take_exception_if_any() {
            return Err(err);
        }
        Ok(self)
    }
}

// END GENERATED BODY unit.rust.reader.constructors

// unit_id: unit.rust.reader.consumption
// description: 实现核心消费方法 `read_row` 和 `read_chunk`。`read_row` 尝试从内部 `row_queue` 中取出下一行数据。若队列为空且 `eof` 为 false，则触发解析器后台运行以填充队列，并检查是否存在解析异常。成功后移动行到返回值，并更新内部计数器。当无更多行时返回 `Ok(None)`。`read_chunk` 批量获取最多 `max_rows` 行，返回收集的成功行向量。遇到解析失败、线程异常等错误时返回 `Err(CsvError)`。所有操作是破坏性的，行被永久移除。
// requirements_refs: requirements://csv-parser/files/include_internal_csv_reader_hpp
// BEGIN GENERATED BODY unit.rust.reader.consumption
impl CSVReader {
    /// Apply VariableColumnPolicy to decide whether a row should be accepted.
    fn accept_row(&self, row: &crate::row::CSVRow) -> Result<bool, crate::error::CsvError> {
        match self.format.variable_column_policy {
            crate::VariableColumnPolicy::Keep => Ok(true),
            crate::VariableColumnPolicy::IgnoreRow => {
                if row.size() != self.n_cols { Ok(false) } else { Ok(true) }
            }
            crate::VariableColumnPolicy::KeepNonEmpty => {
                if row.size() == 0 { Ok(false) } else { Ok(true) }
            }
            crate::VariableColumnPolicy::Throw => {
                if row.size() != self.n_cols {
                    let raw = row.raw_str();
                    if row.size() < self.n_cols {
                        Err(crate::error::CsvError::RowTooShort(raw))
                    } else {
                        Err(crate::error::CsvError::RowTooLong(raw))
                    }
                } else {
                    Ok(true)
                }
            }
        }
    }

    pub fn read_row(&mut self) -> Result<Option<crate::row::CSVRow>, crate::error::CsvError> {
        loop {
            // Try to pop a row from the queue immediately
            if let Some(row) = self.row_queue.pop_front() {
                if self.accept_row(&row)? {
                    self.n_rows += 1;
                    return Ok(Some(row));
                }
                // row rejected by policy; try next row in queue
                continue;
            }
            if self.eof {
                return Ok(None);
            }
            // need to fetch more data
            let parser = Arc::clone(&self.parser);
            let queue = Arc::clone(&self.row_queue);
            let chunk_size = self.format.chunk_size;
            let task: Box<dyn FnOnce() -> Result<(), CsvError> + Send> = Box::new(move || {
                let mut parser_guard = parser.lock().unwrap();
                let result = parser_guard.read_chunk(chunk_size, &*queue);
                queue.kill_all();
                result
            });
            self.row_queue.notify_all(); // signal that a producer is about to run
            self.scheduler.run(task);
            if self.scheduler.is_blocking() {
                loop {
                    if let Some(row) = self.row_queue.pop_front() {
                        if self.accept_row(&row)? {
                            self.n_rows += 1;
                            return Ok(Some(row));
                        }
                        continue;
                    }
                    if let Some(err) = self.scheduler.take_exception_if_any() {
                        return Err(err);
                    }
                    if self.parser.lock().unwrap().eof() {
                        self.eof = true;
                        return Ok(None);
                    }
                    self.row_queue.wait();
                }
            } else {
                // Synchronous scheduler: retry parser reads until a row is produced or EOF.
                loop {
                    if let Some(row) = self.row_queue.pop_front() {
                        if self.accept_row(&row)? {
                            self.n_rows += 1;
                            return Ok(Some(row));
                        }
                        continue;
                    }
                    if let Some(err) = self.scheduler.take_exception_if_any() {
                        return Err(err);
                    }
                    if self.parser.lock().unwrap().eof() {
                        self.eof = true;
                        return Ok(None);
                    }
                    // Queue empty, not eof, no error → need to run another parse chunk.
                    let parser = Arc::clone(&self.parser);
                    let queue = Arc::clone(&self.row_queue);
                    let chunk_size = self.format.chunk_size;
                    let task: Box<dyn FnOnce() -> Result<(), CsvError> + Send> = Box::new(move || {
                        let mut parser_guard = parser.lock().unwrap();
                        let result = parser_guard.read_chunk(chunk_size, &*queue);
                        queue.kill_all();
                        result
                    });
                    self.scheduler.run(task);
                    // After synchronous run, continue the loop to check queue again.
                }
            }
        }
    }

    pub fn read_chunk(&mut self, out: &mut Vec<crate::row::CSVRow>, max_rows: usize) -> Result<bool, crate::error::CsvError> {
        out.clear();
        if max_rows == 0 {
            return Ok(false);
        }
        for _ in 0..max_rows {
            match self.read_row() {
                Ok(Some(row)) => out.push(row),
                Ok(None) => break,
                Err(e) => return Err(e),
            }
        }
        Ok(!out.is_empty())
    }
}
// END GENERATED BODY unit.rust.reader.consumption

// unit_id: unit.rust.reader.iterator
// description: 实现 Iterator 特质，使 CSVReader 可作为单次遍历输入迭代器使用。每次 next() 调用内部 read_row()，返回 `Option<Result<CSVRow, CsvError>>`。调用者可通过 Result 处理可能的解析错误，通过 None 判断流结束。迭代器不可重复遍历，不支持倒回或克隆。
// requirements_refs: requirements://csv-parser/files/include_internal_csv_reader_hpp
// BEGIN GENERATED BODY unit.rust.reader.iterator
impl<'a> Iterator for &'a mut CSVReader {
    type Item = Result<CSVRow, CsvError>;

    fn next(&mut self) -> Option<Self::Item> {
        match self.read_row() {
            Ok(Some(row)) => Some(Ok(row)),
            Ok(None) => None,
            Err(e) => Some(Err(e)),
        }
    }
}
// END GENERATED BODY unit.rust.reader.iterator

// unit_id: unit.rust.reader.accessors
// description: 提供一组只读查询方法，允许外部检查 CSVReader 状态：eof 表示是否到达结尾；n_rows 返回已解析的总数据行数；empty 判断是否有数据行；get_col_names 获取列名数组；utf8_bom 返回是否检测到 UTF-8 BOM。
// requirements_refs: requirements://csv-parser/files/include_internal_csv_reader_hpp
// BEGIN GENERATED BODY unit.rust.reader.accessors
impl CSVReader {
    /// Returns true if the end of the source has been reached and no more rows are available.
    pub fn eof(&self) -> bool {
        self.parser.lock().unwrap().eof()
    }

    /// Returns the total number of data rows parsed so far (excluding header).
    pub fn n_rows(&self) -> usize {
        self.n_rows
    }

    /// Returns true if no data rows have been parsed yet.
    pub fn empty(&self) -> bool {
        self.n_rows == 0
    }

    pub fn get_col_names(&self) -> &[String] {
        &self.col_names.names
    }

    /// Returns a shared reference to the column names.
    pub fn col_names_ptr(&self) -> std::sync::Arc<crate::col_names::ColNames> {
        self.col_names.clone()
    }

    pub fn format(&self) -> &crate::format::CSVFormat {
        &self.format
    }

    pub fn parse_worker_count(&self) -> usize {
        1
    }

    pub fn speculative_diagnostics(&self) -> String {
        let mut parser_locked = self.parser.lock().unwrap();
        if let Some(diag) = parser_locked.speculative_diagnostics() {
            format!("{}", diag)
        } else {
            String::new()
        }
    }

    /// Returns true if a UTF-8 BOM was detected at the beginning of the source.
    pub fn utf8_bom(&self) -> bool {
        self.utf8_bom
    }
}
// END GENERATED BODY unit.rust.reader.accessors

// unit_id: unit.rust.reader.drop
// description: 在 CSVReader 实例被丢弃时调用 `scheduler.join()` 确保后台线程完全终止，释放资源。防止悬垂引用或资源泄漏。
// requirements_refs: requirements://csv-parser/files/include_internal_csv_reader_hpp
// BEGIN GENERATED BODY unit.rust.reader.drop
impl Drop for CSVReader {
    fn drop(&mut self) {
        self.row_queue.kill_all();
        self.scheduler.join();
    }
}
// END GENERATED BODY unit.rust.reader.drop
