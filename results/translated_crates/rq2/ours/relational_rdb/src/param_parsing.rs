use std::collections::HashMap;
use crate::config::{RdbStoreConfig, SecurityLevel};
use crate::error::{Result, Error, OH_Rdb_ErrCode};
use crate::ValuesBucket;
use std::sync::OnceLock;

/// Parameters extracted from the host application context (JS context).
#[derive(Debug, Clone)]
pub struct ContextParams {
    pub bundle_name: Option<String>,
    pub module_name: Option<String>,
    pub area: u32,
    pub is_stage_mode: bool,
    pub is_system_app: bool,
    pub base_dir: Option<String>,
}

impl Default for ContextParams {
    fn default() -> Self {
        ContextParams {
            bundle_name: None,
            module_name: None,
            area: 0,
            is_stage_mode: true,
            is_system_app: false,
            base_dir: None,
        }
    }
}

pub fn parse_context(js: &HashMap<String, JsValue>) -> Result<ContextParams> {
    let mut params = ContextParams::default();

    if let Some(stage) = get_bool_field(js, "stageMode") {
        params.is_stage_mode = stage;
    }

    if let Some(dir) = get_string_field(js, "databaseDir") {
        params.base_dir = Some(dir);
    }

    if let Some(area) = get_number_field(js, "area") {
        params.area = area;
    }

    if let Some(module_info) = get_object_field(js, "currentHapModuleInfo") {
        params.module_name = get_string_field(module_info, "name");
    }

    if let Some(app_info) = get_object_field(js, "applicationInfo") {
        match get_string_field(app_info, "name") {
            Some(name) => {
                params.bundle_name = Some(name);
            }
            None => {
                return Err(Error::param_error("applicationInfo.name not found"));
            }
        }
        if let Some(system_app) = get_bool_field(app_info, "systemApp") {
            params.is_system_app = system_app;
        }
    }

    Ok(params)
}

fn get_string_field(map: &HashMap<String, JsValue>, key: &str) -> Option<String> {
    match map.get(key) {
        Some(JsValue::String(s)) => Some(s.clone()),
        _ => None,
    }
}

fn get_bool_field(map: &HashMap<String, JsValue>, key: &str) -> Option<bool> {
    match map.get(key) {
        Some(JsValue::Boolean(b)) => Some(*b),
        _ => None,
    }
}

fn get_number_field(map: &HashMap<String, JsValue>, key: &str) -> Option<u32> {
    match map.get(key) {
        Some(JsValue::Number(n)) => {
            if *n >= 0.0 && *n <= u32::MAX as f64 && *n == (*n as u32) as f64 {
                Some(*n as u32)
            } else {
                None
            }
        }
        _ => None,
    }
}

fn get_object_field<'a>(map: &'a HashMap<String, JsValue>, key: &str) -> Option<&'a HashMap<String, JsValue>> {
    match map.get(key) {
        Some(JsValue::Object(inner)) => Some(inner),
        _ => None,
    }
}

pub fn apply_context(config: &mut RdbStoreConfig, context: &ContextParams) -> Result<()> {
    if context.is_stage_mode && !context.is_system_app {
        if context.bundle_name.as_deref().map_or(true, |s| s.is_empty()) {
            return Err(Error::param_error("bundle name is required"));
        }
    }
    config.is_system_app = context.is_system_app;
    config.context = Some(context.clone());
    Ok(())
}

