pub use crate::*;

// Implement DataFrame<K> template, keyed/unkeyed construction, proxy iterators, column apply, and structural mutations.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use crate::row::{CSVRow, FromCSVField};
use crate::col_names::ColNames;
use crate::reader::CSVReader;
use crate::error::CsvError;
use crate::DataType;
use crate::parallel_state::ParallelStates;

// Sync executor that runs tasks synchronously (used for testing)
pub struct SyncExecutor<K> {
    _phantom: std::marker::PhantomData<K>,
}

impl<K> SyncExecutor<K> {
    pub fn new() -> Self {
        SyncExecutor { _phantom: std::marker::PhantomData }
    }
}

impl<K> crate::DataFrameExecutor<K> for SyncExecutor<K> {
    fn execute(&self, _row: &DataFrameRow<K>) -> Result<(), CsvError> {
        Ok(())
    }
    fn parallel_for(&self, task_count: usize, f: &dyn Fn(usize)) -> Result<(), CsvError> {
        for i in 0..task_count {
            f(i);
        }
        Ok(())
    }
}


// unit_id: unit.rust.dataframe.duplicate_key_policy
// description: Define the policy for handling duplicate keys during DataFrame construction. Variants: Overwrite (replace existing row), Throw (return error), KeepFirst (ignore new row).
// requirements_refs: requirements://csv-parser/files/include_internal_data_frame_data_frame_hpp
// BEGIN GENERATED BODY unit.rust.dataframe.duplicate_key_policy
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DuplicateKeyPolicy {
    Overwrite,
    Throw,
    KeepFirst,
}
// END GENERATED BODY unit.rust.dataframe.duplicate_key_policy

// unit_id: unit.rust.dataframe.dataframe_struct
// description: Define the generic DataFrame<K> struct and its internal storage. Contains rows, keys, column names, physical column names, column index mapping, edit overlays, and keyed flag. Also includes internal RowOverlay type.
// requirements_refs: requirements://csv-parser/files/include_internal_data_frame_data_frame_hpp
// BEGIN GENERATED BODY unit.rust.dataframe.dataframe_struct
#[derive(Debug)]
pub struct RowOverlay {
    inner: std::sync::RwLock<Vec<Option<String>>>,
}

impl RowOverlay {
    pub fn with_len(n: usize) -> Self {
        RowOverlay {
            inner: std::sync::RwLock::new(vec![None; n]),
        }
    }

    pub fn read(&self) -> std::sync::RwLockReadGuard<'_, Vec<Option<String>>> {
        self.inner.read().unwrap()
    }

    pub fn write(&self) -> std::sync::RwLockWriteGuard<'_, Vec<Option<String>>> {
        self.inner.write().unwrap()
    }
}

impl Default for RowOverlay {
    fn default() -> Self {
        RowOverlay {
            inner: std::sync::RwLock::new(Vec::new()),
        }
    }
}

/// A generic keyed or unkeyed data frame storing CSV rows.
#[derive(Debug)]
pub struct DataFrame<K> {
    rows: Vec<crate::row::CSVRow>,
    keys: Vec<K>,
    key_index: std::collections::HashMap<K, usize>,
    col_names: std::sync::Arc<crate::col_names::ColNames>,
    physical_col_names: std::sync::Arc<crate::col_names::ColNames>,
    column_indices: Vec<usize>,
    edits: Vec<RowOverlay>,
    is_keyed: bool,
    key_column_index: Option<usize>,
}

impl<K> DataFrame<K> {
    /// Returns the number of rows in the DataFrame.
    pub fn size(&self) -> usize {
        self.rows.len()
    }

    /// Returns true if the DataFrame has no rows.
    pub fn empty(&self) -> bool {
        self.rows.is_empty()
    }

    /// Returns true if the DataFrame is keyed.
    pub fn is_keyed(&self) -> bool {
        self.is_keyed
    }

    /// Returns the column names in order.
    pub fn columns(&self) -> &[String] {
        &self.col_names.names
    }

    /// Returns an iterator over the rows of the DataFrame.
    pub fn iter(&self) -> DataFrameIterator<'_, K> {
        DataFrameIterator { dataframe: self, index: 0 }
    }

    /// Returns a mutable iterator over the rows of the DataFrame.
    pub fn iter_mut(&mut self) -> MutableDataFrameIterator<'_, K> {
        MutableDataFrameIterator { dataframe: &*self, index: 0 }
    }
}
// END GENERATED BODY unit.rust.dataframe.dataframe_struct

