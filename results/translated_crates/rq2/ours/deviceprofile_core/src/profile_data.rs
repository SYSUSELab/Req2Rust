pub use crate::*;

// 批量管理设备画像、产品信息和图标信息，提供 upsert 语义、过滤查询和 RDB 操作。

use crate::ProfileError;
use crate::DeviceProfile;
use crate::ProductInfo;
use crate::DeviceIconInfo;
use crate::IRdbAdapter;
use crate::rdb_mock::InMemoryRdb;
use crate::PermissionManager;
use crate::multi_user::MultiUserManager;
use std::sync::Arc;
use std::sync::Mutex;
use std::collections::HashMap;


// unit_id: unit.rust.profile.data.profile_data_manager
// description: 持有 RDB 适配器共享引用及初始化标志的画像数据管理器。
// BEGIN GENERATED BODY unit.rust.profile.data.profile_data_manager
pub struct ProfileDataManager {
    rdb: std::sync::Mutex<Option<std::sync::Arc<dyn crate::IRdbAdapter>>>,
    initialized: std::sync::atomic::AtomicBool,
}
// END GENERATED BODY unit.rust.profile.data.profile_data_manager

// unit_id: unit.rust.profile.data.instance
// description: 返回 ProfileDataManager 的全局单例（Mutex 保护）。
// BEGIN GENERATED BODY unit.rust.profile.data.instance
impl ProfileDataManager {
    pub fn instance() -> &'static Self {
        static INSTANCE: std::sync::OnceLock<ProfileDataManager> = std::sync::OnceLock::new();
        INSTANCE.get_or_init(|| Self::new())
    }
    pub fn new() -> Self {
        ProfileDataManager {
            rdb: std::sync::Mutex::new(None),
            initialized: std::sync::atomic::AtomicBool::new(false),
        }
    }
}
// END GENERATED BODY unit.rust.profile.data.instance

// unit_id: unit.rust.profile.data.init
// description: 初始化 ProfileDataManager，依次创建 RDB 适配器并执行三个 DAO 的建表建索引；任一步失败立即返回错误。提供幂等性质，重复调用无害。
// calls: unit.rust.profile.data.instance
// requirements_refs: requirements://core/files/src_profiledatamanager_profile_data_manager_cpp, requirements://core/files/include_profiledatamanager_profile_data_manager_h
// BEGIN GENERATED BODY unit.rust.profile.data.init
impl ProfileDataManager {
    pub fn init(&self) -> Result<(), ProfileError> {
        if self.initialized.load(std::sync::atomic::Ordering::Acquire) {
            return Ok(());
        }
        let mut db = InMemoryRdb::new();
        db.init()?;
        // Create tables with exact SQL from dp_services_constants.cpp
        let _ = db.create_table(
            r#"CREATE TABLE IF NOT EXISTS device_profile (
    id                 INTEGER PRIMARY KEY AUTOINCREMENT,
    deviceId           TEXT    NOT NULL,
    userId             INTEGER,
    accountId          TEXT,
    productId          TEXT,
    subProductId       TEXT,
    model              TEXT,
    devType            TEXT,
    deviceName         TEXT,
    manu               TEXT,
    sn                 TEXT,
    hiv                TEXT,
    mac                TEXT,
    bleMac             TEXT,
    brMac              TEXT,
    sleMac             TEXT,
    fwv                TEXT,
    hwv                TEXT,
    swv                TEXT,
    protType           INTEGER,
    setupType          INTEGER,
    wiseUserId         TEXT,
    wiseDeviceId       TEXT,
    registerTime       TEXT,
    modifyTime         TEXT,
    shareTime          TEXT,
    internalModel      TEXT,
    productName        TEXT
);"#,
        );
        let _ = db.create_index("CREATE UNIQUE INDEX IF NOT EXISTS unique_device_profile  ON device_profile (deviceId, userId)");
        let _ = db.create_index("CREATE INDEX IF NOT EXISTS index_wiseDeviceId  ON device_profile (wiseDeviceId)");

