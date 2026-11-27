use crate::ValueObject;
use crate::types::{ColumnType, Asset, AssetStatus};
use crate::error::{Result, Error, OH_Rdb_ErrCode};
use crate::result_set::ResultSet;
use std::collections::HashMap;

/// Minimal mock ResultSet implementation for compilation and basic testing.
/// In production this would wrap a native database cursor.
pub struct MockResultSet {
    rows: Vec<Vec<ValueObject>>,
    col_names: Vec<String>,
    col_types: Vec<ColumnType>,
    row_index: i32,
    closed: bool,
}

impl MockResultSet {
    pub fn empty() -> Self {
        MockResultSet {
            rows: vec![],
            col_names: vec![],
            col_types: vec![],
            row_index: -1,
            closed: false,
        }
    }

    pub fn new(rows: Vec<Vec<ValueObject>>, col_names: Vec<String>, col_types: Vec<ColumnType>) -> Self {
        MockResultSet {
            rows,
            col_names,
            col_types,
            row_index: -1,
            closed: false,
        }
    }

    fn check_open(&self) -> Result<()> {
        if self.closed {
            Err(Error::new(OH_Rdb_ErrCode::AlreadyClosed, "ResultSet is closed"))
        } else {
            Ok(())
        }
    }

    fn check_position(&self) -> Result<()> {
        if self.row_index < 0 || self.row_index >= self.rows.len() as i32 {
            Err(Error::new(OH_Rdb_ErrCode::RowOutRange, "Invalid row position"))
        } else {
            Ok(())
        }
    }
}

impl crate::result_set::ResultSet for MockResultSet {
    fn go_to_next_row(&mut self) -> Result<bool> {
        self.check_open()?;
        if self.row_index + 1 < self.rows.len() as i32 {
            self.row_index += 1;
            Ok(true)
        } else {
            self.row_index = self.rows.len() as i32;
            Ok(false)
        }
    }

    fn go_to_previous_row(&mut self) -> Result<bool> {
        self.check_open()?;
        if self.row_index > 0 {
            self.row_index -= 1;
            Ok(true)
        } else {
            Ok(false)
        }
    }

    fn go_to_first_row(&mut self) -> Result<bool> {
        self.check_open()?;
        if self.rows.is_empty() {
            Ok(false)
        } else {
            self.row_index = 0;
            Ok(true)
        }
    }

    fn go_to_last_row(&mut self) -> Result<bool> {
        self.check_open()?;
        if self.rows.is_empty() {
            Ok(false)
        } else {
            self.row_index = (self.rows.len() - 1) as i32;
            Ok(true)
        }
    }

    fn get_row_index(&self) -> i32 {
        self.row_index
    }

    fn get_column_count(&self) -> Result<i32> {
        self.check_open()?;
        Ok(self.col_names.len() as i32)
    }

    fn get_column_name(&self, index: i32) -> Result<String> {
        self.check_open()?;
        if index < 0 || index as usize >= self.col_names.len() {
            Err(Error::new(OH_Rdb_ErrCode::ColumnOutRange, "Resultset is empty or column index is out of bounds."))
        } else {
            Ok(self.col_names[index as usize].clone())
        }
    }

    fn get_column_index(&self, name: &str) -> Result<i32> {
        self.check_open()?;
        for (i, col_name) in self.col_names.iter().enumerate() {
            if col_name == name {
                return Ok(i as i32);
            }
        }
        Err(Error::new(OH_Rdb_ErrCode::NotExist, "column name not found"))
    }

    fn get_column_type(&self, index: i32) -> Result<crate::ColumnType> {
        self.check_open()?;
        if index < 0 || index as usize >= self.col_types.len() {
            Err(Error::new(OH_Rdb_ErrCode::ColumnOutRange, "Resultset is empty or column index is out of bounds."))
        } else {
            Ok(self.col_types[index as usize].clone())
        }
    }

    fn is_column_null(&self, index: i32) -> Result<bool> {
        self.check_open()?;
        self.check_position()?;
        if index < 0 || (index as usize) >= self.col_names.len() {
            return Err(Error::new(OH_Rdb_ErrCode::ColumnOutRange, "Resultset is empty or column index is out of bounds."));
        }
        if let Some(row) = self.rows.get(self.row_index as usize) {
            Ok(matches!(row.get(index as usize), Some(ValueObject::Null) | None))
        } else {
            Err(Error::new(OH_Rdb_ErrCode::InternalError, "row index invalid"))
        }
    }

    fn is_closed(&self) -> bool {
        self.closed
    }

    fn get_string(&self, index: i32) -> Result<String> {
        self.check_open()?;
        self.check_position()?;
        if index < 0 || (index as usize) >= self.col_names.len() {
            return Err(Error::new(OH_Rdb_ErrCode::ColumnOutRange, "Resultset is empty or column index is out of bounds."));
        }
        let row = &self.rows[self.row_index as usize];
        match row.get(index as usize) {
            Some(ValueObject::Null) => Ok(String::new()),
            Some(ValueObject::String(s)) => Ok(s.clone()),
            Some(ValueObject::Int(i)) => Ok(i.to_string()),
            Some(ValueObject::Double(d)) => Ok(d.to_string()),
            Some(ValueObject::BigInt(b)) => Ok(format!("BigInt({:?}, {:?})", b.sign, b.true_form)),
            _ => Err(Error::new(OH_Rdb_ErrCode::TypeMismatch, "not a string column")),
        }
    }

