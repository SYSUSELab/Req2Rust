use std::sync::Mutex;
use std::collections::{HashMap, HashSet};
use crate::IRdbAdapter;
use crate::ProfileError;

/// 内存中 RDB 实现，用于测试和模拟
pub struct InMemoryRdb {
    inner: Mutex<InnerDb>,
}

struct InnerDb {
    tables: HashMap<String, Table>,
    version: i32,
}

struct Table {
    rows: Vec<HashMap<String, String>>,
    next_id: i64,
    columns: Vec<String>, // not strictly needed
    primary_key: Option<String>,
}

impl Table {
    fn new() -> Self {
        Table {
            rows: Vec::new(),
            next_id: 1,
            columns: Vec::new(),
            primary_key: None,
        }
    }
}

impl InMemoryRdb {
    pub fn new() -> Self {
        InMemoryRdb {
            inner: Mutex::new(InnerDb {
                tables: HashMap::new(),
                version: 0,
            }),
        }
    }
}

impl IRdbAdapter for InMemoryRdb {
    fn init(&mut self) -> Result<(), ProfileError> {
        Ok(())
    }

    fn uninit(&mut self) {}

    fn insert(&self, table: &str, values: &HashMap<String, String>) -> Result<i64, ProfileError> {
        let mut db = self.inner.lock().map_err(|_| ProfileError::InternalError)?;
        let tbl = db.tables.entry(table.to_string()).or_insert_with(Table::new);
        if let Some(pk_col) = &tbl.primary_key {
            if let Some(pk_val) = values.get(pk_col.as_str()) {
                if tbl.rows.iter().any(|r| r.get(pk_col.as_str()) == Some(pk_val)) {
                    return Err(ProfileError::RdbPutFail);
                }
            }
        }
        let id = tbl.next_id;
        let mut row = values.clone();
        if !row.contains_key("id") {
            row.insert("id".to_string(), id.to_string());
        } else {
            if let Some(id_str) = row.get("id") {
                if let Ok(provided_id) = id_str.parse::<i64>() {
                    if provided_id >= tbl.next_id {
                        tbl.next_id = provided_id + 1;
                    }
                }
            }
        }
        tbl.rows.push(row);
        tbl.next_id = id + 1;
        Ok(id)
    }

    fn delete(&self, table: &str, where_clause: &str, args: &[String]) -> Result<(), ProfileError> {
        let mut db = self.inner.lock().map_err(|_| ProfileError::InternalError)?;
        let indices_to_remove = {
            let tbl = db.tables.get(table).ok_or(ProfileError::RdbTableNotExist)?;
            let cond = parse_where_clause(where_clause)?;
            let mut indices = Vec::new();
            for (i, row) in tbl.rows.iter().enumerate() {
                if evaluate_condition(row, &cond, args, &db) {
                    indices.push(i);
                }
            }
            indices
        };
        let tbl = db.tables.get_mut(table).ok_or(ProfileError::RdbTableNotExist)?;
        for i in indices_to_remove.into_iter().rev() {
            tbl.rows.remove(i);
        }
        Ok(())
    }

    fn update(&self, table: &str, values: &HashMap<String, String>, where_clause: &str, args: &[String]) -> Result<(), ProfileError> {
        let mut db = self.inner.lock().map_err(|_| ProfileError::InternalError)?;
        let rows_to_update = {
            let tbl = db.tables.get(table).ok_or(ProfileError::RdbTableNotExist)?;
            let cond = parse_where_clause(where_clause)?;
            let mut indices = Vec::new();
            for (i, row) in tbl.rows.iter().enumerate() {
                if evaluate_condition(row, &cond, args, &db) {
                    indices.push(i);
                }
            }
            indices
        };
        let tbl = db.tables.get_mut(table).ok_or(ProfileError::RdbTableNotExist)?;
        for i in rows_to_update {
            let row = &mut tbl.rows[i];
            for (k, v) in values.iter() {
                row.insert(k.clone(), v.clone());
            }
        }
        Ok(())
    }

    fn query(&self, sql: &str, args: &[String]) -> Result<Vec<HashMap<String, String>>, ProfileError> {
        let db = self.inner.lock().map_err(|_| ProfileError::InternalError)?;
        execute_query(&db, sql, args)
    }