// Helper free function to build a CSVRow from a vector of strings and column names.
fn make_csv_row_from_strings(values: Vec<String>, col_names: Arc<crate::col_names::ColNames>) -> crate::row::CSVRow {
    let mut fields = Vec::new();
    let mut arena_bytes = Vec::new();
    for value in &values {
        let start = arena_bytes.len();
        arena_bytes.extend_from_slice(value.as_bytes());
        let len = value.len();
        fields.push(RawCSVField {
            start,
            length: len,
            has_double_quote: false,
            is_realized: false,
        });
    }
    let total_bytes = arena_bytes.len();
    let raw_data = RawCSVData {
        data: DataBuffer::Owned(Arc::from(arena_bytes)),
        fields,
        quote_arena: QuoteArena(Vec::new()),
        field_scalars: None,
        col_names,
        ws_flags: [false; 256],
        row_ends: vec![values.len()],
        row_byte_ends: vec![total_bytes],
        complete_prefix_length: 0,
        source_start: 0,
        initial_state: ParserDFAState::new(),
        ending_state: ParserDFAState::new(),
    };
    crate::row::CSVRow::new(Arc::new(raw_data), 0)
}

impl<K: std::hash::Hash + Eq + Clone> DataFrame<K> {
    /// Rebuild the key index from the current keys vector.
    fn rebuild_key_index(&mut self) {
        self.key_index.clear();
        for (i, key) in self.keys.iter().enumerate() {
            self.key_index.insert(key.clone(), i);
        }
    }
}