        let _ = db.create_table(
            r#"CREATE TABLE IF NOT EXISTS product_info (
    productId          TEXT PRIMARY KEY,
    model               TEXT,
    productName         TEXT,
    productShortName    TEXT,
    imageVersion        TEXT
);"#,
        );

        let _ = db.create_table(
            r#"CREATE TABLE IF NOT EXISTS device_icon_info (
    id           INTEGER PRIMARY KEY AUTOINCREMENT,
    productId     TEXT,
    subProductId  TEXT,
    imageType     TEXT,
    specName      TEXT,
    version       TEXT,
    url           TEXT,
    icon          blob,
    internalModel    TEXT
);"#,
        );
        let _ = db.create_index("CREATE UNIQUE INDEX if not exists unique_device_icon_info ON device_icon_info (productId, subProductId, imageType, specName);");

        let mut guard = self.rdb.lock().map_err(|_| ProfileError::InternalError)?;
        *guard = Some(std::sync::Arc::new(db));
        self.initialized.store(true, std::sync::atomic::Ordering::Release);
        Ok(())
    }
}
// END GENERATED BODY unit.rust.profile.data.init

fn device_profile_to_rdb_values(profile: &DeviceProfile, user_id: i32) -> HashMap<String, String> {
    let mut values = HashMap::new();
    values.insert("deviceId".to_string(), profile.device_id.clone());
    values.insert("userId".to_string(), user_id.to_string());
    values.insert("deviceName".to_string(), profile.device_name.clone());
    values.insert("devType".to_string(), profile.device_type.clone());
    values.insert("accountId".to_string(), profile.account_id.clone());
    values.insert("productId".to_string(), String::new());
    values.insert("subProductId".to_string(), String::new());
    values.insert("model".to_string(), String::new());
    values.insert("manu".to_string(), String::new());
    values.insert("sn".to_string(), String::new());
    values.insert("hiv".to_string(), String::new());
    values.insert("mac".to_string(), String::new());
    values.insert("bleMac".to_string(), String::new());
    values.insert("brMac".to_string(), String::new());
    values.insert("sleMac".to_string(), String::new());
    values.insert("fwv".to_string(), String::new());
    values.insert("hwv".to_string(), String::new());
    values.insert("swv".to_string(), String::new());
    values.insert("protType".to_string(), "0".to_string());
    values.insert("setupType".to_string(), profile.setup_type.to_string());
    values.insert("wiseUserId".to_string(), profile.wise_user_id.clone());
    values.insert("wiseDeviceId".to_string(), profile.wise_device_id.clone());
    values.insert("registerTime".to_string(), profile.register_time.clone());
    values.insert("modifyTime".to_string(), profile.modify_time.clone());
    values.insert("shareTime".to_string(), profile.share_time.clone());
    values.insert("internalModel".to_string(), String::new());
    values.insert("productName".to_string(), String::new());
    values
}