pub fn resolve_database_path(config: &mut RdbStoreConfig, context: &ContextParams) -> Result<()> {
    // validate name: no path separators
    if config.name.contains('/') || config.name.contains('\\') {
        return Err(Error::param_error("database name contains invalid characters"));
    }

    // validate custom_dir: length <= 128, no leading '/'
    if !config.custom_dir.is_empty() {
        if config.custom_dir.len() > 128 {
            return Err(Error::param_error("custom_dir too long"));
        }
        if config.custom_dir.starts_with('/') {
            return Err(Error::param_error("custom_dir cannot start with '/'"));
        }
    }

    // Handle root_dir: if non-empty, validate and build custom path.
    if !config.root_dir.is_empty() {
        // validate starts with '/'
        if !config.root_dir.starts_with('/') {
            return Err(Error::param_error("root_dir must be an absolute path"));
        }
        // Build path: <root_dir>/<custom_dir>/<name>.db (if custom_dir empty, just <root_dir>/<name>.db)
        let mut path = config.root_dir.clone();
        if !path.ends_with('/') {
            path.push('/');
        }
        if !config.custom_dir.is_empty() {
            path.push_str(&config.custom_dir);
            if !path.ends_with('/') {
                path.push('/');
            }
        }
        path.push_str(&config.name);
        path.push_str(".db");
        if path.len() > 1024 {
            return Err(Error::param_error("resolved path too long"));
        }
        config.path = Some(path);
        return Ok(());
    }

    // Handle data_group_id: if non-empty, must be stage mode, and require a provider.
    if !config.data_group_id.is_empty() {
        if !context.is_stage_mode {
            return Err(Error::new(OH_Rdb_ErrCode::NotStageMode, "data group id requires stage mode"));
        }
        // Use global provider
        if let Some(provider) = get_database_dir_provider() {
            match provider.get_system_database_dir(&config.data_group_id) {
                Some(group_dir) => {
                    // Build path: group_dir + (custom_dir/ if present) + name + ".db"
                    let mut path = group_dir;
                    if !path.ends_with('/') {
                        path.push('/');
                    }
                    if !config.custom_dir.is_empty() {
                        path.push_str(&config.custom_dir);
                        if !path.ends_with('/') {
                            path.push('/');
                        }
                    }
                    path.push_str(&config.name);
                    path.push_str(".db");
                    if path.len() > 1024 {
                        return Err(Error::param_error("resolved path too long"));
                    }
                    config.path = Some(path);
                    return Ok(());
                }
                None => return Err(Error::new(OH_Rdb_ErrCode::DataGroupIdInvalid, "data group id invalid")),
            }
        } else {
            return Err(Error::new(OH_Rdb_ErrCode::NotSupported, "database directory provider not registered"));
        }
    }

    // Use base_dir if non-empty; otherwise fall back to a default prefix.
    // Area is not used for path resolution; it remains informational.
    let prefix = if !config.base_dir.is_empty() {
        let mut base = config.base_dir.clone();
        if !base.ends_with('/') {
            base.push('/');
        }
        base
    } else {
        String::from("/data/app/el1/database/")
    };

    // Build path: prefix + (custom_dir/ if present) + name + ".db"
    let mut path = prefix;
    if !config.custom_dir.is_empty() {
        path.push_str(&config.custom_dir);
        if !path.ends_with('/') {
            path.push('/');
        }
    }
    path.push_str(&config.name);
    path.push_str(".db");

    if path.len() > 1024 {
        return Err(Error::param_error("resolved path too long"));
    }

    config.path = Some(path);
    Ok(())
}

pub fn validate_security_level(level: SecurityLevel) -> Result<()> {
    match level {
        SecurityLevel::S1 | SecurityLevel::S2 | SecurityLevel::S3 | SecurityLevel::S4 => Ok(()),
    }
}


pub fn get_real_path(config: &mut RdbStoreConfig) -> Result<()> {
    let ctx = config.context.clone().unwrap_or_default();
    resolve_database_path(config, &ctx)
}

/// A simplified representation of a JavaScript value for parsing purposes.
#[derive(Debug, Clone)]
pub enum JsValue {
    Null,
    Number(f64),
    String(String),
    Boolean(bool),
    Blob(Vec<u8>),
    FloatVector(Vec<f32>),
    /// Used for unsupported types that should be silently skipped (napi_generic_failure).
    Unsupported,
    /// Nested object
    Object(HashMap<String, JsValue>),
    /// JavaScript Map
    Map(Vec<(String, JsValue)>),
}

