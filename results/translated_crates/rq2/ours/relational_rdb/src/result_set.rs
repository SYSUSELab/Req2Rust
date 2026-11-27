pub use crate::*;

// 定义 ResultSet trait 及其导航和数据提取方法。

use crate::types::*;
use crate::error::*;


// unit_id: unit.rust.result.set.interface
// description: 定义抽象游标式查询结果集接口，提供导航、状态查询和列值提取方法。所有导航方法必须在结果集未关闭状态下调用，否则返回错误；close 永久失效，后续任何操作返回 Err(E_ALREADY_CLOSED)。getter 方法在列索引超出范围时返回错误；is_column_null 用于检测 SQL NULL 以区分默认值。
// requirements_refs: requirements://relational_store/files/interfaces_inner_api_rdb_include_result_set_h, requirements://relational_store/files/frameworks_js_napi_relationalstore_include_napi_result_set_h
// BEGIN GENERATED BODY unit.rust.result.set.interface
pub trait ResultSet {
    /// Move to the next row. Returns `Ok(true)` if successfully moved to a valid row,
    /// `Ok(false)` if already at the last row, or an error if the result set is closed.
    fn go_to_next_row(&mut self) -> crate::error::Result<bool>;

    /// Move to the previous row. Returns `Ok(true)` if successfully moved to a valid row,
    /// `Ok(false)` if already at the first row, or an error if the result set is closed.
    fn go_to_previous_row(&mut self) -> crate::error::Result<bool>;

    /// Move to the first row. Returns `Ok(true)` if the result set is not empty,
    /// `Ok(false)` if the result set is empty, or an error if the result set is closed.
    fn go_to_first_row(&mut self) -> crate::error::Result<bool>;

    /// Move to the last row. Returns `Ok(true)` if the result set is not empty,
    /// `Ok(false)` if the result set is empty, or an error if the result set is closed.
    fn go_to_last_row(&mut self) -> crate::error::Result<bool>;

    /// Get the current row index. -1 indicates before the first row, 0 indicates the first valid row.
    fn get_row_index(&self) -> i32;

    /// Get the number of columns in the result set. Returns an error if the result set is closed.
    fn get_column_count(&self) -> crate::error::Result<i32>;

    /// Get the name of the column at the given index. Returns an error if the index is out of range
    /// or the result set is closed.
    fn get_column_name(&self, index: i32) -> crate::error::Result<String>;

    /// Get the column index by name. Returns an error if the name is not found or the result set is closed.
    fn get_column_index(&self, name: &str) -> crate::error::Result<i32>;

    /// Get the type of the column at the given index. Returns an error if the index is invalid
    /// or the result set is closed.
    fn get_column_type(&self, index: i32) -> crate::error::Result<crate::ColumnType>;

    fn get_column_type_by_name(&self, name: &str) -> crate::error::Result<crate::ColumnType> {
        let idx = self.get_column_index(name)?;
        self.get_column_type(idx)
    }

    fn get_rows(&mut self, start_row: i32, max_count: u32) -> crate::error::Result<Vec<std::collections::HashMap<String, ValueObject>>>;

    fn get_asset(&self, index: i32) -> crate::error::Result<Option<crate::Asset>>;

    /// Check if the current row's column value is SQL NULL. Returns an error if the index is invalid
    /// or the result set is closed.
    fn is_column_null(&self, index: i32) -> crate::error::Result<bool>;

    /// Check whether the result set has been closed.
    fn is_closed(&self) -> bool;

    /// Get the string value at the given column index. If the value is NULL, returns an empty string
    /// (callers should use `is_column_null` to distinguish). Returns an error if the index is invalid,
    /// the result set is closed, or the column type is incompatible.
    fn get_string(&self, index: i32) -> crate::error::Result<String>;

    /// Get the 64-bit integer value at the given column index. If the value is NULL, returns 0.
    /// Returns an error if the index is invalid, the result set is closed, or the column type is incompatible.
    fn get_long(&self, index: i32) -> crate::error::Result<i64>;

    /// Get the double value at the given column index. If the value is NULL, returns 0.0.
    /// Returns an error if the index is invalid, the result set is closed, or the column type is incompatible.
    fn get_double(&self, index: i32) -> crate::error::Result<f64>;

    /// Get the 32-bit integer value at the given column index. If the value is NULL, returns 0.
    /// Returns an error if the index is invalid, the result set is closed, or the column type is incompatible.
    /// This method truncates the 64-bit integer value to i32.
    fn get_int(&self, index: i32) -> crate::error::Result<i32> {
        Ok(self.get_long(index)? as i32)
    }

    /// Get the blob (byte array) value at the given column index. If the value is NULL, returns an empty `Vec`.
    /// Returns an error if the index is invalid, the result set is closed, or the column type is incompatible.
    fn get_blob(&self, index: i32) -> crate::error::Result<Vec<u8>>;

    /// Close the result set, releasing underlying resources. Subsequent operations will fail with an error.
    /// Calling this multiple times is safe and has no effect.
    fn close(&mut self) -> crate::error::Result<()>;
}
// END GENERATED BODY unit.rust.result.set.interface