// unit_id: unit.rust.profile.data.put_device_profile_batch
// description: 批量 upsert 设备画像：验证 deviceId 有效性，替换默认用户 ID，查询存在则更新否则插入。遇到第一个不可恢复错误立即返回。
// calls: unit.rust.profile.data.instance
// requirements_refs: requirements://core/files/src_profiledatamanager_device_profile_dao_cpp, requirements://core/files/src_profiledatamanager_profile_data_manager_cpp
// BEGIN GENERATED BODY unit.rust.profile.data.put_device_profile_batch
pub fn put_device_profile_batch(profiles: &[DeviceProfile]) -> Result<(), ProfileError> {

    if profiles.is_empty() {
        return Err(ProfileError::InvalidParams);
    }
    let mgr = ProfileDataManager::instance();
    let guard = mgr.rdb.lock().map_err(|_| ProfileError::InternalError)?;
    let adapter = guard.as_ref().ok_or(ProfileError::RdbInitFail)?.clone();
    drop(guard);
    let mut ret: i32 = -1;
    for profile in profiles {
        let put_result = (|| -> Result<(), ProfileError> {
            let device_id = &profile.device_id;
            if filter_invalid_symbol(device_id) {
                return Err(ProfileError::InvalidParams);
            }
            let user_id = if profile.user_id == crate::DEFAULT_USER_ID {
                crate::multi_user::MultiUserManager::instance().get_current_foreground_user_id()
            } else {
                profile.user_id
            };
            let sql = "SELECT * FROM device_profile WHERE deviceId = ? AND userId = ?";
            let args = vec![device_id.clone(), user_id.to_string()];
            match adapter.query(sql, &args) {
                Ok(rows) => {
                    if rows.is_empty() {
                        adapter.insert("device_profile", &device_profile_to_rdb_values(profile, user_id))?;
                    } else {
                        let row_id = rows[0].get("id").cloned().unwrap_or_default();
                        adapter.update("device_profile", &device_profile_to_rdb_values(profile, user_id), "id = ?", &[row_id])?;
                    }
                },
                Err(e) => {
                    if e == ProfileError::NotFound {
                        adapter.insert("device_profile", &device_profile_to_rdb_values(profile, user_id))?;
                    } else {
                        return Err(e);
                    }
                }
            }
            Ok(())
        })();
        let put_ret = match put_result {
            Ok(()) => 0,
            Err(e) => e.as_i32(),
        };
        if ret != 0 {
            ret = put_ret;
        }
    }
    if ret != 0 {
        Err(ProfileError::from_i32(ret))
    } else {
        Ok(())
    }
}

fn filter_invalid_symbol(device_id: &str) -> bool {
    if device_id.is_empty() {
        return true;
    }
    if device_id.contains(crate::SEPARATOR) && device_id.contains(crate::SLASHES) {
        return false;
    }
    true
}
// Public single put that delegates to put_device_profile_batch
pub fn put_device_profile(profile: &DeviceProfile) -> Result<(), ProfileError> {
    put_device_profile_batch(std::slice::from_ref(profile))
}

// END GENERATED BODY unit.rust.profile.data.put_device_profile_batch

// unit_id: unit.rust.profile.data.delete_device_profile_batch
// description: 批量删除设备画像：根据输入的 userId 和设备 ID 集合查询数据库现有记录，逐条删除。不存在的记录静默忽略。
// calls: unit.rust.profile.data.instance
// requirements_refs: requirements://core/files/src_profiledatamanager_device_profile_dao_cpp
// BEGIN GENERATED BODY unit.rust.profile.data.delete_device_profile_batch
pub fn delete_device_profile_batch(profiles: &[DeviceProfile]) -> Result<(), ProfileError> {

    if profiles.is_empty() {
        return Err(ProfileError::InvalidParams);
    }
    use crate::IRdbAdapter as crate_IRdbAdapter;
    let manager = ProfileDataManager::instance();
    let guard = manager.rdb.lock().map_err(|_| ProfileError::InternalError)?;
    let adapter = guard.as_ref().ok_or(ProfileError::RdbInitFail)?.clone();
    drop(guard);
    let mut user_id = profiles[0].user_id;
    if user_id == crate::DEFAULT_USER_ID {
        user_id = crate::multi_user::MultiUserManager::instance().get_current_foreground_user_id();
    }
    let device_ids: Vec<String> = profiles.iter().map(|p| p.device_id.clone()).collect();
    let in_placeholders = std::iter::repeat("?")
        .take(device_ids.len())
        .collect::<Vec<_>>()
        .join(", ");
    let sql = format!(
        "SELECT id FROM device_profile WHERE userId = ? AND deviceId IN ({})",
        in_placeholders
    );
    let mut args: Vec<String> = Vec::with_capacity(1 + device_ids.len());
    args.push(user_id.to_string());
    args.extend(device_ids);
    let rows = adapter.query(&sql, &args)?;
    let mut last_error = None;
    for row in rows {
        if let Some(id) = row.get("id") {
            if let Err(e) = adapter.delete("device_profile", "id = ?", &[id.clone()]) {
                last_error = Some(e);
            }
        }
    }
    match last_error {
        Some(err) => Err(err),
        None => Ok(()),
    }
}
// END GENERATED BODY unit.rust.profile.data.delete_device_profile_batch