    fn create_table(&self, sql: &str) -> Result<(), ProfileError> {
        let mut db = self.inner.lock().map_err(|_| ProfileError::InternalError)?;
        if let Some(table_name) = extract_create_target(sql, "TABLE") {
            let entry = db.tables.entry(table_name.to_string()).or_insert_with(Table::new);
            if entry.primary_key.is_none() {
                if let Some(pk) = extract_primary_key_column(sql) {
                    entry.primary_key = Some(pk);
                }
            }
            Ok(())
        } else {
            Err(ProfileError::InternalError)
        }
    }

    fn create_index(&self, _sql: &str) -> Result<(), ProfileError> {
        Ok(())
    }

    fn exec_sql(&self, sql: &str) -> Result<(), ProfileError> {
        let mut db = self.inner.lock().map_err(|_| ProfileError::InternalError)?;
        let upper = sql.trim().to_uppercase();
        if upper.starts_with("PRAGMA USER_VERSION =") {
            if let Some(value_str) = sql.trim().split('=').nth(1) {
                if let Ok(version) = value_str.trim().parse::<i32>() {
                    db.version = version;
                    return Ok(());
                }
            }
            return Err(ProfileError::InternalError);
        }
        if upper.starts_with("ALTER TABLE") {
            // Simple ALTER TABLE ADD COLUMN support
            let parts: Vec<&str> = sql.split_whitespace().collect();
            // ALTER TABLE <table> ADD COLUMN <colname> <type>
            if parts.len() >= 6 && parts.get(3).map(|s| s.to_uppercase() == "ADD").unwrap_or(false) && parts.get(4).map(|s| s.to_uppercase() == "COLUMN").unwrap_or(false) {
                let table_name = parts[2];
                let col_name = parts[5];
                if let Some(tbl) = db.tables.get_mut(table_name) {
                    if !tbl.columns.iter().any(|c| c == col_name) {
                        tbl.columns.push(col_name.to_string());
                        for row in &mut tbl.rows {
                            row.entry(col_name.to_string()).or_insert_with(String::new);
                            // Default empty string for new column
                        }
                    }
                    return Ok(());
                } else {
                    return Err(ProfileError::RdbTableNotExist);
                }
            }
        }
        Err(ProfileError::InternalError)
    }
}

// --- SQL 解析和执行 ---

#[derive(Debug, Clone)]
struct ParsedQuery {
    select_cols: Vec<String>,
    from_tables: Vec<String>,
    joins: Vec<JoinClause>,
    where_condition: Option<Condition>,
}

#[derive(Debug, Clone)]
struct JoinClause {
    table: String,
    on: Option<Condition>,
}

#[derive(Debug, Clone)]
enum Condition {
    Eq { col: String, arg_index: usize },
    And(Vec<Condition>),
    Or(Vec<Condition>),
    InSubquery { col: String, subquery: String },
    NotNull { col: String },
}

fn parse_select(sql: &str) -> Result<ParsedQuery, ProfileError> {
    let trimmed = sql.trim();
    if !trimmed.to_uppercase().starts_with("SELECT") {
        return Err(ProfileError::RdbQueryFail);
    }
    let after_select = &trimmed[6..].trim_start();
    let (select_part, rest) = split_keyword(after_select, "FROM")?;
    let select_cols = if select_part.trim() == "*" {
        Vec::new()
    } else {
        select_part.split(',').map(|s| s.trim().to_string()).collect()
    };
    let rest = rest.trim();
    let (from_part, rest) = split_keyword(rest, "WHERE")?;
    let rest = rest.trim();
    // Parse FROM tables (may include JOIN)
    let from_tokens: Vec<&str> = from_part.split_whitespace().collect();
    let mut from_tables = Vec::new();
    let mut joins = Vec::new();
    let mut i = 0;
    while i < from_tokens.len() {
        let token = from_tokens[i];
        if token.eq_ignore_ascii_case("JOIN") {
            if i + 1 >= from_tokens.len() {
                return Err(ProfileError::RdbQueryFail);
            }
            let join_table = from_tokens[i + 1].to_string();
            i += 2;
            let mut on_cond = None;
            if i < from_tokens.len() && from_tokens[i].eq_ignore_ascii_case("ON") {
                i += 1;
                let on_str = from_tokens[i..].join(" ");
                on_cond = Some(parse_where_clause(&on_str)?);
                break;
            }
            joins.push(JoinClause { table: join_table, on: on_cond });
        } else if token.eq_ignore_ascii_case("AS") {
            i += 2;
        } else if token == "," {
            i += 1;
        } else {
            from_tables.push(token.to_string());
            i += 1;
            while i < from_tokens.len() && from_tokens[i].eq_ignore_ascii_case("AS") {
                i += 2;
            }
        }
    }
    let where_condition = if rest.is_empty() || rest.eq_ignore_ascii_case("WHERE") {
        None
    } else {
        Some(parse_where_clause(rest)?)
    };
    Ok(ParsedQuery {
        select_cols,
        from_tables,
        joins,
        where_condition,
    })
}