    fn get_long(&self, index: i32) -> Result<i64> {
        self.check_open()?;
        self.check_position()?;
        if index < 0 || (index as usize) >= self.col_names.len() {
            return Err(Error::new(OH_Rdb_ErrCode::ColumnOutRange, "Resultset is empty or column index is out of bounds."));
        }
        let row = &self.rows[self.row_index as usize];
        match row.get(index as usize) {
            Some(ValueObject::Int(i)) => Ok(*i),
            Some(ValueObject::Double(d)) => Ok(*d as i64),
            Some(ValueObject::Null) => Ok(0),
            _ => Err(Error::new(OH_Rdb_ErrCode::TypeMismatch, "not an integer column")),
        }
    }

    fn get_double(&self, index: i32) -> Result<f64> {
        self.check_open()?;
        self.check_position()?;
        if index < 0 || (index as usize) >= self.col_names.len() {
            return Err(Error::new(OH_Rdb_ErrCode::ColumnOutRange, "Resultset is empty or column index is out of bounds."));
        }
        let row = &self.rows[self.row_index as usize];
        match row.get(index as usize) {
            Some(ValueObject::Double(d)) => Ok(*d),
            Some(ValueObject::Int(i)) => Ok(*i as f64),
            Some(ValueObject::Null) => Ok(0.0),
            _ => Err(Error::new(OH_Rdb_ErrCode::TypeMismatch, "not a double column")),
        }
    }

    fn get_blob(&self, index: i32) -> Result<Vec<u8>> {
        self.check_open()?;
        self.check_position()?;
        if index < 0 || (index as usize) >= self.col_names.len() {
            return Err(Error::new(OH_Rdb_ErrCode::ColumnOutRange, "Resultset is empty or column index is out of bounds."));
        }
        let row = &self.rows[self.row_index as usize];
        match row.get(index as usize) {
            Some(ValueObject::Blob(b)) => Ok(b.clone()),
            Some(ValueObject::Null) => Ok(vec![]),
            _ => Err(Error::new(OH_Rdb_ErrCode::TypeMismatch, "not a blob column")),
        }
    }

    fn close(&mut self) -> Result<()> {
        self.closed = true;
        Ok(())
    }

    fn get_rows(&mut self, start_row: i32, max_count: u32) -> Result<Vec<HashMap<String, ValueObject>>> {
        self.check_open()?;
        if start_row < 0 {
            return Err(Error::param_error("start_row cannot be negative"));
        }
        let start = start_row as usize;
        if start >= self.rows.len() {
            return Ok(Vec::new());
        }
        let max = max_count as usize;
        let end = std::cmp::min(start + max, self.rows.len());
        let mut result = Vec::with_capacity(end - start);
        for i in start..end {
            let row = &self.rows[i];
            let mut map = HashMap::new();
            for (j, val) in row.iter().enumerate() {
                if j < self.col_names.len() {
                    map.insert(self.col_names[j].clone(), val.clone());
                }
            }
            result.push(map);
        }
        Ok(result)
    }

    fn get_asset(&self, index: i32) -> Result<Option<crate::Asset>> {
        self.check_open()?;
        self.check_position()?;
        if index < 0 || (index as usize) >= self.col_names.len() {
            return Err(Error::new(OH_Rdb_ErrCode::ColumnOutRange, "Resultset is empty or column index is out of bounds."));
        }
        let row = &self.rows[self.row_index as usize];
        match row.get(index as usize) {
            Some(ValueObject::Blob(data)) => {
                deserialize_asset(data).map(|asset| Some(asset))
            }
            Some(ValueObject::Null) => Ok(None),
            _ => Err(Error::new(OH_Rdb_ErrCode::TypeMismatch, "not an asset column")),
        }
    }

    fn get_int(&self, index: i32) -> Result<i32> {
        // Reuses get_long for bounds/closed checks and type coercion.
        Ok(self.get_long(index)? as i32)
    }
}

// Removed inherent get_int (previously in impl MockResultSet); now in trait impl above.

pub fn serialize_asset(asset: &crate::Asset) -> Vec<u8> {
    use crate::Asset;
    use crate::AssetStatus;
    let mut buf = Vec::new();
    fn write_str(buf: &mut Vec<u8>, s: &str) {
        let len = s.len() as u32;
        buf.extend_from_slice(&len.to_le_bytes());
        buf.extend_from_slice(s.as_bytes());
    }
    write_str(&mut buf, &asset.name);
    write_str(&mut buf, &asset.uri);
    write_str(&mut buf, &asset.path);
    write_str(&mut buf, &asset.create_time.to_string());
    write_str(&mut buf, &asset.modify_time.to_string());
    write_str(&mut buf, &asset.size.to_string());
    let status_str = match asset.status {
        AssetStatus::StatusInsert => "StatusInsert",
        AssetStatus::StatusDelete => "StatusDelete",
    };
    write_str(&mut buf, status_str);
    buf
}

