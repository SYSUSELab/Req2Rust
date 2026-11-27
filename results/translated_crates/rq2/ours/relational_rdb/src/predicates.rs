pub use crate::*;

// 构建查询谓词对象，支持链式调用和 SQL 生成。

pub use crate::ValueObject;
pub use crate::types::*;
pub use crate::error::*;


// unit_id: unit.rust.predicates.join_type_enum
// description: 定义 JOIN 类型枚举，支持 Inner、Left、Cross 三种连接方式。
// BEGIN GENERATED BODY unit.rust.predicates.join_type_enum
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JoinType {
    Inner,
    Left,
    Cross,
}
// END GENERATED BODY unit.rust.predicates.join_type_enum

// unit_id: unit.rust.predicates.join_clause_struct
// description: 定义 JOIN 子句结构体，包含表名、JOIN 类型和 ON 条件列表。
// BEGIN GENERATED BODY unit.rust.predicates.join_clause_struct
#[derive(Debug, Clone)]
pub struct JoinClause {
    pub table: String,
    pub join_type: JoinType,
    pub on_clauses: Vec<String>,
}
// END GENERATED BODY unit.rust.predicates.join_clause_struct

// unit_id: unit.rust.predicates.predicates_struct
// description: 定义谓词构建器结构体，包含表名、WHERE 子句、绑定参数、ORDER BY、LIMIT/OFFSET、DISTINCT、GROUP BY、连接等状态字段。所有字段与 canonical shared model 一致。
// BEGIN GENERATED BODY unit.rust.predicates.predicates_struct
#[derive(Debug, Clone)]
pub struct Predicates {
    pub table: String,
    pub where_clause: String,
    pub bind_args: Vec<crate::ValueObject>,
    pub order_by: String,
    pub limit_val: i32,
    pub offset_val: i32,
    pub distinct: bool,
    pub group_by: Vec<String>,
    pub index_name: String,
    pub is_need_and: bool,
    pub is_sorted: bool,
    pub is_or: bool,
    pub joins: Vec<crate::predicates::JoinClause>,
    pub devices: Vec<String>,
}

impl Predicates {
    pub fn get_table_name(&self) -> &str {
        &self.table
    }

    pub fn get_where_clause(&self) -> &str {
        &self.where_clause
    }

    pub fn is_empty(&self) -> bool {
        self.where_clause.is_empty()
            && self.group_by.is_empty()
            && !self.distinct
            && self.limit_val == i32::MIN
            && self.offset_val == i32::MIN
            && !self.is_sorted
            && self.joins.is_empty()
            && self.devices.is_empty()
    }
}
// END GENERATED BODY unit.rust.predicates.predicates_struct

// unit_id: unit.rust.predicates.builder
// description: 实现 Predicates 的构造和链式 builder 方法，管理内部状态并生成 WHERE 子句、ORDER BY、LIMIT/OFFSET、JOIN、分组、设备过滤等片段。覆盖参数校验、连接词管理、括号包裹和状态重置。对应 Stage-A unit_outline unit.predicates.builder。
// requirements_refs: requirements://relational_store/files/interfaces_inner_api_rdb_include_abs_predicates_h, requirements://relational_store/files/interfaces_inner_api_rdb_include_abs_rdb_predicates_h
// BEGIN GENERATED BODY unit.rust.predicates.builder
impl Predicates {
    pub fn new(table: &str) -> Self {
        Self {
            table: table.to_string(),
            where_clause: String::new(),
            bind_args: Vec::new(),
            order_by: String::new(),
            limit_val: i32::MIN,
            offset_val: i32::MIN,
            distinct: false,
            group_by: Vec::new(),
            index_name: String::new(),
            is_need_and: false,
            is_sorted: false,
            joins: Vec::new(),
            devices: Vec::new(),
            is_or: false,
        }
    }

    pub fn equal_to(&mut self, field: &str, value: crate::types::ValueObject) -> crate::error::Result<&mut Self> {
        if field.is_empty() {
            return Err(crate::error::Error::param_error("field cannot be empty"));
        }
        if matches!(&value, crate::types::ValueObject::Null) {
            return Err(crate::error::Error::param_error("value cannot be null"));
        }
        if self.is_need_and {
            if self.is_or {
                self.where_clause.push_str(" OR ");
            } else {
                self.where_clause.push_str(" AND ");
            }
        }
        self.where_clause.push_str(&format!("{} = ?", field));
        self.bind_args.push(value);
        self.is_or = false;
        self.is_need_and = true;
        Ok(self)
    }

