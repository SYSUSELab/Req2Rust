//! Result sets for database query results.

pub mod step_result_set;
pub mod shared_result_set;

use std::sync::{Arc, Mutex};

use crate::types::value_object::ValueObject;
use crate::types::values_bucket::ValuesBucket;
use crate::types::rdb_types::ColumnType;
use crate::sqlite::statement::CachedStatement;

/// Abstract result set trait.
pub trait ResultSetTrait: Send + Sync {
    fn get_column_count(&self) -> i32;
    fn get_column_names(&self) -> Vec<String>;
    fn get_column_type(&self, idx: i32) -> ColumnType;
    fn get_column_name(&self, idx: i32) -> String;
    fn get_row_count(&self) -> i32;
    fn get_row_index(&self) -> i32;
    fn go_to_row(&mut self, pos: i32) -> i32;
    fn go_to_next_row(&mut self) -> i32;
    fn go_to_first_row(&mut self) -> i32;
    fn is_first_row(&self) -> bool;
    fn is_last_row(&self) -> bool;
    fn is_before_first(&self) -> bool;
    fn is_after_last(&self) -> bool;
    fn is_closed(&self) -> bool;
    fn close(&mut self) -> i32;
    fn get_value(&self, idx: i32) -> Option<ValueObject>;
    fn get_value_by_name(&self, name: &str) -> Option<ValueObject>;
    fn get_size(&self, idx: i32) -> usize;
}

/// Empty result set.
pub struct EmptyResultSet;

impl ResultSetTrait for EmptyResultSet {
    fn get_column_count(&self) -> i32 { 0 }
    fn get_column_names(&self) -> Vec<String> { Vec::new() }
    fn get_column_type(&self, _: i32) -> ColumnType { ColumnType::Null }
    fn get_column_name(&self, _: i32) -> String { String::new() }
    fn get_row_count(&self) -> i32 { 0 }
    fn get_row_index(&self) -> i32 { -1 }
    fn go_to_row(&mut self, _: i32) -> i32 { -1 }
    fn go_to_next_row(&mut self) -> i32 { -1 }
    fn go_to_first_row(&mut self) -> i32 { -1 }
    fn is_first_row(&self) -> bool { false }
    fn is_last_row(&self) -> bool { false }
    fn is_before_first(&self) -> bool { true }
    fn is_after_last(&self) -> bool { true }
    fn is_closed(&self) -> bool { true }
    fn close(&mut self) -> i32 { 0 }
    fn get_value(&self, _: i32) -> Option<ValueObject> { None }
    fn get_value_by_name(&self, _: &str) -> Option<ValueObject> { None }
    fn get_size(&self, _: i32) -> usize { 0 }
}

/// Step-based result set backed by a CachedStatement.
pub struct StepResultSet {
    stmt: Arc<Mutex<CachedStatement>>,
    sql: String,
    args: Vec<ValueObject>,
    row_index: i32,
    row_count: i32,
    closed: bool,
    column_names: Vec<String>,
}

impl StepResultSet {
    pub fn new(stmt: Arc<Mutex<CachedStatement>>, sql: String, args: Vec<ValueObject>) -> Self {
        let count = stmt.lock().map(|s| s.count().unwrap_or(0)).unwrap_or(0);
        StepResultSet {
            stmt,
            sql,
            args,
            row_index: -1,
            row_count: count,
            closed: false,
            column_names: Vec::new(),
        }
    }
}

impl ResultSetTrait for StepResultSet {
    fn get_column_count(&self) -> i32 {
        self.stmt.lock().map(|s| s.get_column_count()).unwrap_or(0)
    }

    fn get_column_names(&self) -> Vec<String> {
        let mut names = Vec::new();
        if let Ok(stmt) = self.stmt.lock() {
            let count = stmt.get_column_count();
            for i in 0..count {
                if let Ok(name) = stmt.get_column_name(i) {
                    names.push(name);
                }
            }
        }
        names
    }

    fn get_column_type(&self, _: i32) -> ColumnType { ColumnType::String }
    fn get_column_name(&self, idx: i32) -> String {
        self.stmt.lock().ok().and_then(|s| s.get_column_name(idx).ok()).unwrap_or_default()
    }
    fn get_row_count(&self) -> i32 { self.row_count }
    fn get_row_index(&self) -> i32 { self.row_index }

    fn go_to_row(&mut self, pos: i32) -> i32 {
        if let Ok(mut stmt) = self.stmt.lock() {
            let _ = stmt.reset();
            for _ in 0..=pos {
                if stmt.step().is_err() { return -1; }
            }
            self.row_index = pos;
            0
        } else { -1 }
    }

    fn go_to_next_row(&mut self) -> i32 {
        if let Ok(mut stmt) = self.stmt.lock() {
            match stmt.step() {
                Ok(_) => { self.row_index += 1; 0 }
                Err(_) => -1,
            }
        } else { -1 }
    }

    fn go_to_first_row(&mut self) -> i32 { self.go_to_row(0) }
    fn is_first_row(&self) -> bool { self.row_index == 0 }
    fn is_last_row(&self) -> bool { self.row_index >= 0 && self.row_index + 1 >= self.row_count }
    fn is_before_first(&self) -> bool { self.row_index < 0 }
    fn is_after_last(&self) -> bool { self.row_index >= self.row_count }
    fn is_closed(&self) -> bool { self.closed }

    fn close(&mut self) -> i32 {
        self.closed = true;
        if let Ok(mut stmt) = self.stmt.lock() {
            let _ = stmt.finalize();
        }
        0
    }

    fn get_value(&self, idx: i32) -> Option<ValueObject> {
        self.stmt.lock().ok().and_then(|s| s.get_column(idx).ok())
    }

    fn get_value_by_name(&self, name: &str) -> Option<ValueObject> {
        let idx = (0..self.get_column_count())
            .find(|&i| self.get_column_name(i) == name);
        idx.and_then(|i| self.get_value(i))
    }

    fn get_size(&self, idx: i32) -> usize {
        self.stmt.lock().ok().and_then(|s| s.get_size(idx).ok()).unwrap_or(0)
    }
}