// unit_id: unit.rust.profile.data.get_device_profiles
// description: 按用户 ID 和设备 ID 列表查询设备画像，返回匹配的所有记录。若查询结果为空，返回空 Vec（非错误）。
// calls: unit.rust.profile.data.instance
// requirements_refs: requirements://core/files/src_profiledatamanager_device_profile_dao_cpp
// BEGIN GENERATED BODY unit.rust.profile.data.get_device_profiles
pub fn get_device_profiles(user_id: i32, device_ids: &[String]) -> Result<Vec<DeviceProfile>, ProfileError> {
    if !PermissionManager::instance().is_caller_trust("GetDeviceProfiles") {
        return Err(ProfileError::PermissionDenied);
    }
    let manager = ProfileDataManager::instance();
    manager.get_device_profiles_inner(user_id, device_ids)
}

impl ProfileDataManager {
    fn get_device_profiles_inner(&self, user_id: i32, device_ids: &[String]) -> Result<Vec<DeviceProfile>, ProfileError> {
        if device_ids.is_empty() {
            return Ok(Vec::new());
        }
        let placeholders = device_ids.iter().map(|_| "?").collect::<Vec<&str>>().join(",");
        let sql = format!("SELECT * FROM device_profile WHERE user_id = ? AND device_id IN ({})", placeholders);
        let mut args: Vec<String> = vec![user_id.to_string()];
        args.extend(device_ids.iter().cloned());
        let guard = self.rdb.lock().map_err(|_| ProfileError::InternalError)?;
        let adapter = guard.as_ref().ok_or(ProfileError::RdbInitFail)?;
        let rows = adapter.query(&sql, &args)?;
        let mut profiles = Vec::with_capacity(rows.len());
        for row in rows {
            let profile = crate::utils::ProfileUtils::entries_to_device_profile(&row);
            profiles.push(profile);
        }
        Ok(profiles)
    }
}
// END GENERATED BODY unit.rust.profile.data.get_device_profiles

// unit_id: unit.rust.profile.data.put_product_info_batch
// description: 批量 upsert 产品信息：通过 product_id 查询存在则更新，否则插入。输入为空立即返回 InvalidParams。
// calls: unit.rust.profile.data.instance
// requirements_refs: requirements://core/files/src_profiledatamanager_product_info_dao_cpp
// BEGIN GENERATED BODY unit.rust.profile.data.put_product_info_batch
pub fn put_product_info_batch(products: &[ProductInfo]) -> Result<(), ProfileError> {

    if products.is_empty() {
        return Err(ProfileError::InvalidParams);
    }
    let manager = ProfileDataManager::instance();
    let guard = manager.rdb.lock().map_err(|_| ProfileError::InternalError)?;
    let adapter = guard.clone().ok_or(ProfileError::RdbInitFail)?;
    drop(guard);
    for product in products {
        if product.product_id.is_empty() {
            return Err(ProfileError::InvalidParams);
        }
        let sql = "SELECT productId FROM product_info WHERE productId = ?";
        let args = [product.product_id.clone()];
        let results = match adapter.query(sql, &args) {
            Ok(results) => results,
            Err(ProfileError::NotFound) => Vec::new(),
            Err(e) => return Err(e),
        };
        if results.is_empty() {
            let mut values = std::collections::HashMap::new();
            values.insert("productId".to_string(), product.product_id.clone());
            values.insert("model".to_string(), product.model.clone());
            values.insert("productName".to_string(), product.product_name.clone());
            values.insert("productShortName".to_string(), product.product_short_name.clone());
            values.insert("imageVersion".to_string(), product.image_version.clone());
            adapter.insert("product_info", &values)?;
        } else {
            let mut values = std::collections::HashMap::new();
            values.insert("model".to_string(), product.model.clone());
            values.insert("productName".to_string(), product.product_name.clone());
            values.insert("productShortName".to_string(), product.product_short_name.clone());
            values.insert("imageVersion".to_string(), product.image_version.clone());
            let where_clause = "productId = ?";
            let args = [product.product_id.clone()];
            adapter.update("product_info", &values, &where_clause, &args)?;
        }
    }
    Ok(())
}
// END GENERATED BODY unit.rust.profile.data.put_product_info_batch