    pub fn not_equal_to(&mut self, field: &str, value: crate::types::ValueObject) -> crate::error::Result<&mut Self> {
        if field.is_empty() {
            return Err(crate::error::Error::param_error("field cannot be empty"));
        }
        if matches!(&value, crate::types::ValueObject::Null) {
            return Err(crate::error::Error::param_error("value cannot be null"));
        }
        if self.is_need_and {
            if self.is_or {
                self.where_clause.push_str(" OR ");
            } else {
                self.where_clause.push_str(" AND ");
            }
        }
        self.where_clause.push_str(&format!("{} <> ?", field));
        self.bind_args.push(value);
        self.is_or = false;
        self.is_need_and = true;
        Ok(self)
    }

    pub fn greater_than(&mut self, field: &str, value: crate::types::ValueObject) -> crate::error::Result<&mut Self> {
        if field.is_empty() {
            return Err(crate::error::Error::param_error("field cannot be empty"));
        }
        if matches!(&value, crate::types::ValueObject::Null) {
            return Err(crate::error::Error::param_error("value cannot be null"));
        }
        if self.is_need_and {
            if self.is_or {
                self.where_clause.push_str(" OR ");
            } else {
                self.where_clause.push_str(" AND ");
            }
        }
        self.where_clause.push_str(&format!("{} > ?", field));
        self.bind_args.push(value);
        self.is_or = false;
        self.is_need_and = true;
        Ok(self)
    }

    pub fn less_than(&mut self, field: &str, value: crate::types::ValueObject) -> crate::error::Result<&mut Self> {
        if field.is_empty() {
            return Err(crate::error::Error::param_error("field cannot be empty"));
        }
        if matches!(&value, crate::types::ValueObject::Null) {
            return Err(crate::error::Error::param_error("value cannot be null"));
        }
        if self.is_need_and {
            if self.is_or {
                self.where_clause.push_str(" OR ");
            } else {
                self.where_clause.push_str(" AND ");
            }
        }
        self.where_clause.push_str(&format!("{} < ?", field));
        self.bind_args.push(value);
        self.is_or = false;
        self.is_need_and = true;
        Ok(self)
    }

    pub fn greater_than_or_equal_to(&mut self, field: &str, value: crate::types::ValueObject) -> crate::error::Result<&mut Self> {
        if field.is_empty() {
            return Err(crate::error::Error::param_error("field cannot be empty"));
        }
        if matches!(&value, crate::types::ValueObject::Null) {
            return Err(crate::error::Error::param_error("value cannot be null"));
        }
        if self.is_need_and {
            if self.is_or {
                self.where_clause.push_str(" OR ");
            } else {
                self.where_clause.push_str(" AND ");
            }
        }
        self.where_clause.push_str(&format!("{} >= ?", field));
        self.bind_args.push(value);
        self.is_or = false;
        self.is_need_and = true;
        Ok(self)
    }

    pub fn less_than_or_equal_to(&mut self, field: &str, value: crate::types::ValueObject) -> crate::error::Result<&mut Self> {
        if field.is_empty() {
            return Err(crate::error::Error::param_error("field cannot be empty"));
        }
        if matches!(&value, crate::types::ValueObject::Null) {
            return Err(crate::error::Error::param_error("value cannot be null"));
        }
        if self.is_need_and {
            if self.is_or {
                self.where_clause.push_str(" OR ");
            } else {
                self.where_clause.push_str(" AND ");
            }
        }
        self.where_clause.push_str(&format!("{} <= ?", field));
        self.bind_args.push(value);
        self.is_or = false;
        self.is_need_and = true;
        Ok(self)
    }

    pub fn contains(&mut self, field: &str, value: crate::types::ValueObject) -> crate::error::Result<&mut Self> {
        if field.is_empty() {
            return Err(crate::error::Error::param_error("field cannot be empty",
            ));
        }
        if self.is_need_and {
            if self.is_or {
                self.where_clause.push_str(" OR ");
            } else {
                self.where_clause.push_str(" AND ");
            }
        }
        self.where_clause.push_str(&format!("{} LIKE '%' || ? || '%'", field));
        self.bind_args.push(value);
        self.is_or = false;
        self.is_need_and = true;
        Ok(self)
    }