// unit_id: unit.rust.dataframe.dataframe_construct
// description: Implement constructors to create a DataFrame from a CSVReader. Unkeyed construction exhausts the reader into rows. Keyed construction validates the key column, respects DuplicateKeyPolicy, and handles missing key values according to a throw_on_missing_key flag. On error, appropriate CsvError is returned.
// requirements_refs: requirements://csv-parser/files/include_internal_data_frame_data_frame_hpp
// BEGIN GENERATED BODY unit.rust.dataframe.dataframe_construct
impl<K> DataFrame<K>
where
    K: std::hash::Hash + Eq + Clone + std::fmt::Debug + Default + crate::row::FromCSVField,
{
    /// Create an unkeyed DataFrame by consuming all remaining rows from the reader.
    pub fn from_reader(reader: &mut crate::reader::CSVReader) -> Result<Self, CsvError> {
        let col_names_arc = reader.col_names_ptr();
        let n_cols = col_names_arc.names.len();
        let mut df = DataFrame {
            rows: Vec::new(),
            keys: Vec::new(),
            key_index: std::collections::HashMap::new(),
            col_names: col_names_arc.clone(),
            physical_col_names: col_names_arc,
            column_indices: (0..n_cols).collect(),
            edits: Vec::new(),
            is_keyed: false,
            key_column_index: None,
        };

        let mut buffer = Vec::new();
        loop {
            let has_more = reader.read_chunk(&mut buffer, 50000)?;
            if !has_more {
                break;
            }
            df.append_unkeyed_batch(std::mem::take(&mut buffer));
        }
        Ok(df)
    }

    /// Create a keyed DataFrame from the reader, using the given column as key.
    pub fn from_reader_keyed(
        reader: &mut crate::reader::CSVReader,
        key_col: &str,
        policy: DuplicateKeyPolicy,
        throw_on_missing_key: bool,
    ) -> Result<Self, crate::error::CsvError> {
        if key_col.is_empty() {
            return Err(crate::error::CsvError::ColumnNotFound("empty key column".into()));
        }

        let col_names_arc = reader.col_names_ptr();
        let key_idx = col_names_arc
            .index_of(key_col)
            .ok_or_else(|| crate::error::CsvError::ColumnNotFound(key_col.to_string()))?;
        let n_cols = col_names_arc.names.len();

        let mut df = DataFrame {
            rows: Vec::new(),
            keys: Vec::new(),
            key_index: std::collections::HashMap::new(),
            col_names: col_names_arc.clone(),
            physical_col_names: col_names_arc,
            column_indices: (0..n_cols).collect(),
            edits: Vec::new(),
            is_keyed: true,
            key_column_index: Some(key_idx),
        };

        let key_func = |row: &crate::row::CSVRow| -> Result<K, crate::error::CsvError> {
            let key_result = (|| -> Result<K, crate::error::CsvError> {
                let field = row.index(key_idx)?;
                field.get::<K>()
            })();
            match key_result {
                Ok(k) => Ok(k),
                Err(e) => {
                    if throw_on_missing_key {
                        Err(e)
                    } else {
                        Ok(K::default())
                    }
                }
            }
        };

        let mut buffer = Vec::new();
        loop {
            let has_more = reader.read_chunk(&mut buffer, 50000)?;
            if !has_more {
                break;
            }
            df.append_keyed_batch(std::mem::take(&mut buffer), &key_func, &policy)?;
        }
        Ok(df)
    }

    /// Create a keyed DataFrame using a custom key extraction function.
    pub fn from_reader_with_key_func<F>(
        reader: &mut crate::reader::CSVReader,
        key_func: F,
        policy: DuplicateKeyPolicy,
    ) -> Result<Self, crate::error::CsvError>
    where
        F: Fn(&crate::row::CSVRow) -> Result<K, crate::error::CsvError>,
    {
        let col_names_arc = reader.col_names_ptr();
        let n_cols = col_names_arc.names.len();
        let mut df = DataFrame {
            rows: Vec::new(),
            keys: Vec::new(),
            key_index: std::collections::HashMap::new(),
            col_names: col_names_arc.clone(),
            physical_col_names: col_names_arc,
            column_indices: (0..n_cols).collect(),
            edits: Vec::new(),
            is_keyed: true,
            key_column_index: None,
        };

        let mut buffer = Vec::new();
        loop {
            let has_more = reader.read_chunk(&mut buffer, 50000)?;
            if !has_more {
                break;
            }
            df.append_keyed_batch(std::mem::take(&mut buffer), &key_func, &policy)?;
        }
        Ok(df)
    }

    /// Shorthand to construct a keyed DataFrame with Overwrite policy and throw_on_missing_key=true.
    pub fn from_reader_keyed_overwrite(
        reader: &mut crate::reader::CSVReader,
        key_col: &str,
    ) -> Result<Self, crate::error::CsvError> {
        Self::from_reader_keyed(reader, key_col, DuplicateKeyPolicy::Overwrite, true)
    }

    /// Convenience construction with Overwrite policy and throw_on_missing_key=false (C++ default).
    pub fn from_reader_keyed_default(
        reader: &mut crate::reader::CSVReader,
        key_col: &str,
    ) -> Result<Self, crate::error::CsvError> {
        Self::from_reader_keyed(reader, key_col, DuplicateKeyPolicy::Overwrite, false)
    }

    /// Construct an unkeyed DataFrame from a batch of rows.
    pub fn from_rows(rows: Vec<crate::row::CSVRow>) -> Self {
        let col_names_arc = if rows.is_empty() {
            std::sync::Arc::new(crate::col_names::ColNames::default())
        } else {
            rows[0].data.col_names.clone()
        };
        let n_cols = col_names_arc.names.len();
        let row_count = rows.len();
        DataFrame {
            rows,
            keys: Vec::new(),
            key_index: std::collections::HashMap::new(),
            col_names: col_names_arc.clone(),
            physical_col_names: col_names_arc,
            column_indices: (0..n_cols).collect(),
            edits: std::iter::repeat_with(move || RowOverlay::with_len(n_cols)).take(row_count).collect(),
            is_keyed: false,
            key_column_index: None,
        }
    }

    /// Construct an unkeyed DataFrame by reading a CSV file.
    pub fn from_file(filename: &str, format: Option<crate::format::CSVFormat>) -> Result<Self, CsvError> {
        let mut reader = crate::reader::CSVReader::new(filename, format)?;
        DataFrame::from_reader(&mut reader)
    }

    // Private helper: append a batch of rows to an unkeyed DataFrame.
    fn append_unkeyed_batch(&mut self, batch: Vec<crate::row::CSVRow>) {
        let n_phys = self.physical_col_names.names.len();
        let batch_len = batch.len();
        self.rows.extend(batch);
        self.edits.extend(std::iter::repeat_with(move || RowOverlay::with_len(n_phys)).take(batch_len));
    }

    // Private helper: append a batch of rows to a keyed DataFrame, applying duplicate key policy.
    fn append_keyed_batch(
        &mut self,
        batch: Vec<crate::row::CSVRow>,
        key_func: &impl Fn(&crate::row::CSVRow) -> Result<K, crate::error::CsvError>,
        policy: &DuplicateKeyPolicy,
    ) -> Result<(), crate::error::CsvError> {
        for row in batch {
            let key = key_func(&row)?;
            if let Some(&existing_idx) = self.key_index.get(&key) {
                match policy {
                    DuplicateKeyPolicy::Throw => {
                        return Err(crate::error::CsvError::DuplicateKey(format!("{:?}", key)));
                    }
                    DuplicateKeyPolicy::Overwrite => {
                        self.rows[existing_idx] = row;
                    }
                    DuplicateKeyPolicy::KeepFirst => {
                        // skip this row
                    }
                }
            } else {
                let new_idx = self.rows.len();
                let n_phys = self.physical_col_names.names.len();
                self.rows.push(row);
                self.keys.push(key.clone());
                self.key_index.insert(key, new_idx);
                self.edits.push(RowOverlay::with_len(n_phys));
            }
        }
        Ok(())
    }
}