pub fn deserialize_asset(data: &[u8]) -> Result<crate::Asset> {
    use crate::Asset;
    use crate::AssetStatus;
    let mut offset = 0;
    fn read_str(data: &[u8], offset: &mut usize) -> Result<String> {
        use crate::error::{Error, OH_Rdb_ErrCode};
        if *offset + 4 > data.len() {
            return Err(Error::new(OH_Rdb_ErrCode::TypeMismatch, "insufficient data for asset string length"));
        }
        let len = u32::from_le_bytes([data[*offset], data[*offset+1], data[*offset+2], data[*offset+3]]) as usize;
        *offset += 4;
        if *offset + len > data.len() {
            return Err(Error::new(OH_Rdb_ErrCode::TypeMismatch, "insufficient data for asset string content"));
        }
        let s = std::str::from_utf8(&data[*offset..*offset+len])
            .map_err(|_| Error::new(OH_Rdb_ErrCode::TypeMismatch, "invalid UTF8 in asset data"))?;
        *offset += len;
        Ok(s.to_string())
    }
    let name = read_str(data, &mut offset)?;
    let uri = read_str(data, &mut offset)?;
    let path = read_str(data, &mut offset)?;
    let create_time_str = read_str(data, &mut offset)?;
    let modify_time_str = read_str(data, &mut offset)?;
    let size_str = read_str(data, &mut offset)?;
    let status_str = read_str(data, &mut offset)?;
    let create_time = create_time_str.parse::<i64>()
        .map_err(|_| Error::new(OH_Rdb_ErrCode::TypeMismatch, "invalid asset create_time"))?;
    let modify_time = modify_time_str.parse::<i64>()
        .map_err(|_| Error::new(OH_Rdb_ErrCode::TypeMismatch, "invalid asset modify_time"))?;
    let size = size_str.parse::<u64>()
        .map_err(|_| Error::new(OH_Rdb_ErrCode::TypeMismatch, "invalid asset size"))?;
    let status = match status_str.as_str() {
        "StatusInsert" => AssetStatus::StatusInsert,
        "StatusDelete" => AssetStatus::StatusDelete,
        _ => return Err(Error::new(OH_Rdb_ErrCode::TypeMismatch, "invalid asset status")),
    };
    Ok(Asset { name, uri, path, create_time, modify_time, size, status })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ResultSet;

    #[test]
    fn test_get_column_type_by_name_known() {
        let rs = MockResultSet::new(
            vec![vec![ValueObject::Int(1)]],
            vec!["col1".to_string()],
            vec![ColumnType::Int],
        );
        let typ = rs.get_column_type_by_name("col1").unwrap();
        assert_eq!(typ, ColumnType::Int);
    }

    #[test]
    fn test_get_column_type_by_name_unknown() {
        let rs = MockResultSet::empty();
        let result = rs.get_column_type_by_name("missing");
        assert!(result.is_err());
    }

    #[test]
    fn test_get_rows_batch() {
        let mut rs = MockResultSet::new(
            vec![
                vec![ValueObject::String("a".into())],
                vec![ValueObject::String("b".into())],
                vec![ValueObject::String("c".into())],
                vec![ValueObject::String("d".into())],
                vec![ValueObject::String("e".into())],
            ],
            vec!["col".to_string()],
            vec![ColumnType::String],
        );
        let rows = rs.get_rows(0, 2).unwrap();
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].get("col").unwrap(), &ValueObject::String("a".into()));
        assert_eq!(rows[1].get("col").unwrap(), &ValueObject::String("b".into()));
        assert_eq!(rs.get_row_index(), -1);
    }

    #[test]
    fn test_get_rows_start_beyond_last() {
        let mut rs = MockResultSet::new(
            vec![
                vec![ValueObject::String("x".into())],
            ],
            vec!["col".to_string()],
            vec![ColumnType::String],
        );
        let rows = rs.get_rows(10, 5).unwrap();
        assert!(rows.is_empty());
    }

    #[test]
    fn test_get_asset_null() {
        let mut rs = MockResultSet::new(
            vec![vec![ValueObject::Null]],
            vec!["asset_col".to_string()],
            vec![ColumnType::Blob],
        );
        rs.go_to_first_row().unwrap();
        let asset = rs.get_asset(0).unwrap();
        assert!(asset.is_none());
    }

    #[test]
    fn test_get_asset_non_blob_error() {
        let mut rs = MockResultSet::new(
            vec![vec![ValueObject::String("not_asset".into())]],
            vec!["asset_col".to_string()],
            vec![ColumnType::String],
        );
        rs.go_to_first_row().unwrap();
        let result = rs.get_asset(0);
        assert!(result.is_err());
    }
}