    pub fn not_contains(&mut self, field: &str, value: crate::types::ValueObject) -> crate::error::Result<&mut Self> {
        if field.is_empty() {
            return Err(crate::error::Error::param_error("field cannot be empty",
            ));
        }
        if self.is_need_and {
            if self.is_or {
                self.where_clause.push_str(" OR ");
            } else {
                self.where_clause.push_str(" AND ");
            }
        }
        self.where_clause.push_str(&format!("{} NOT LIKE '%' || ? || '%'", field));
        self.bind_args.push(value);
        self.is_or = false;
        self.is_need_and = true;
        Ok(self)
    }

    pub fn begins_with(&mut self, field: &str, value: crate::types::ValueObject) -> crate::error::Result<&mut Self> {
        if field.is_empty() {
            return Err(crate::error::Error::param_error("field cannot be empty",
            ));
        }
        if self.is_need_and {
            if self.is_or {
                self.where_clause.push_str(" OR ");
            } else {
                self.where_clause.push_str(" AND ");
            }
        }
        self.where_clause.push_str(&format!("{} LIKE ? || '%'", field));
        self.bind_args.push(value);
        self.is_or = false;
        self.is_need_and = true;
        Ok(self)
    }

    pub fn ends_with(&mut self, field: &str, value: crate::types::ValueObject) -> crate::error::Result<&mut Self> {
        if field.is_empty() {
            return Err(crate::error::Error::param_error("field cannot be empty",
            ));
        }
        if self.is_need_and {
            if self.is_or {
                self.where_clause.push_str(" OR ");
            } else {
                self.where_clause.push_str(" AND ");
            }
        }
        self.where_clause.push_str(&format!("{} LIKE '%' || ?", field));
        self.bind_args.push(value);
        self.is_or = false;
        self.is_need_and = true;
        Ok(self)
    }

    pub fn is_null(&mut self, field: &str) -> crate::error::Result<&mut Self> {
        if field.is_empty() {
            return Err(crate::error::Error::param_error("field cannot be empty",
            ));
        }
        if self.is_need_and {
            if self.is_or {
                self.where_clause.push_str(" OR ");
            } else {
                self.where_clause.push_str(" AND ");
            }
        }
        self.where_clause.push_str(&format!("{} IS NULL", field));
        self.is_or = false;
        self.is_need_and = true;
        Ok(self)
    }

    pub fn is_not_null(&mut self, field: &str) -> crate::error::Result<&mut Self> {
        if field.is_empty() {
            return Err(crate::error::Error::param_error("field cannot be empty",
            ));
        }
        if self.is_need_and {
            if self.is_or {
                self.where_clause.push_str(" OR ");
            } else {
                self.where_clause.push_str(" AND ");
            }
        }
        self.where_clause.push_str(&format!("{} IS NOT NULL", field));
        self.is_or = false;
        self.is_need_and = true;
        Ok(self)
    }

    pub fn like(&mut self, field: &str, value: crate::types::ValueObject) -> crate::error::Result<&mut Self> {
        if field.is_empty() {
            return Err(crate::error::Error::param_error("field cannot be empty",
            ));
        }
        if self.is_need_and {
            if self.is_or {
                self.where_clause.push_str(" OR ");
            } else {
                self.where_clause.push_str(" AND ");
            }
        }
        self.where_clause.push_str(&format!("{} LIKE ?", field));
        self.bind_args.push(value);
        self.is_or = false;
        self.is_need_and = true;
        Ok(self)
    }

    pub fn not_like(&mut self, field: &str, value: crate::types::ValueObject) -> crate::error::Result<&mut Self> {
        if field.is_empty() {
            return Err(crate::error::Error::param_error("field cannot be empty",
            ));
        }
        if self.is_need_and {
            if self.is_or {
                self.where_clause.push_str(" OR ");
            } else {
                self.where_clause.push_str(" AND ");
            }
        }
        self.where_clause.push_str(&format!("{} NOT LIKE ?", field));
        self.bind_args.push(value);
        self.is_or = false;
        self.is_need_and = true;
        Ok(self)
    }