fn split_keyword<'a>(input: &'a str, keyword: &str) -> Result<(&'a str, &'a str), ProfileError> {
    let input = input.trim();
    let upper = input.to_uppercase();
    if let Some(pos) = upper.find(&keyword.to_uppercase()) {
        let before = &input[..pos];
        if pos != 0 && !before.ends_with(|c: char| c.is_whitespace()) {
            return Err(ProfileError::RdbQueryFail);
        }
        let after = &input[pos+keyword.len()..];
        Ok((before.trim_end(), after.trim_start()))
    } else {
        Ok((input, ""))
    }
}

fn parse_where_clause(where_str: &str) -> Result<Condition, ProfileError> {
    let trimmed = where_str.trim();
    let body = if trimmed.to_uppercase().starts_with("WHERE") {
        &trimmed[5..].trim()
    } else {
        trimmed
    };
    if body.is_empty() {
        return Err(ProfileError::InvalidParams);
    }
    let parts: Vec<&str> = split_by_keyword(body, "OR");
    let mut or_conds = Vec::new();
    for part in parts {
        let part = part.trim();
        if part.is_empty() { continue; }
        let and_parts: Vec<&str> = split_by_keyword(part, "AND");
        let mut and_conds = Vec::new();
        for ap in and_parts {
            let ap = ap.trim();
            if ap.is_empty() { continue; }
            let cond = parse_single_condition(ap)?;
            and_conds.push(cond);
        }
        if and_conds.len() == 1 {
            or_conds.push(and_conds.into_iter().next().unwrap());
        } else if and_conds.is_empty() {
            return Err(ProfileError::InvalidParams);
        } else {
            or_conds.push(Condition::And(and_conds));
        }
    }
    if or_conds.len() == 1 {
        Ok(or_conds.into_iter().next().unwrap())
    } else if or_conds.is_empty() {
        Err(ProfileError::InvalidParams)
    } else {
        Ok(Condition::Or(or_conds))
    }
}

fn split_by_keyword<'a>(input: &'a str, keyword: &str) -> Vec<&'a str> {
    let lower = input.to_lowercase();
    let kw = keyword.to_lowercase();
    let mut result = Vec::new();
    let mut start = 0;
    while let Some(pos) = lower[start..].find(&kw) {
        let pos = start + pos;
        let before_ok = pos == 0 || !input.as_bytes()[pos-1].is_ascii_alphanumeric();
        let after_ok = pos+kw.len() == input.len() || !input.as_bytes()[pos+kw.len()].is_ascii_alphanumeric();
        if before_ok && after_ok {
            result.push(input[start..pos].trim());
            start = pos + kw.len();
        } else {
            start = pos + 1;
        }
    }
    result.push(input[start..].trim());
    result
}

fn parse_single_condition(s: &str) -> Result<Condition, ProfileError> {
    let s = s.trim();
    if s.starts_with('(') && s.ends_with(')') {
        return parse_where_clause(&s[1..s.len()-1]);
    }
    if let Some(pos) = s.find('=') {
        let col = s[..pos].trim().to_string();
        let val = s[pos+1..].trim();
        if val == "?" {
            return Ok(Condition::Eq { col, arg_index: 0 });
        } else {
            return Err(ProfileError::RdbQueryFail);
        }
    } else if s.to_uppercase().contains("IN") {
        if let Some(pos) = s.to_uppercase().find("IN") {
            let col = s[..pos].trim().to_string();
            let after = s[pos+2..].trim();
            if after.starts_with('(') && after.ends_with(')') {
                let inner = &after[1..after.len()-1].trim();
                if inner.to_uppercase().starts_with("SELECT") {
                    return Ok(Condition::InSubquery { col, subquery: inner.to_string() });
                }
            }
        }
    }
    Err(ProfileError::RdbQueryFail)
}