// unit_id: unit.rust.profile.data.put_device_icon_info_batch
// description: 批量 upsert 设备图标信息：使用复合键（productId, subProductId, imageType, specName）判断是否存在（忽略 internalModel），存在则更新，否则插入。
// calls: unit.rust.profile.data.instance
// requirements_refs: requirements://core/files/src_profiledatamanager_device_icon_info_dao_cpp
// BEGIN GENERATED BODY unit.rust.profile.data.put_device_icon_info_batch
pub fn put_device_icon_info_batch(icons: &[DeviceIconInfo]) -> Result<(), ProfileError> {

    if icons.is_empty() {
        return Err(ProfileError::InvalidParams);
    }
    let manager = ProfileDataManager::instance();
    let guard = manager.rdb.lock().map_err(|_| ProfileError::InternalError)?;
    let adapter = guard.as_ref().ok_or(ProfileError::RdbInitFail)?.clone();
    drop(guard);

    for icon in icons.iter() {
        let query_sql = "SELECT * FROM device_icon_info WHERE productId = ? AND subProductId = ? AND imageType = ? AND specName = ?";
        let query_args = vec![
            icon.product_id.clone(),
            icon.sub_product_id.clone(),
            icon.image_type.clone(),
            icon.spec_name.clone(),
        ];

        match adapter.query(query_sql, &query_args) {
            Ok(results) if results.is_empty() => {
                let mut values = std::collections::HashMap::new();
                values.insert("productId".to_string(), icon.product_id.clone());
                values.insert("internalModel".to_string(), icon.internal_model.clone());
                values.insert("subProductId".to_string(), icon.sub_product_id.clone());
                values.insert("imageType".to_string(), icon.image_type.clone());
                values.insert("specName".to_string(), icon.spec_name.clone());
                values.insert("version".to_string(), icon.version.clone());
                values.insert("wiseVersion".to_string(), icon.wise_version.clone());
                values.insert("url".to_string(), icon.url.clone());
                if !icon.icon.is_empty() {
                    values.insert("icon".to_string(), icon.icon.clone());
                }
                adapter.insert("device_icon_info", &values)?;
            }
            Ok(results) => {
                let first = &results[0];
                let id_str = first.get("id").ok_or(ProfileError::RdbQueryFail)?;
                let mut values = std::collections::HashMap::new();
                values.insert("productId".to_string(), icon.product_id.clone());
                values.insert("internalModel".to_string(), icon.internal_model.clone());
                values.insert("subProductId".to_string(), icon.sub_product_id.clone());
                values.insert("imageType".to_string(), icon.image_type.clone());
                values.insert("specName".to_string(), icon.spec_name.clone());
                values.insert("version".to_string(), icon.version.clone());
                values.insert("wiseVersion".to_string(), icon.wise_version.clone());
                values.insert("url".to_string(), icon.url.clone());
                if !icon.icon.is_empty() {
                    values.insert("icon".to_string(), icon.icon.clone());
                }
                adapter.update("device_icon_info", &values, "id = ?", &[id_str.clone()])?;
            }
            Err(ProfileError::NotFound) => {
                let mut values = std::collections::HashMap::new();
                values.insert("productId".to_string(), icon.product_id.clone());
                values.insert("internalModel".to_string(), icon.internal_model.clone());
                values.insert("subProductId".to_string(), icon.sub_product_id.clone());
                values.insert("imageType".to_string(), icon.image_type.clone());
                values.insert("specName".to_string(), icon.spec_name.clone());
                values.insert("version".to_string(), icon.version.clone());
                values.insert("wiseVersion".to_string(), icon.wise_version.clone());
                values.insert("url".to_string(), icon.url.clone());
                if !icon.icon.is_empty() {
                    values.insert("icon".to_string(), icon.icon.clone());
                }
                adapter.insert("device_icon_info", &values)?;
            }
            Err(e) => return Err(e),
        }
    }

    Ok(())
}