    pub fn glob(&mut self, field: &str, value: crate::types::ValueObject) -> crate::error::Result<&mut Self> {
        if field.is_empty() {
            return Err(crate::error::Error::param_error("field cannot be empty",
            ));
        }
        if self.is_need_and {
            if self.is_or {
                self.where_clause.push_str(" OR ");
            } else {
                self.where_clause.push_str(" AND ");
            }
        }
        self.where_clause.push_str(&format!("{} GLOB ?", field));
        self.bind_args.push(value);
        self.is_or = false;
        self.is_need_and = true;
        Ok(self)
    }

    pub fn between(&mut self, field: &str, low: crate::types::ValueObject, high: crate::types::ValueObject) -> crate::error::Result<&mut Self> {
        if field.is_empty() {
            return Err(crate::error::Error::param_error("field cannot be empty"));
        }
        if matches!(&low, crate::types::ValueObject::Null) || matches!(&high, crate::types::ValueObject::Null) {
            return Err(crate::error::Error::param_error("value cannot be null"));
        }
        if self.is_need_and {
            if self.is_or {
                self.where_clause.push_str(" OR ");
            } else {
                self.where_clause.push_str(" AND ");
            }
        }
        self.where_clause.push_str(&format!("{} BETWEEN ? AND ?", field));
        self.bind_args.push(low);
        self.bind_args.push(high);
        self.is_or = false;
        self.is_need_and = true;
        Ok(self)
    }

    pub fn not_between(&mut self, field: &str, low: crate::types::ValueObject, high: crate::types::ValueObject) -> crate::error::Result<&mut Self> {
        if field.is_empty() {
            return Err(crate::error::Error::param_error("field cannot be empty"));
        }
        if matches!(&low, crate::types::ValueObject::Null) || matches!(&high, crate::types::ValueObject::Null) {
            return Err(crate::error::Error::param_error("value cannot be null"));
        }
        if self.is_need_and {
            if self.is_or {
                self.where_clause.push_str(" OR ");
            } else {
                self.where_clause.push_str(" AND ");
            }
        }
        self.where_clause.push_str(&format!("{} NOT BETWEEN ? AND ?", field));
        self.bind_args.push(low);
        self.bind_args.push(high);
        self.is_or = false;
        self.is_need_and = true;
        Ok(self)
    }

    pub fn begin_wrap(&mut self) -> crate::error::Result<&mut Self> {
        if self.is_need_and {
            if self.is_or {
                self.where_clause.push_str(" OR ");
            } else {
                self.where_clause.push_str(" AND ");
            }
        }
        self.where_clause.push_str(" ( ");
        self.is_need_and = false;
        self.is_or = false;
        Ok(self)
    }

    pub fn end_wrap(&mut self) -> &mut Self {
        if self.is_need_and {
            self.where_clause.push_str(" ) ");
        } else {
            eprintln!("[WARN] EndWrap invoked without matching BeginWrap");
        }
        self
    }

    pub fn order_by_asc(&mut self, field: &str) -> crate::error::Result<&mut Self> {
        if field.is_empty() {
            return Err(crate::error::Error::param_error("field cannot be empty",
            ));
        }
        if self.is_sorted {
            self.order_by.push_str(", ");
        }
        self.order_by.push_str(&format!("{} ASC", field));
        self.is_sorted = true;
        Ok(self)
    }

    pub fn order_by_desc(&mut self, field: &str) -> crate::error::Result<&mut Self> {
        if field.is_empty() {
            return Err(crate::error::Error::param_error("field cannot be empty",
            ));
        }
        if self.is_sorted {
            self.order_by.push_str(", ");
        }
        self.order_by.push_str(&format!("{} DESC", field));
        self.is_sorted = true;
        Ok(self)
    }

    pub fn inner_join(&mut self, table: &str) -> &mut Self {
        self.joins.push(JoinClause {
            table: table.to_string(),
            join_type: JoinType::Inner,
            on_clauses: Vec::new(),
        });
        self
    }

    pub fn left_outer_join(&mut self, table: &str) -> &mut Self {
        self.joins.push(JoinClause {
            table: table.to_string(),
            join_type: JoinType::Left,
            on_clauses: Vec::new(),
        });
        self
    }