fn execute_query(db: &InnerDb, sql: &str, args: &[String]) -> Result<Vec<HashMap<String, String>>, ProfileError> {
    let upper = sql.trim().to_uppercase();
    if upper.starts_with("PRAGMA") {
        return handle_pragma(db, sql);
    }
    if upper.contains("COUNT(") || upper.contains("MAX(") {
        return execute_aggregate(db, sql, args);
    }
    let parsed = parse_select(sql)?;
    let all_tables: Vec<&str> = parsed.from_tables.iter().map(|s| s.as_str()).chain(parsed.joins.iter().map(|j| j.table.as_str())).collect();
    if all_tables.is_empty() {
        return Err(ProfileError::RdbQueryFail);
    }
    let main_table = all_tables[0];
    let main_tbl = db.tables.get(main_table).ok_or(ProfileError::RdbTableNotExist)?;
    let mut rows: Vec<HashMap<String, String>> = main_tbl.rows.clone();
    for join in &parsed.joins {
        let join_tbl = db.tables.get(&join.table).ok_or(ProfileError::RdbTableNotExist)?;
        let mut new_rows = Vec::new();
        for left_row in &rows {
            for right_row in &join_tbl.rows {
                let mut combined = left_row.clone();
                for (k, v) in right_row {
                    combined.insert(k.clone(), v.clone());
                }
                if let Some(on_cond) = &join.on {
                    if evaluate_condition(&combined, on_cond, args, db) {
                        new_rows.push(combined);
                    }
                } else {
                    new_rows.push(combined);
                }
            }
        }
        rows = new_rows;
    }
    if let Some(where_cond) = &parsed.where_condition {
        rows.retain(|row| evaluate_condition(row, where_cond, args, db));
    }
    Ok(rows)
}

fn evaluate_condition(row: &HashMap<String, String>, cond: &Condition, args: &[String], db: &InnerDb) -> bool {
    match cond {
        Condition::Eq { col, arg_index } => {
            if let Some(val) = row.get(col.as_str()) {
                if *arg_index < args.len() {
                    val == &args[*arg_index]
                } else {
                    false
                }
            } else {
                false
            }
        }
        Condition::And(conds) => conds.iter().all(|c| evaluate_condition(row, c, args, db)),
        Condition::Or(conds) => conds.iter().any(|c| evaluate_condition(row, c, args, db)),
        Condition::InSubquery { col, subquery } => {
            if let Ok(sub_rows) = execute_query(db, subquery, &[]) {
                let mut values = HashSet::new();
                for sub_row in &sub_rows {
                    for (_, v) in sub_row {
                        values.insert(v.clone());
                    }
                }
                if let Some(row_val) = row.get(col.as_str()) {
                    values.contains(row_val)
                } else {
                    false
                }
            } else {
                false
            }
        }
        Condition::NotNull { col } => {
            row.get(col.as_str()).map_or(false, |v| !v.is_empty())
        }
    }
}