// END GENERATED BODY unit.rust.profile.data.put_device_icon_info_batch

// unit_id: unit.rust.profile.data.get_device_icon_infos
// description: 按多条件查询设备图标信息。必填 product_ids（至少一个）、image_type、spec_name；可选 sub_product_id、internal_model。结果为空返回空 Vec。
// calls: unit.rust.profile.data.instance
// requirements_refs: requirements://core/files/src_profiledatamanager_device_icon_info_dao_cpp
// BEGIN GENERATED BODY unit.rust.profile.data.get_device_icon_infos
pub fn get_device_icon_infos(product_ids: &[String], sub_product_id: Option<&str>, internal_model: Option<&str>, image_type: &str, spec_name: &str) -> Result<Vec<DeviceIconInfo>, ProfileError> {

    if product_ids.is_empty() || image_type.is_empty() || spec_name.is_empty() {
        return Err(ProfileError::InvalidParams);
    }

    let manager_guard = crate::profile_data::ProfileDataManager::instance().rdb.lock().map_err(|_| ProfileError::InternalError)?;
    let adapter = manager_guard.as_ref().ok_or(ProfileError::RdbInitFail)?.clone();

    let mut sql = String::from("SELECT id, productId, internalModel, subProductId, imageType, specName, version, wiseVersion, url, icon FROM device_icon_info WHERE imageType = ? AND specName = ?");
    let mut args: Vec<String> = vec![image_type.to_string(), spec_name.to_string()];

    let placeholders = product_ids.iter().map(|_| "?").collect::<Vec<_>>().join(",");
    sql.push_str(&format!(" AND productId IN ({})", placeholders));
    args.extend(product_ids.iter().cloned());

    if let Some(sub) = sub_product_id {
        if !sub.is_empty() {
            sql.push_str(" AND subProductId = ?");
            args.push(sub.to_string());
        }
    }
    if let Some(model) = internal_model {
        if !model.is_empty() {
            sql.push_str(" AND internalModel = ?");
            args.push(model.to_string());
        }
    }

    let rows = adapter.query(&sql, &args)?;

    let mut result = Vec::new();
    for row in rows {
        let info = crate::DeviceIconInfo {
            id: row.get("id").cloned().unwrap_or_default(),
            product_id: row.get("productId").cloned().unwrap_or_default(),
            internal_model: row.get("internalModel").cloned().unwrap_or_default(),
            sub_product_id: row.get("subProductId").cloned().unwrap_or_default(),
            image_type: row.get("imageType").cloned().unwrap_or_default(),
            spec_name: row.get("specName").cloned().unwrap_or_default(),
            version: row.get("version").cloned().unwrap_or_default(),
            wise_version: row.get("wiseVersion").cloned().unwrap_or_default(),
            url: row.get("url").cloned().unwrap_or_default(),
            icon: row.get("icon").cloned().unwrap_or_default(),
        };
        result.push(info);
    }

    if result.is_empty() {
        Err(ProfileError::NotFound)
    } else {
        Ok(result)
    }
}
// END GENERATED BODY unit.rust.profile.data.get_device_icon_infos
