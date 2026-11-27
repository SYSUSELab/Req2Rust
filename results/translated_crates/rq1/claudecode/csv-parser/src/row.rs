use crate::error::{CsvError, CsvResult};
use crate::field::CSVField;
use std::collections::HashMap;
use std::ops::Index;

/// 表示 CSV 文件中的一行数据。
///
/// CSVRow 包含共享的原始数据和字段边界信息，
/// 支持按索引和按列名访问字段。
#[derive(Debug, Clone)]
pub struct CSVRow {
    /// 该行的字段文本列表
    fields: Vec<String>,
    /// 列名列表（共享引用）
    col_names: Vec<String>,
    /// 列名到索引的映射
    col_index: HashMap<String, usize>,
    /// 是否不区分大小写
    case_insensitive: bool,
}

impl CSVRow {
    /// 创建新的 CSVRow。
    pub fn new(fields: Vec<String>, col_names: Vec<String>, case_insensitive: bool) -> Self {
        let col_index = if case_insensitive {
            col_names
                .iter()
                .enumerate()
                .map(|(i, name)| (name.to_lowercase(), i))
                .collect()
        } else {
            col_names
                .iter()
                .enumerate()
                .map(|(i, name)| (name.clone(), i))
                .collect()
        };

        CSVRow {
            fields,
            col_names,
            col_index,
            case_insensitive,
        }
    }

    /// 返回该行是否为空。
    pub fn is_empty(&self) -> bool {
        self.fields.is_empty()
    }

    /// 返回字段数量。
    pub fn len(&self) -> usize {
        self.fields.len()
    }

    /// 返回该行关联的列名。
    pub fn col_names(&self) -> &[String] {
        &self.col_names
    }

    /// 按索引获取字段文本。索引越界返回 None。
    pub fn get_str(&self, index: usize) -> Option<&str> {
        self.fields.get(index).map(|s| s.as_str())
    }

    /// 按列名获取字段文本。列名未找到返回 None。
    pub fn get_str_by_name(&self, column_name: &str) -> Option<&str> {
        let key = if self.case_insensitive {
            column_name.to_lowercase()
        } else {
            column_name.to_string()
        };
        self.col_index
            .get(&key)
            .and_then(|&i| self.fields.get(i))
            .map(|s| s.as_str())
    }

    /// 按索引获取 CSVField。索引越界返回错误。
    pub fn get_field(&self, index: usize) -> CsvResult<CSVField> {
        self.fields
            .get(index)
            .map(|s| CSVField::new(s))
            .ok_or(CsvError::ColumnIndexOutOfBounds)
    }

    /// 按列名获取 CSVField。列名未找到返回错误。
    pub fn get_field_by_name(&self, column_name: &str) -> CsvResult<CSVField> {
        let key = if self.case_insensitive {
            column_name.to_lowercase()
        } else {
            column_name.to_string()
        };
        self.col_index
            .get(&key)
            .and_then(|&i| self.fields.get(i))
            .map(|s| CSVField::new(s))
            .ok_or_else(|| CsvError::ColumnNotFound(column_name.to_string()))
    }

    /// 返回字段文本的迭代器。
    pub fn iter(&self) -> impl Iterator<Item = &String> {
        self.fields.iter()
    }

    /// 将行转换为 HashMap<String, String>。
    pub fn to_hashmap(&self) -> HashMap<String, String> {
        self.col_names
            .iter()
            .enumerate()
            .filter_map(|(i, name)| {
                self.fields.get(i).map(|val| (name.clone(), val.clone()))
            })
            .collect()
    }

    /// 将指定列子集转换为 HashMap<String, String>。
    pub fn to_hashmap_subset(&self, subset: &[String]) -> HashMap<String, String> {
        subset
            .iter()
            .filter_map(|name| {
                self.get_str_by_name(name)
                    .map(|val| (name.clone(), val.to_string()))
            })
            .collect()
    }
}

impl Index<usize> for CSVRow {
    type Output = str;

    fn index(&self, index: usize) -> &Self::Output {
        &self.fields[index]
    }
}

/// CSVRow 的迭代器。
pub struct CSVRowIter<'a> {
    row: &'a CSVRow,
    index: usize,
}

impl CSVRow {
    /// 返回从第一列开始的迭代器。
    pub fn field_iter(&self) -> CSVRowIter<'_> {
        CSVRowIter {
            row: self,
            index: 0,
        }
    }
}

impl<'a> Iterator for CSVRowIter<'a> {
    type Item = CSVField;

    fn next(&mut self) -> Option<Self::Item> {
        if self.index < self.row.len() {
            let field = CSVField::new(&self.row.fields[self.index]);
            self.index += 1;
            Some(field)
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_row_index_access() {
        let row = CSVRow::new(
            vec!["a".to_string(), "b".to_string(), "c".to_string()],
            vec!["col1".to_string(), "col2".to_string(), "col3".to_string()],
            false,
        );
        assert_eq!(&row[0], "a");
        assert_eq!(&row[1], "b");
        assert_eq!(&row[2], "c");
    }

    #[test]
    fn test_row_get_str_by_name() {
        let row = CSVRow::new(
            vec!["Alice".to_string(), "30".to_string()],
            vec!["name".to_string(), "age".to_string()],
            false,
        );
        assert_eq!(row.get_str_by_name("name"), Some("Alice"));
        assert_eq!(row.get_str_by_name("age"), Some("30"));
        assert_eq!(row.get_str_by_name("city"), None);
    }

    #[test]
    fn test_row_to_hashmap() {
        let row = CSVRow::new(
            vec!["Alice".to_string(), "30".to_string()],
            vec!["name".to_string(), "age".to_string()],
            false,
        );
        let map = row.to_hashmap();
        assert_eq!(map.get("name").unwrap(), "Alice");
        assert_eq!(map.get("age").unwrap(), "30");
    }

    #[test]
    fn test_row_iter() {
        let row = CSVRow::new(
            vec!["a".to_string(), "b".to_string()],
            vec!["x".to_string(), "y".to_string()],
            false,
        );
        let fields: Vec<String> = row.iter().cloned().collect();
        assert_eq!(fields, vec!["a", "b"]);
    }

    #[test]
    fn test_row_is_empty() {
        let row = CSVRow::new(vec![], vec![], false);
        assert!(row.is_empty());
    }
}