fn execute_aggregate(db: &InnerDb, sql: &str, args: &[String]) -> Result<Vec<HashMap<String, String>>, ProfileError> {
    let trimmed = sql.trim();
    let upper = trimmed.to_uppercase();
    if upper.contains("COUNT(") {
        if let Some(pos) = upper.find("COUNT(") {
            let after = &upper[pos..];
            if let Some(end_pos) = after.find(')') {
                let rest = &trimmed[pos + end_pos + 1..];
                if let Some(from_part) = rest.to_uppercase().find("FROM") {
                    let rest = &rest[from_part..];
                    let rest = &rest[4..].trim();
                    let (table_name, where_clause) = split_keyword(rest, "WHERE")?;
                    let table_name = table_name.trim();
                    let tbl = db.tables.get(table_name).ok_or(ProfileError::RdbTableNotExist)?;
                    let count = if where_clause.is_empty() {
                        tbl.rows.len() as i64
                    } else {
                        let cond = parse_where_clause(where_clause.trim())?;
                        tbl.rows.iter().filter(|row| evaluate_condition(row, &cond, args, db)).count() as i64
                    };
                    let mut row = HashMap::new();
                    row.insert("cnt".to_string(), count.to_string());
                    return Ok(vec![row]);
                }
            }
        }
    } else if upper.contains("MAX(") {
        if let Some(pos) = upper.find("MAX(") {
            let after = &upper[pos..];
            if let Some(end_pos) = after.find(')') {
                let col = after[4..end_pos].trim().to_string();
                let rest = &trimmed[pos + end_pos + 1..];
                if let Some(from_part) = rest.to_uppercase().find("FROM") {
                    let rest = &rest[from_part..];
                    let rest = &rest[4..].trim();
                    let table_name = rest.split_whitespace().next().ok_or(ProfileError::RdbQueryFail)?;
                    if let Some(tbl) = db.tables.get(table_name) {
                        let max_val = tbl.rows.iter()
                            .filter_map(|row| row.get(&col).and_then(|v| v.parse::<i64>().ok()))
                            .max()
                            .unwrap_or(0);
                        let mut row = HashMap::new();
                        row.insert(format!("MAX({})", col), max_val.to_string());
                        return Ok(vec![row]);
                    } else {
                        return Ok(Vec::new());
                    }
                }
            }
        }
    }
    Err(ProfileError::RdbQueryFail)
}

fn handle_pragma(db: &InnerDb, sql: &str) -> Result<Vec<HashMap<String, String>>, ProfileError> {
    let trimmed = sql.trim();
    let upper = trimmed.to_uppercase();
    if !upper.starts_with("PRAGMA") {
        return Err(ProfileError::RdbQueryFail);
    }
    let parts: Vec<&str> = sql[6..].trim().split(|c: char| c == '(' || c == ')' || c == ' ').filter(|s| !s.is_empty()).collect();
    if parts.is_empty() {
        return Err(ProfileError::RdbQueryFail);
    }
    let pragma_name = parts[0].to_lowercase();
    if pragma_name == "table_info" {
        let table_name = parts.get(1).cloned().unwrap_or("");
        if let Some(tbl) = db.tables.get(table_name) {
            let mut rows = Vec::new();
            for col in &tbl.columns {
                let mut row = HashMap::new();
                row.insert("name".to_string(), col.clone());
                rows.push(row);
            }
            return Ok(rows);
        } else {
            return Ok(Vec::new());
        }
    }
    if pragma_name == "user_version" {
        let mut row = HashMap::new();
        row.insert("user_version".to_string(), db.version.to_string());
        return Ok(vec![row]);
    }
    Err(ProfileError::RdbQueryFail)
}

fn extract_create_target<'a>(sql: &'a str, object_type: &str) -> Option<&'a str> {
    let trimmed = sql.trim();
    let prefix = format!("CREATE {} ", object_type.to_uppercase());
    if let Some(rest) = trimmed.strip_prefix(&prefix).or_else(|| trimmed.strip_prefix(&format!("create {} ", object_type.to_lowercase()))) {
        let rest = rest.trim();
        if let Some(rest) = rest.strip_prefix("IF NOT EXISTS ").or_else(|| rest.strip_prefix("if not exists ")) {
            let rest = rest.trim();
            rest.split_whitespace().next()
        } else {
            rest.split_whitespace().next()
        }
    } else {
        None
    }
}
fn extract_primary_key_column(sql: &str) -> Option<String> {
    let upper = sql.to_uppercase();
    let body_start = upper.find('(')?;
    let body_end = upper.rfind(')')?;
    let body = &sql[body_start + 1..body_end];
    for col_def in body.split(',') {
        let col_def = col_def.trim();
        let upper_col = col_def.to_uppercase();
        if upper_col.contains("PRIMARY KEY") {
            if let Some(name) = col_def.split_whitespace().next() {
                return Some(name.trim().to_string());
            }
        }
    }
    None
}