impl<K> DataFrame<K> {
    /// Construct an unkeyed DataFrame from a batch of rows, using the given column names.
    pub fn from_rows_with_col_names(rows: Vec<crate::row::CSVRow>, col_names: std::sync::Arc<crate::col_names::ColNames>) -> Self {
        let n_cols = col_names.names.len();
        let row_count = rows.len();
        DataFrame {
            rows,
            keys: Vec::new(),
            key_index: std::collections::HashMap::new(),
            col_names: col_names.clone(),
            physical_col_names: col_names,
            column_indices: (0..n_cols).collect(),
            edits: std::iter::repeat_with(move || RowOverlay::with_len(n_cols)).take(row_count).collect(),
            is_keyed: false,
            key_column_index: None,
        }
    }
}

// END GENERATED BODY unit.rust.dataframe.dataframe_construct

// unit_id: unit.rust.dataframe.proxies
// description: Define proxy types DataFrameRow and DataFrameCell, and implement index-based access to rows and cells. DataFrameRow provides access by column name or position, respecting mutability. DataFrameCell reads from the row or overlay edits, and allows assignment if mutable. DataFrame::operator_index returns a DataFrameRow (by key or index).
// requirements_refs: requirements://csv-parser/files/include_internal_data_frame_data_frame_row_hpp, requirements://csv-parser/files/include_internal_data_frame_data_frame_cell_hpp
// BEGIN GENERATED BODY unit.rust.dataframe.proxies
#[derive(Debug)]
pub struct DataFrameRow<'a, K> {
    pub(crate) dataframe: &'a DataFrame<K>,
    pub(crate) row_idx: usize,
    pub(crate) can_mutate: bool,
}

#[derive(Debug)]
pub struct DataFrameCell<'a, K> {
    pub(crate) row_proxy: &'a DataFrameRow<'a, K>,
    pub(crate) col_idx: usize,
}

impl<'a, K> DataFrameRow<'a, K> {
    pub fn get(&self, col: &str) -> Result<DataFrameCell<'_, K>, CsvError> {
        let col_names = &self.dataframe.col_names;
        let logical_idx = col_names.index_of(col)
            .ok_or_else(|| CsvError::ColumnNotFound(col.to_string()))?;
        let physical_idx = self.dataframe.column_indices[logical_idx];
        Ok(DataFrameCell {
            row_proxy: self,
            col_idx: physical_idx,
        })
    }

    pub fn get_pos(&self, pos: usize) -> Result<DataFrameCell<'_, K>, CsvError> {
        if pos >= self.dataframe.column_indices.len() {
            return Err(CsvError::OutOfRange(
                format!("column position {} out of range", pos)
            ));
        }
        let physical_idx = self.dataframe.column_indices[pos];
        Ok(DataFrameCell {
            row_proxy: self,
            col_idx: physical_idx,
        })
    }
}

impl<'a, K> DataFrameCell<'a, K> {
    pub fn get<T: crate::row::FromCSVField + std::str::FromStr>(&self) -> Result<T, CsvError> {
        let row_idx = self.row_proxy.row_idx;
        let col_idx = self.col_idx;
        let dataframe = self.row_proxy.dataframe;

        // Check edit overlay first
        let row_edits = &dataframe.edits[row_idx];
        {
            let edits = row_edits.read();
            if let Some(Some(edit_str)) = edits.get(col_idx) {
                return edit_str.parse::<T>()
                    .map_err(|_| CsvError::Conversion(crate::CsvConversionError::NotANumber));
            }
        }

        // Fallback to underlying CSVRow
        let row = &dataframe.rows[row_idx];
        let field = row.index(col_idx)?;
        field.get::<T>()
    }