    pub fn cross_join(&mut self, table: &str) -> &mut Self {
        self.joins.push(JoinClause {
            table: table.to_string(),
            join_type: JoinType::Cross,
            on_clauses: Vec::new(),
        });
        self
    }

    pub fn on(&mut self, clauses: Vec<String>) -> &mut Self {
        if let Some(last) = self.joins.last_mut() {
            last.on_clauses = clauses;
        }
        self
    }

    pub fn in_devices(&mut self, devices: Vec<String>) -> &mut Self {
        self.devices = devices;
        self
    }

    pub fn in_devices_from_str(&mut self, device: &str) -> &mut Self {
        self.devices = vec![device.to_string()];
        self
    }

    pub fn and(&mut self) -> &mut Self {
        self.is_or = false;
        self
    }

    pub fn or(&mut self) -> &mut Self {
        self.is_or = true;
        self
    }

    pub fn limit(&mut self, limit: i32) -> &mut Self {
        self.limit_val = limit;
        self
    }

    pub fn offset(&mut self, offset: i32) -> &mut Self {
        self.offset_val = offset;
        self
    }

    pub fn group_by(&mut self, fields: &[&str]) -> &mut Self {
        if fields.iter().any(|f| f.is_empty()) {
            eprintln!("[WARN] GroupBy: empty field encountered, skipping GroupBy");
            return self;
        }
        for field in fields {
            self.group_by.push(field.to_string());
        }
        self
    }

    pub fn clear(&mut self) -> &mut Self {
        self.distinct = false;
        self.is_need_and = false;
        self.is_sorted = false;
        self.bind_args.clear();
        self.where_clause.clear();
        self.order_by.clear();
        self.group_by.clear();
        self.index_name.clear();
        self.limit_val = i32::MIN;
        self.offset_val = i32::MIN;
        self.joins.clear();
        self.devices.clear();
        self.is_or = false;
        self
    }
}
// END GENERATED BODY unit.rust.predicates.builder

// unit_id: unit.rust.predicates.sql_gen
// description: 实现 SQL 生成方法，根据内部状态构建 SELECT 查询字符串，返回绑定参数列表和 WHERE 子句。对应 Stage-A unit_outline unit.predicates.sql_gen。
// requirements_refs: requirements://relational_store/files/interfaces_inner_api_rdb_include_abs_predicates_h, requirements://relational_store/files/interfaces_inner_api_rdb_include_abs_rdb_predicates_h
// BEGIN GENERATED BODY unit.rust.predicates.sql_gen
impl Predicates {
    pub fn build_query_string(&self, columns: &[&str]) -> String {
        let mut sql = String::from("SELECT ");
        if self.distinct {
            sql.push_str("DISTINCT ");
        }
        if columns.is_empty() {
            sql.push('*');
        } else {
            sql.push_str(&columns.join(", "));
        }
        sql.push_str(" FROM ");
        sql.push_str(&self.table);
        for join in &self.joins {
            match join.join_type {
                JoinType::Left => sql.push_str(" LEFT JOIN "),
                JoinType::Inner => sql.push_str(" INNER JOIN "),
                JoinType::Cross => sql.push_str(" CROSS JOIN "),
            }
            sql.push_str(&join.table);
            if !join.on_clauses.is_empty() {
                sql.push_str(" ON ");
                sql.push_str(&join.on_clauses.join(" AND "));
            }
        }
        if !self.where_clause.is_empty() {
            sql.push_str(" WHERE ");
            sql.push_str(&self.where_clause);
        }
        if !self.group_by.is_empty() {
            sql.push_str(" GROUP BY ");
            sql.push_str(&self.group_by.join(", "));
        }
        if !self.order_by.is_empty() {
            sql.push_str(" ORDER BY ");
            sql.push_str(&self.order_by);
        }
        if self.limit_val != i32::MIN {
            sql.push_str(" LIMIT ");
            sql.push_str(&self.limit_val.to_string());
        }
        if self.offset_val != i32::MIN {
            sql.push_str(" OFFSET ");
            sql.push_str(&self.offset_val.to_string());
        }
        sql
    }

    pub fn get_bind_args(&self) -> &[ValueObject] {
        &self.bind_args
    }
}
