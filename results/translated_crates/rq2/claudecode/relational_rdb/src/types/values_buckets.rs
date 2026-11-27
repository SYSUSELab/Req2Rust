//! ValuesBuckets - A collection of rows for batch operations.
//!
//! Equivalent to `OHOS::NativeRdb::ValuesBuckets`.

use crate::types::values_bucket::ValuesBucket;
use crate::types::value_object::ValueObject;
use std::collections::HashMap;

/// A collection of rows (ValuesBuckets) used for batch insert/update operations.
/// Unlike a simple Vec<ValuesBucket>, this struct stores values column-major for efficiency.
#[derive(Debug, Clone, Default)]
pub struct ValuesBuckets {
    /// Column-major storage: map from column name to vector of values (one per row)
    columns: HashMap<String, Vec<ValueObject>>,
    /// Number of rows
    row_count: usize,
}

impl ValuesBuckets {
    /// Creates a new empty ValuesBuckets.
    pub fn new() -> Self {
        ValuesBuckets {
            columns: HashMap::new(),
            row_count: 0,
        }
    }

    /// Creates a ValuesBuckets from a vector of rows (row-major to column-major conversion).
    pub fn from_rows(rows: &[ValuesBucket]) -> Self {
        let mut buckets = ValuesBuckets::new();
        if rows.is_empty() {
            return buckets;
        }
        buckets.row_count = rows.len();

        // Collect all column names
        let mut col_names: Vec<String> = Vec::new();
        let mut seen = std::collections::HashSet::new();
        for row in rows {
            for col in row.columns() {
                if seen.insert(col.clone()) {
                    col_names.push(col.clone());
                }
            }
        }

        // Fill column vectors
        for col_name in &col_names {
            let mut col_values: Vec<ValueObject> = Vec::with_capacity(rows.len());
            for row in rows {
                col_values.push(row.get(col_name).cloned().unwrap_or_default());
            }
            buckets.columns.insert(col_name.clone(), col_values);
        }

        buckets
    }

    /// Creates a ValuesBuckets from row-major data directly.
    pub fn from_row_maps(rows: Vec<HashMap<String, ValueObject>>) -> Self {
        let mut buckets = ValuesBuckets::new();
        if rows.is_empty() {
            return buckets;
        }
        buckets.row_count = rows.len();

        let mut col_names: Vec<String> = Vec::new();
        let mut seen = std::collections::HashSet::new();
        for row in &rows {
            for col in row.keys() {
                if seen.insert(col.clone()) {
                    col_names.push(col.clone());
                }
            }
        }

        for col_name in &col_names {
            let col_values: Vec<ValueObject> = rows
                .iter()
                .map(|row| row.get(col_name).cloned().unwrap_or_default())
                .collect();
            buckets.columns.insert(col_name.clone(), col_values);
        }

        buckets
    }

    /// Returns the number of rows.
    pub fn row_count(&self) -> usize {
        self.row_count
    }

    /// Returns the number of columns.
    pub fn column_count(&self) -> usize {
        self.columns.len()
    }

    /// Returns true if there are no rows.
    pub fn is_empty(&self) -> bool {
        self.row_count == 0
    }

    /// Returns the values for a given column across all rows.
    pub fn get_column(&self, column: &str) -> Option<&[ValueObject]> {
        self.columns.get(column).map(|v| v.as_slice())
    }

    /// Returns an iterator over column names.
    pub fn columns_iter(&self) -> impl Iterator<Item = &String> {
        self.columns.keys()
    }

    /// Returns an iterator over (column_name, values) pairs.
    pub fn iter(&self) -> impl Iterator<Item = (&String, &Vec<ValueObject>)> {
        self.columns.iter()
    }

    /// Converts to row-major format (Vec<ValuesBucket>).
    pub fn to_rows(&self) -> Vec<ValuesBucket> {
        let mut rows: Vec<ValuesBucket> = (0..self.row_count)
            .map(|_| ValuesBucket::with_capacity(self.columns.len()))
            .collect();

        for (col_name, col_values) in &self.columns {
            for (i, value) in col_values.iter().enumerate() {
                rows[i].put_value(col_name, value.clone());
            }
        }

        rows
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_values_buckets() {
        let mut row1 = ValuesBucket::new();
        row1.put("id", 1i64);
        row1.put("name", "alice");

        let mut row2 = ValuesBucket::new();
        row2.put("id", 2i64);
        row2.put("name", "bob");

        let rows = vec![row1, row2];
        let buckets = ValuesBuckets::from_rows(&rows);

        assert_eq!(buckets.row_count(), 2);
        assert_eq!(buckets.column_count(), 2);

        let ids = buckets.get_column("id").unwrap();
        assert_eq!(ids.len(), 2);
        assert_eq!(ids[0], ValueObject::Int(1));
        assert_eq!(ids[1], ValueObject::Int(2));
    }
}