    pub fn assign(&mut self, value: &str) -> Result<(), CsvError> {
        if !self.row_proxy.can_mutate {
            return Err(CsvError::Other("cannot edit const cell".to_string()));
        }
        let row_idx = self.row_proxy.row_idx;
        let col_idx = self.col_idx;
        let row_edits = &self.row_proxy.dataframe.edits[row_idx];
        let mut edits = row_edits.write();
        if col_idx < edits.len() {
            edits[col_idx] = Some(value.to_owned());
        } else {
            edits.resize(col_idx + 1, None);
            edits[col_idx] = Some(value.to_owned());
        }
        Ok(())
    }
}

impl<K: std::hash::Hash + Eq + std::fmt::Debug> DataFrame<K> {
    /// Returns a row by key; error if not keyed or key not found.
    pub fn operator_index(&self, key: &K) -> Result<DataFrameRow<'_, K>, CsvError> {
        if !self.is_keyed {
            return Err(CsvError::NotKeyed("DataFrame is not keyed".into()));
        }
        let idx = self.key_index.get(key)
            .ok_or_else(|| CsvError::KeyNotFound(format!("{:?}", key)))?;
        Ok(DataFrameRow {
            dataframe: self,
            row_idx: *idx,
            can_mutate: false,
        })
    }

    pub fn operator_index_mut(&mut self, key: &K) -> Result<DataFrameRow<'_, K>, CsvError> {
        if !self.is_keyed {
            return Err(CsvError::NotKeyed("DataFrame is not keyed".into()));
        }
        let idx = self.key_index.get(key)
            .ok_or_else(|| CsvError::KeyNotFound(format!("{:?}", key)))?;
        Ok(DataFrameRow {
            dataframe: &*self,
            row_idx: *idx,
            can_mutate: true,
        })
    }
}

impl<K> DataFrame<K> {
    /// Returns a row by positional index; error if out of range.
    pub fn operator_index_by_index(&self, idx: usize) -> Result<DataFrameRow<'_, K>, CsvError> {
        if idx >= self.rows.len() {
            return Err(CsvError::OutOfRange(format!("index {} out of range (size {})", idx, self.rows.len())));
        }
        Ok(DataFrameRow {
            dataframe: self,
            row_idx: idx,
            can_mutate: false,
        })
    }

    pub fn operator_index_by_index_mut(&mut self, idx: usize) -> Result<DataFrameRow<'_, K>, CsvError> {
        if idx >= self.rows.len() {
            return Err(CsvError::OutOfRange(format!("index {} out of range (size {})", idx, self.rows.len())));
        }
        Ok(DataFrameRow {
            dataframe: &*self,
            row_idx: idx,
            can_mutate: true,
        })
    }
}
// END GENERATED BODY unit.rust.dataframe.proxies

// Iterator support
pub struct DataFrameIterator<'a, K> {
    dataframe: &'a DataFrame<K>,
    index: usize,
}

impl<'a, K> Iterator for DataFrameIterator<'a, K> {
    type Item = DataFrameRow<'a, K>;
    fn next(&mut self) -> Option<Self::Item> {
        if self.index >= self.dataframe.rows.len() {
            return None;
        }
        let row = DataFrameRow {
            dataframe: self.dataframe,
            row_idx: self.index,
            can_mutate: false,
        };
        self.index += 1;
        Some(row)
    }
}

impl<'a, K> IntoIterator for &'a DataFrame<K> {
    type Item = DataFrameRow<'a, K>;
    type IntoIter = DataFrameIterator<'a, K>;
    fn into_iter(self) -> Self::IntoIter {
        DataFrameIterator { dataframe: self, index: 0 }
    }
}

// Mutable iterator support
pub struct MutableDataFrameIterator<'a, K> {
    dataframe: &'a DataFrame<K>,
    index: usize,
}

impl<'a, K> Iterator for MutableDataFrameIterator<'a, K> {
    type Item = DataFrameRow<'a, K>;
    fn next(&mut self) -> Option<Self::Item> {
        if self.index >= self.dataframe.rows.len() {
            return None;
        }
        let row = DataFrameRow {
            dataframe: self.dataframe,
            row_idx: self.index,
            can_mutate: true,
        };
        self.index += 1;
        Some(row)
    }
}

impl<'a, K> IntoIterator for &'a mut DataFrame<K> {
    type Item = DataFrameRow<'a, K>;
    type IntoIter = MutableDataFrameIterator<'a, K>;
    fn into_iter(self) -> Self::IntoIter {
        MutableDataFrameIterator { dataframe: &*self, index: 0 }
    }
}

