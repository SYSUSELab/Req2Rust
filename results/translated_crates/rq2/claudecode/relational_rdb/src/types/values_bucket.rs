//! ValuesBucket - A row of key-value pairs representing column names and their values.
//!
//! Equivalent to `OHOS::NativeRdb::ValuesBucket`.

use std::collections::HashMap;
use crate::types::value_object::ValueObject;

/// Represents a single row of data as a map of column names to values.
#[derive(Debug, Clone, Default)]
pub struct ValuesBucket {
    values: HashMap<String, ValueObject>,
}

impl ValuesBucket {
    /// Creates a new empty ValuesBucket.
    pub fn new() -> Self {
        ValuesBucket {
            values: HashMap::new(),
        }
    }

    /// Creates a ValuesBucket with pre-allocated capacity.
    pub fn with_capacity(capacity: usize) -> Self {
        ValuesBucket {
            values: HashMap::with_capacity(capacity),
        }
    }

    /// Inserts a key-value pair into the bucket.
    pub fn put<V: Into<ValueObject>>(&mut self, column: &str, value: V) {
        self.values.insert(column.to_string(), value.into());
    }

    /// Inserts a ValueObject directly.
    pub fn put_value(&mut self, column: &str, value: ValueObject) {
        self.values.insert(column.to_string(), value);
    }

    /// Gets a value by column name.
    pub fn get(&self, column: &str) -> Option<&ValueObject> {
        self.values.get(column)
    }

    /// Returns true if the bucket contains the given column.
    pub fn contains(&self, column: &str) -> bool {
        self.values.contains_key(column)
    }

    /// Returns the number of entries in the bucket.
    pub fn len(&self) -> usize {
        self.values.len()
    }

    /// Returns true if the bucket is empty.
    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }

    /// Returns an iterator over the column names.
    pub fn columns(&self) -> impl Iterator<Item = &String> {
        self.values.keys()
    }

    /// Returns an iterator over (column_name, value) pairs.
    pub fn iter(&self) -> impl Iterator<Item = (&String, &ValueObject)> {
        self.values.iter()
    }

    /// Clears all values from the bucket.
    pub fn clear(&mut self) {
        self.values.clear();
    }

    /// Removes a column from the bucket.
    pub fn remove(&mut self, column: &str) -> Option<ValueObject> {
        self.values.remove(column)
    }

    /// Returns a reference to the underlying HashMap.
    pub fn as_map(&self) -> &HashMap<String, ValueObject> {
        &self.values
    }

    /// Consumes the bucket and returns the underlying HashMap.
    pub fn into_map(self) -> HashMap<String, ValueObject> {
        self.values
    }
}

impl PartialEq for ValuesBucket {
    fn eq(&self, other: &Self) -> bool {
        if self.values.len() != other.values.len() {
            return false;
        }
        for (k, v) in &self.values {
            match other.values.get(k) {
                Some(ov) if ov == v => continue,
                _ => return false,
            }
        }
        true
    }
}

/// Row is a type alias for ValuesBucket (matching OHOS convention).
pub type Row = ValuesBucket;
/// Rows is a vector of ValuesBuckets.
pub type Rows = Vec<ValuesBucket>;

impl From<HashMap<String, ValueObject>> for ValuesBucket {
    fn from(values: HashMap<String, ValueObject>) -> Self {
        ValuesBucket { values }
    }
}

impl FromIterator<(String, ValueObject)> for ValuesBucket {
    fn from_iter<I: IntoIterator<Item = (String, ValueObject)>>(iter: I) -> Self {
        ValuesBucket {
            values: HashMap::from_iter(iter),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_values_bucket_basic() {
        let mut bucket = ValuesBucket::new();
        bucket.put("id", 1i64);
        bucket.put("name", "test");
        bucket.put("active", true);

        assert_eq!(bucket.len(), 3);
        assert!(bucket.contains("id"));
        assert!(!bucket.contains("missing"));

        let id = bucket.get("id").unwrap();
        assert_eq!(id, &ValueObject::Int(1));
    }
}