/// Converts a `JsValue` into a `crate::ValueObject`, or `None` if the value type is unsupported and should be silently skipped.
/// Returns an error for invalid or unexpected types that should abort parsing.
pub fn convert_js_value_to_value_object(val: &JsValue) -> Result<Option<crate::ValueObject>> {
    match val {
        JsValue::Null => Ok(Some(crate::ValueObject::Null)),
        JsValue::Number(n) => {
            if *n == (*n as i64) as f64 && *n >= (i64::MIN as f64) && *n <= (i64::MAX as f64) {
                Ok(Some(crate::ValueObject::Int(*n as i64)))
            } else {
                Ok(Some(crate::ValueObject::Double(*n)))
            }
        }
        JsValue::String(s) => Ok(Some(crate::ValueObject::String(s.clone()))),
        JsValue::Boolean(b) => Ok(Some(crate::ValueObject::Int(if *b { 1 } else { 0 }))),
        JsValue::Blob(data) => Ok(Some(crate::ValueObject::Blob(data.clone()))),
        JsValue::FloatVector(v) => Ok(Some(crate::ValueObject::FloatVector(v.clone()))),
        JsValue::Unsupported => Ok(None),
        _ => {
            // Unknown variants are silently skipped, matching C++ napi_generic_failure behavior.
            Ok(None)
        },
    }
}

pub fn parse_values_bucket_from_js(entries: &[(String, JsValue)]) -> Result<ValuesBucket> {
    let mut bucket = ValuesBucket::new();
    for (key, value) in entries {
        match convert_js_value_to_value_object(value)? {
            Some(v) => bucket.insert(key.clone(), v),
            None => {} // unsupported type, skip
        }
    }
    Ok(bucket)
}

pub fn parse_values_bucket_js(value: &JsValue) -> Result<ValuesBucket> {
    match value {
        JsValue::Object(map) => {
            // C++ accepts empty Object; remove empty check to match C++ behavior
            let entries: Vec<(String, JsValue)> = map.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
            parse_values_bucket_from_js(&entries)
        }
        JsValue::Map(entries) => {
            // C++ accepts empty Map; remove empty check to match C++ behavior
            parse_values_bucket_from_js(entries)
        }
        _ => Err(Error::param_error("ValuesBucket must be an Object or Map")),
    }
}

pub fn system_app_detection(config: &RdbStoreConfig) -> bool {
    config.is_system_app
}

/// Extension point for platform integration: resolves the database directory for a given data group ID.
///
/// Expected behavior in a complete OHOS integration:
/// - The concrete implementation should call the OHOS platform service to obtain the system database
///   directory, analogous to C++ `stageContext->GetSystemDatabaseDir`.
/// - The trait is designed so that platform code can register a provider via
///   `set_database_dir_provider` before any store uses `data_group_id`.
/// - The default implementation returns `None`, which causes an error when `data_group_id` is used;
///   this is intentional until the platform integration layer is connected.
pub trait DatabaseDirProvider: Send + Sync {
    fn get_system_database_dir(&self, data_group_id: &str) -> Option<String>;
}

/// Default implementation returns None; consumers must register a concrete provider if needed.
pub struct DefaultDatabaseDirProvider;
impl DatabaseDirProvider for DefaultDatabaseDirProvider {
    fn get_system_database_dir(&self, _data_group_id: &str) -> Option<String> {
        None
    }
}

/// Global provider registry.
///
/// The platform integration layer must call `set_database_dir_provider` with a concrete
/// implementation that talks to the OHOS platform service (e.g., `stageContext->GetSystemDatabaseDir`)
/// before any store relies on `data_group_id`.
pub static DATABASE_DIR_PROVIDER: OnceLock<Box<dyn DatabaseDirProvider>> = OnceLock::new();

/// Install the platform-specific [`DatabaseDirProvider`].
///
/// Should be called during process initialization by the OHOS platform glue code.
/// If not called, `data_group_id` resolution returns an error.
pub fn set_database_dir_provider(provider: Box<dyn DatabaseDirProvider>) {
    let _ = DATABASE_DIR_PROVIDER.set(provider);
}