// unit_id: unit.rust.dataframe.column_ops
// description: Implement column-wise apply operations (single-threaded, parallel), and structural mutations: insert_row, insert_column, erase_column. Parallel apply uses a user-provided executor trait. insert_row validates column count and key uniqueness, inserts at given index, and invalidates key index. Column mutations update column names and indices.
// requirements_refs: requirements://csv-parser/files/include_internal_data_frame_data_frame_column_hpp
// BEGIN GENERATED BODY unit.rust.dataframe.column_ops

/// Lightweight typed column view that accesses cell values in a single column.
/// Mirrors C++ DataFrameColumn, providing lazy typed access via `get<T>`.
pub struct ColumnView<'a> {
    rows: &'a [CSVRow],
    edits: &'a [RowOverlay],
    col_indices: &'a [usize],
    col_names: &'a std::sync::Arc<ColNames>,
    column_index: usize,
}

impl<'a> ColumnView<'a> {
    /// Column name.
    pub fn name(&self) -> &str {
        &self.col_names.names[self.column_index]
    }

    /// Number of rows.
    pub fn len(&self) -> usize {
        self.rows.len()
    }

    /// Get the typed value at `row` index.
    pub fn get<T: crate::row::FromCSVField + std::str::FromStr>(&self, row: usize) -> Result<T, CsvError> {
        if row >= self.len() {
            return Err(CsvError::OutOfRange(format!("row index {} out of range (len {})", row, self.len())));
        }
        let phys_col = self.col_indices[self.column_index];
        let row_edits = &self.edits[row];
        {
            let edits = row_edits.read();
            if let Some(val) = &edits[phys_col] {
                return val.parse::<T>()
                    .map_err(|_| CsvError::Conversion(crate::CsvConversionError::NotANumber));
            }
        }
        let row_obj = &self.rows[row];
        let field = row_obj.index(phys_col)?;
        field.get::<T>()
    }
}

impl<K> DataFrame<K> {
    /// Apply `f` to each column in parallel using the given executor.
    /// The callback receives a `ColumnView` and a mutable reference to a per-column state.
    /// The executor ensures each column gets a dedicated mutable reference to `states[i]`,
    /// guaranteeing sound concurrent access without unnecessary trait bounds.
    pub fn column_parallel_apply<F, S>(
        &self,
        exec: &dyn crate::DataFrameExecutor<K>,
        states: &mut [S],
        f: F,
    ) -> Result<(), CsvError>
    where
        F: Fn(ColumnView<'_>, &mut S) + Sync,
    {
        let n_cols = self.column_indices.len();
        if states.len() != n_cols {
            return Err(CsvError::InvalidArgument(
                format!("states length ({}) must equal number of columns ({})", states.len(), n_cols),
            ));
        }

        let rows = &self.rows[..];
        let edits = &self.edits[..];
        let columns = &self.column_indices;
        let col_names = &self.col_names;
        let f = &f;
        let ps = ParallelStates::new(states);

        exec.parallel_for(n_cols, &|i| {
            let col_view = ColumnView {
                rows,
                edits,
                col_indices: columns,
                col_names,
                column_index: i,
            };
            f(col_view, ps.get_mut(i));
        })
    }

    /// Same as `column_parallel_apply` but only for the specified column indices.
    /// Validates indices and state count before spawning any tasks.
    pub fn column_parallel_apply_indices<F, S>(
        &self,
        exec: &dyn crate::DataFrameExecutor<K>,
        column_indices: &[usize],
        states: &mut [S],
        f: F,
    ) -> Result<(), CsvError>
    where
        F: Fn(ColumnView<'_>, &mut S) + Sync,
    {
        if states.len() != column_indices.len() {
            return Err(CsvError::InvalidArgument(
                format!("states length ({}) must match column_indices length ({})", states.len(), column_indices.len()),
            ));
        }

        let n_cols = self.column_indices.len();
        for &idx in column_indices {
            if idx >= n_cols {
                return Err(CsvError::OutOfRange(
                    format!("column index {} out of range (total columns {})", idx, n_cols),
                ));
            }
        }

        let rows = &self.rows[..];
        let edits = &self.edits[..];
        let col_names = &self.col_names;
        let col_indices = &self.column_indices;
        let f = &f;
        let ps = ParallelStates::new(states);

        exec.parallel_for(column_indices.len(), &|slot| {
            let col_idx = column_indices[slot];
            let col_view = ColumnView {
                rows,
                edits,
                col_indices,
                col_names,
                column_index: col_idx,
            };
            f(col_view, ps.get_mut(slot));
        })
    }

    /// Apply a closure to each column sequentially (no executor).
    /// This is a Rust-only convenience method.
    pub fn column_apply<F>(&self, f: F)
    where
        F: Fn(ColumnView<'_>),
    {
        for i in 0..self.column_indices.len() {
            let col_view = ColumnView {
                rows: &self.rows,
                edits: &self.edits,
                col_indices: &self.column_indices,
                col_names: &self.col_names,
                column_index: i,
            };
            f(col_view);
        }
    }

    pub fn insert_row(&mut self, idx: usize, row_values: Vec<String>) -> Result<(), CsvError>
    where
        K: std::hash::Hash + Eq + Clone + std::fmt::Debug + Default + crate::row::FromCSVField,
    {
        if idx > self.rows.len() {
            return Err(CsvError::OutOfRange("insertion index out of range".into()));
        }
        let n_cols = self.column_indices.len();
        if n_cols == 0 && !row_values.is_empty() {
            return Err(CsvError::InvalidArgument("cannot insert a non-empty row into a DataFrame without columns".into()));
        }
        if n_cols > 0 && row_values.len() != n_cols {
            return Err(CsvError::InvalidArgument(format!(
                "inserted row field count must match DataFrame column count: expected {}, got {}",
                n_cols, row_values.len()
            )));
        }
        // Build CSVRow from the provided strings, using physical column names
        let csv_row = make_csv_row_from_strings(row_values, self.physical_col_names.clone());

        // Handle keyed DataFrames
        if self.is_keyed {
            if let Some(key_col_idx) = self.key_column_index {
                // Extract key from the newly constructed CSVRow
                let field = csv_row.index(key_col_idx)?;
                let key: K = field.get::<K>()
                    .map_err(|_| CsvError::Other("key extraction failed".into()))?;
                // Duplicate key policy: insert_row always throws on duplicate
                if self.key_index.contains_key(&key) {
                    return Err(CsvError::DuplicateKey(format!("{:?}", key)));
                }
                self.keys.insert(idx, key);
            } else {
                return Err(CsvError::Other(
                    "insert_row: keyed DataFrame missing key column index".into(),
                ));
            }
        }

        // Insert the row and a fresh edit overlay
        self.rows.insert(idx, csv_row);
        self.edits.insert(idx, RowOverlay::with_len(self.physical_col_names.names.len()));

        // Rebuild key index because indices shifted
        if self.is_keyed {
            self.rebuild_key_index();
        }
        Ok(())
    }

    pub fn insert_column(&mut self, name: String, idx: usize) -> Result<(), CsvError> {
        if idx > self.column_indices.len() {
            return Err(CsvError::ColumnNotFound("column index out of range".into()));
        }

        {
            let mut new_names = self.col_names.names.clone();
            new_names.insert(idx, name.clone());
            let col_names = Arc::make_mut(&mut self.col_names);
            col_names.set_col_names(new_names);
        }

        let new_phys_idx = self.physical_col_names.names.len();
        {
            let mut phys_names = self.physical_col_names.names.clone();
            phys_names.push(String::new());
            let phys = Arc::make_mut(&mut self.physical_col_names);
            phys.set_col_names(phys_names);
        }

        self.column_indices.insert(idx, new_phys_idx);

        for row_edit in &self.edits {
            {
                let mut edits = row_edit.write();
                let old_len = edits.len();
                let mut new_overlay = Vec::with_capacity(old_len + 1);
                for col in 0..old_len {
                    new_overlay.push(edits[col].clone());
                }
                new_overlay.push(Some(String::new()));
                *edits = new_overlay;
            }
        }

        self.key_index.clear();

        Ok(())
    }

    pub fn erase_column(&mut self, name: &str) -> Result<(), CsvError> {
        let logical_idx = self
            .col_names
            .index_of(name)
            .ok_or_else(|| CsvError::ColumnNotFound(name.to_string()))?;

        {
            let mut new_names = self.col_names.names.clone();
            new_names.remove(logical_idx);
            let col_names = Arc::make_mut(&mut self.col_names);
            col_names.set_col_names(new_names);
        }

        self.column_indices.remove(logical_idx);

        self.key_index.clear();

        Ok(())
    }
}
// END GENERATED BODY unit.rust.dataframe.column_ops

#[cfg(test)]
mod tests {
    use super::*;
    use crate as crate_extern; // for macro
    use crate::CsvError;

    fn col_names_with_names(names: Vec<String>) -> std::sync::Arc<ColNames> {
        let mut cn = ColNames::new();
        cn.set_col_names(names);
        std::sync::Arc::new(cn)
    }

    fn create_mixed_df() -> DataFrame<String> {
        let col_names = col_names_with_names(vec!["int_col".into(), "float_col".into(), "string_col".into()]);
        let row = make_csv_row_from_strings(vec!["10".into(), "3.14".into(), "hello".into()], col_names.clone());
        DataFrame::<String>::from_rows(vec![row])
    }

    #[test]
    fn test_column_parallel_apply_sync() {
        let df = create_mixed_df();
        let exec = SyncExecutor::<String>::new();
        let mut states: Vec<Vec<String>> = vec![Vec::new(); df.columns().len()];
        df.column_parallel_apply(&exec, &mut states, |col_view, state| {
            for row_idx in 0..col_view.len() {
                let val: String = col_view.get::<String>(row_idx).unwrap();
                state.push(val);
            }
        }).unwrap();

        assert_eq!(states.len(), 3);
        assert_eq!(states[0], vec!["10"]);
        assert_eq!(states[1], vec!["3.14"]);
        assert_eq!(states[2], vec!["hello"]);
    }

    #[test]
    fn test_column_view_get_out_of_range_error() {
        let df = create_mixed_df();
        let col_view = ColumnView {
            rows: &df.rows,
            edits: &df.edits,
            col_indices: &df.column_indices,
            col_names: &df.col_names,
            column_index: 0,
        };
        let err = col_view.get::<String>(999).unwrap_err();
        assert!(matches!(err, CsvError::OutOfRange(_)));
    }

    #[test]
    fn test_dataframe_unchanged_after_apply() {
        let df = create_mixed_df();
        let exec = SyncExecutor::<String>::new();
        let mut states = vec![0usize; df.columns().len()];
        df.column_parallel_apply(&exec, &mut states, |_col_view, state| {
            *state += 1;
        }).unwrap();
        assert_eq!(df.size(), 1);
        let cell: i32 = df.operator_index_by_index(0).unwrap().get("int_col").unwrap().get().unwrap();
        assert_eq!(cell, 10);
    }

    #[test]
    fn test_mutable_iterator_assign_and_read() {
        let col_names = col_names_with_names(vec!["key".to_string()]);
        let row = make_csv_row_from_strings(vec!["old".to_string()], col_names.clone());
        let mut df = DataFrame::<String>::from_rows_with_col_names(vec![row], col_names);
        for row in &mut df {
            let mut cell = row.get("key").unwrap();
            cell.assign("new").unwrap();
        }
        let row_after = df.operator_index_by_index(0).unwrap();
        let val: String = row_after.get("key").unwrap().get().unwrap();
        assert_eq!(val, "new");
    }

    #[test]
    fn test_get_pos_returns_out_of_range() {
        let col_names = col_names_with_names(vec!["col1".into(), "col2".into()]);
        let row = make_csv_row_from_strings(vec!["a".into()], col_names.clone());
        let df = DataFrame::<String>::from_rows_with_col_names(vec![row], col_names);
        let row_proxy = df.operator_index_by_index(0).unwrap();
        let err = row_proxy.get_pos(3).unwrap_err();
        assert!(matches!(err, CsvError::OutOfRange(_)));
    }

    #[test]
    fn test_get_returns_column_not_found() {
        let col_names = col_names_with_names(vec!["col1".into()]);
        let row = make_csv_row_from_strings(vec!["val".into()], col_names.clone());
        let df = DataFrame::<String>::from_rows_with_col_names(vec![row], col_names);
        let row_proxy = df.operator_index_by_index(0).unwrap();
        let err = row_proxy.get("nonexistent").unwrap_err();
        assert!(matches!(err, CsvError::ColumnNotFound(_)));
    }

    #[test]
    fn test_insert_row_out_of_range() {
        let col_names = col_names_with_names(vec!["col1".into()]);
        let row = make_csv_row_from_strings(vec!["val".into()], col_names.clone());
        let mut df = DataFrame::<String>::from_rows_with_col_names(vec![row], col_names);
        let err = df.insert_row(999, vec!["new".into()]).unwrap_err();
        assert!(matches!(err, CsvError::OutOfRange(_)));
    }

    #[test]
    fn test_insert_row_invalid_column_count() {
        let col_names = col_names_with_names(vec!["col1".into(), "col2".into()]);
        let row = make_csv_row_from_strings(vec!["a".into(), "b".into()], col_names.clone());
        let mut df = DataFrame::<String>::from_rows_with_col_names(vec![row], col_names);
        let err = df.insert_row(1, vec!["c".into(), "d".into(), "e".into()]).unwrap_err();
        assert!(matches!(err, CsvError::InvalidArgument(_)));
    }
}