/// Retrieve the registered [`DatabaseDirProvider`], if any.
pub fn get_database_dir_provider() -> Option<&'static (dyn DatabaseDirProvider + 'static)> {
    DATABASE_DIR_PROVIDER.get().map(|p| &**p)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::RdbStoreConfig;
    use crate::config::SecurityLevel;

    #[test]
    fn root_dir_overrides_area_path() {
        let mut config = RdbStoreConfig::new("test", SecurityLevel::S1);
        config.set_root_dir("/valid/root");
        let ctx = ContextParams::default();
        resolve_database_path(&mut config, &ctx).unwrap();
        let path = config.path.clone().unwrap();
        assert!(path.starts_with("/valid/root/"));
        assert!(path.ends_with(".db"));
    }

    #[test]
    fn root_dir_with_custom_dir() {
        let mut config = RdbStoreConfig::new("testdb", SecurityLevel::S1);
        config.set_root_dir("/valid/root");
        config.set_custom_dir("subdir");
        let ctx = ContextParams::default();
        resolve_database_path(&mut config, &ctx).unwrap();
        let path = config.path.unwrap();
        assert!(path.starts_with("/valid/root/"));
        assert!(path.contains("subdir"));
        assert!(path.ends_with(".db"));
    }

    #[test]
    fn invalid_root_dir_returns_error() {
        let mut config = RdbStoreConfig::new("test", SecurityLevel::S1);
        config.set_root_dir("relative/path");
        let ctx = ContextParams::default();
        let result = resolve_database_path(&mut config, &ctx);
        assert!(result.is_err());
    }

    #[test]
    fn data_group_id_requires_provider() {
        let mut config = RdbStoreConfig::new("test", SecurityLevel::S1);
        config.set_data_group_id("group1");
        let ctx = ContextParams { is_stage_mode: true, ..Default::default() };
        // No provider registered -> error
        let result = resolve_database_path(&mut config, &ctx);
        assert!(result.is_err());
    }

    struct MockProvider;
    impl DatabaseDirProvider for MockProvider {
        fn get_system_database_dir(&self, _data_group_id: &str) -> Option<String> {
            Some("/data/group_db_dir".to_string())
        }
    }

    #[test]
    fn data_group_id_with_mock_provider() {
        set_database_dir_provider(Box::new(MockProvider));
        let mut config = RdbStoreConfig::new("test", SecurityLevel::S1);
        config.set_data_group_id("group1");
        let ctx = ContextParams { is_stage_mode: true, ..Default::default() };
        resolve_database_path(&mut config, &ctx).unwrap();
        let path = config.path.unwrap();
        assert!(path.starts_with("/data/group_db_dir/"));
        assert!(path.ends_with(".db"));
    }

    #[test]
    fn parse_values_bucket_js_valid() {
        let mut map = HashMap::new();
        map.insert("name".to_string(), JsValue::String("Alice".to_string()));
        map.insert("age".to_string(), JsValue::Number(30.0));
        let value = JsValue::Object(map);
        let bucket = parse_values_bucket_js(&value).unwrap();
        assert!(bucket.contains_key("name"));
        assert!(bucket.contains_key("age"));
    }

    #[test]
    fn parse_values_bucket_js_empty_object_returns_ok() {
        let map = HashMap::new();
        let value = JsValue::Object(map);
        let bucket = parse_values_bucket_js(&value).unwrap();
        assert!(bucket.is_empty());
    }

    #[test]
    fn parse_values_bucket_js_non_object_returns_error() {
        let value = JsValue::String("hello".to_string());
        let result = parse_values_bucket_js(&value);
        assert!(result.is_err());
    }

    #[test]
    fn parse_values_bucket_js_map_valid() {
        let entries = vec![
            ("name".to_string(), JsValue::String("Alice".to_string())),
            ("age".to_string(), JsValue::Number(30.0)),
        ];
        let value = JsValue::Map(entries);
        let bucket = parse_values_bucket_js(&value).unwrap();
        assert!(bucket.contains_key("name"));
        assert!(bucket.contains_key("age"));
    }

    #[test]
    fn parse_values_bucket_js_skips_unsupported_type() {
        // Construct a ValuesBucket with a supported entry and an unsupported variant.
        let mut map = HashMap::new();
        map.insert("name".to_string(), JsValue::String("Bob".to_string()));
        map.insert("unsupported_field".to_string(), JsValue::Unsupported);
        let value = JsValue::Object(map);
        let bucket = parse_values_bucket_js(&value).unwrap();
        assert!(bucket.contains_key("name"));
        assert!(!bucket.contains_key("unsupported_field"));
    }
}
