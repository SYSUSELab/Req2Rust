pub use crate::*;

// 通过 RDB 管理服务信息画像，支持复合主键、多种条件查询和批量操作。

use crate::ProfileError;
use crate::ServiceInfoProfile;
use crate::IRdbAdapter;
use std::sync::Arc;
use std::sync::Mutex;
use std::collections::HashMap;
use crate::PermissionManager;


// unit_id: unit.rust.service.info.profile.manager_struct
// description: ServiceInfoProfileManager 核心结构体，线程安全地持有 RDB 适配器，提供所有服务信息画像的 CRUD 操作。
// requirements_refs: requirements://core/files/src_serviceinfoprofile_manager_service_info_profile_manager_cpp
// BEGIN GENERATED BODY unit.rust.service.info.profile.manager_struct
pub struct ServiceInfoProfileManager {
    rdb_adapter: std::sync::Mutex<Option<std::sync::Arc<dyn crate::IRdbAdapter>>>,
}
// END GENERATED BODY unit.rust.service.info.profile.manager_struct
impl ServiceInfoProfileManager {
    fn adapter(&self) -> Result<std::sync::Arc<dyn crate::IRdbAdapter>, ProfileError> {
        let guard = self.rdb_adapter.lock().map_err(|_| ProfileError::InternalError)?;
        guard.clone().ok_or(ProfileError::InternalError)
    }
}
// description: 返回全局唯一的 ServiceInfoProfileManager 单例引用。首次调用时初始化结构体（adapter 未填充），后续调用返回同一实例。线程安全。
// requirements_refs: requirements://core/files/src_serviceinfoprofile_manager_service_info_profile_manager_cpp
// BEGIN GENERATED BODY unit.rust.service.info.profile.instance
impl ServiceInfoProfileManager {
    pub fn instance() -> &'static Self {
        static INSTANCE: std::sync::OnceLock<ServiceInfoProfileManager> = std::sync::OnceLock::new();
        INSTANCE.get_or_init(|| ServiceInfoProfileManager {
            rdb_adapter: std::sync::Mutex::new(None),
        })
    }

    pub fn init(&self, mut adapter: Box<dyn crate::IRdbAdapter>) -> Result<(), crate::ProfileError> { self.init_with_adapter(adapter) }

    fn get_adapter(&self) -> Result<std::sync::Arc<dyn crate::IRdbAdapter>, crate::ProfileError> {
        let guard = self.rdb_adapter.lock().map_err(|_| crate::ProfileError::InternalError)?;
        guard.clone().ok_or(crate::ProfileError::InternalError)
    }
}
// END GENERATED BODY unit.rust.service.info.profile.instance

// unit_id: unit.rust.service.info.profile.init
// description: 初始化 RDB 适配器，创建 service_info_profile 表以及唯一索引。若适配器初始化失败或建表/索引失败，返回相应 ProfileError。必须在使用其他 CRUD 操作前调用一次。
// requirements_refs: requirements://core/files/src_serviceinfoprofile_manager_service_info_profile_manager_cpp, requirements://core/files/src_persistenceadapter_rdbadapter_service_info_rdb_adapter_cpp
// BEGIN GENERATED BODY unit.rust.service.info.profile.init
impl ServiceInfoProfileManager {
    pub fn init_with_adapter(&self, mut adapter: Box<dyn crate::IRdbAdapter>) -> Result<(), crate::ProfileError> {
        adapter
            .init()
            .map_err(|_| crate::ProfileError::RdbInitFail)?;

        let adapter: std::sync::Arc<dyn crate::IRdbAdapter> = std::sync::Arc::from(adapter);

        let create_table_sql = "CREATE TABLE IF NOT EXISTS service_info_profile (\
            deviceId TEXT,\
            userId INTEGER,\
            networkId TEXT,\
            tokenId TEXT,\
            serviceId INTEGER,\
            serviceType TEXT,\
            serviceName TEXT,\
            serviceDisplayName TEXT,\
            customData TEXT,\
            customDataLen INTEGER,\
            bundleName TEXT,\
            moduleName TEXT,\
            abilityName TEXT,\
            authBoxType INTEGER,\
            authType INTEGER,\
            pinExchangeType INTEGER,\
            pinCode TEXT,\
            description TEXT,\
            serviceDicoveryScope TEXT,\
            extraInfo TEXT\
        )";
        adapter.create_table(create_table_sql).map_err(|_| crate::ProfileError::RdbInitFail)?;

        let create_index_sql = "CREATE UNIQUE INDEX IF NOT EXISTS unique_service_info_profile ON service_info_profile (deviceId, userId, tokenId, serviceId)";
        adapter.create_index(create_index_sql).map_err(|_| crate::ProfileError::RdbInitFail)?;

        let mut guard = self
            .rdb_adapter
            .lock()
            .map_err(|_| crate::ProfileError::InternalError)?;
        *guard = Some(adapter);

        Ok(())
    }
}
// END GENERATED BODY unit.rust.service.info.profile.init

// unit_id: unit.rust.service.info.profile.get_by_unique_key
// description: 根据 (deviceId, userId, tokenId, serviceId) 精确查询一条服务信息画像。若未找到返回 NotFound，参数无效返回 InvalidParams，数据库错误返回 RdbQueryFail。
// requirements_refs: requirements://core/files/src_serviceinfoprofile_manager_service_info_profile_manager_cpp
// BEGIN GENERATED BODY unit.rust.service.info.profile.get_by_unique_key
impl ServiceInfoProfileManager {
    pub fn get_service_info_profile_by_unique_key(&self, key: &crate::ServiceInfoUniqueKey) -> Result<crate::ServiceInfoProfile, crate::ProfileError> {

        if key.device_id.is_empty() || key.token_id.is_empty() || key.user_id == crate::DEFAULT_USER_ID || key.service_id == crate::DEFAULT_SERVICE_ID {
            return Err(crate::ProfileError::InvalidParams);
        }

        let sql = "SELECT * FROM service_info_profile WHERE deviceId = ? AND userId = ? AND tokenId = ? AND serviceId = ?";
        let args = vec![
            key.device_id.clone(),
            key.user_id.to_string(),
            key.token_id.clone(),
            key.service_id.to_string(),
        ];

        let adapter = self.get_adapter()?;
        let rows = adapter.query(sql, &args).map_err(|_| crate::ProfileError::RdbQueryFail)?;

        if rows.is_empty() {
            return Err(crate::ProfileError::NotFound);
        }

        let row = &rows[0];
        let profile = crate::ServiceInfoProfile {
            device_id: row.get("deviceId").cloned().unwrap_or_default(),
            user_id: row.get("userId").and_then(|v| v.parse::<i32>().ok()).unwrap_or(0),
            network_id: row.get("networkId").cloned().unwrap_or_default(),
            token_id: row.get("tokenId").cloned().unwrap_or_default(),
            service_id: row.get("serviceId").and_then(|v| v.parse::<i32>().ok()).unwrap_or(0),
            service_type: row.get("serviceType").cloned().unwrap_or_default(),
            service_name: row.get("serviceName").cloned().unwrap_or_default(),
            service_display_name: row.get("serviceDisplayName").cloned().unwrap_or_default(),
            custom_data: row.get("customData").cloned().unwrap_or_default(),
            custom_data_len: row.get("customDataLen").and_then(|v| v.parse::<i32>().ok()).unwrap_or(0),
            bundle_name: row.get("bundleName").cloned().unwrap_or_default(),
            module_name: row.get("moduleName").cloned().unwrap_or_default(),
            ability_name: row.get("abilityName").cloned().unwrap_or_default(),
            auth_box_type: row.get("authBoxType").and_then(|v| v.parse::<i32>().ok()).unwrap_or(0),
            auth_type: row.get("authType").and_then(|v| v.parse::<i32>().ok()).unwrap_or(0),
            pin_exchange_type: row.get("pinExchangeType").and_then(|v| v.parse::<i32>().ok()).unwrap_or(0),
            pin_code: row.get("pinCode").cloned().unwrap_or_default(),
            description: row.get("description").cloned().unwrap_or_default(),
            service_dicovery_scope: row.get("serviceDicoveryScope").cloned().unwrap_or_default(),
            extra_info: row.get("extraInfo").cloned().unwrap_or_default(),
        };

        Ok(profile)
    }
}
// END GENERATED BODY unit.rust.service.info.profile.get_by_unique_key

// unit_id: unit.rust.service.info.profile.put
// description: 插入新的服务信息画像。执行前校验参数，并检查唯一键是否已存在。若存在返回 DpDataExists，参数无效返回 InvalidParams，数据库错误返回 RdbPutFail。只有当数据不存在时才执行插入。
// calls: unit.rust.service.info.profile.get_by_unique_key
// requirements_refs: requirements://core/files/src_serviceinfoprofile_manager_service_info_profile_manager_cpp
// BEGIN GENERATED BODY unit.rust.service.info.profile.put
impl ServiceInfoProfileManager {
    pub fn put_service_info_profile(&self, profile: &ServiceInfoProfile) -> Result<(), ProfileError> {

        // 1. 校验输入 ServiceInfoProfile
        if profile.device_id.is_empty() || profile.token_id.is_empty() {
            return Err(ProfileError::InvalidParams);
        }
        if profile.user_id == crate::DEFAULT_USER_ID {
            return Err(ProfileError::InvalidParams);
        }
        if profile.service_id == crate::DEFAULT_SERVICE_ID {
            return Err(ProfileError::InvalidParams);
        }

        // 2. 构造唯一键并检查是否已存在
        let key = crate::ServiceInfoUniqueKey {
            device_id: profile.device_id.clone(),
            user_id: profile.user_id,
            token_id: profile.token_id.clone(),
            service_id: profile.service_id,
            bundle_name: String::new(),
        };
        match self.get_service_info_profile_by_unique_key(&key) {
            Ok(_) => {
                return Err(ProfileError::DpDataExists);
            }
            Err(ProfileError::NotFound) => {
                // 继续插入
            }
            Err(e) => {
                return Err(e);
            }
        }

        // 3. 转换为列名映射
        let mut values = std::collections::HashMap::new();
        values.insert("deviceId".to_string(), profile.device_id.clone());
        values.insert("userId".to_string(), profile.user_id.to_string());
        values.insert("networkId".to_string(), profile.network_id.clone());
        values.insert("tokenId".to_string(), profile.token_id.clone());
        values.insert("serviceId".to_string(), profile.service_id.to_string());
        values.insert("serviceType".to_string(), profile.service_type.clone());
        values.insert("serviceName".to_string(), profile.service_name.clone());
        values.insert("serviceDisplayName".to_string(), profile.service_display_name.clone());
        values.insert("customData".to_string(), profile.custom_data.clone());
        values.insert("customDataLen".to_string(), profile.custom_data_len.to_string());
        values.insert("bundleName".to_string(), profile.bundle_name.clone());
        values.insert("moduleName".to_string(), profile.module_name.clone());
        values.insert("abilityName".to_string(), profile.ability_name.clone());
        values.insert("authBoxType".to_string(), profile.auth_box_type.to_string());
        values.insert("authType".to_string(), profile.auth_type.to_string());
        values.insert("pinExchangeType".to_string(), profile.pin_exchange_type.to_string());
        values.insert("pinCode".to_string(), profile.pin_code.clone());
        values.insert("description".to_string(), profile.description.clone());
        values.insert("serviceDicoveryScope".to_string(), profile.service_dicovery_scope.clone());
        values.insert("extraInfo".to_string(), profile.extra_info.clone());

        // 4. 执行插入
        self.rdb_adapter.lock().unwrap().as_ref().unwrap().insert("service_info_profile", &values)?;

        Ok(())
    }
}
// END GENERATED BODY unit.rust.service.info.profile.put

// unit_id: unit.rust.service.info.profile.update
// description: 更新已有的服务信息画像。根据唯一键定位行，若行不存在返回 NotFound，参数无效返回 InvalidParams，数据库错误返回 RdbUpdateFail。更新时不可改变唯一键字段。
// calls: unit.rust.service.info.profile.get_by_unique_key
// requirements_refs: requirements://core/files/src_serviceinfoprofile_manager_service_info_profile_manager_cpp
// BEGIN GENERATED BODY unit.rust.service.info.profile.update
impl ServiceInfoProfileManager {
    pub fn update_service_info_profile(&self, profile: &ServiceInfoProfile) -> Result<(), ProfileError> {
        if !PermissionManager::instance().is_caller_trust("UpdateServiceInfoProfile") {
            return Err(ProfileError::PermissionDenied);
        }
        // 1. 提取并验证主键字段
        let device_id = &profile.device_id;
        let user_id = profile.user_id;
        let token_id = &profile.token_id;
        let service_id = profile.service_id;

        if device_id.is_empty() || token_id.is_empty() || user_id == crate::DEFAULT_USER_ID || service_id == crate::DEFAULT_SERVICE_ID {
            return Err(ProfileError::InvalidParams);
        }

        // 2. 构造 ServiceInfoUniqueKey 并检查行是否存在
        let key = ServiceInfoUniqueKey {
            device_id: device_id.clone(),
            user_id,
            token_id: token_id.clone(),
            service_id,
            bundle_name: String::new(),
        };

        match self.get_service_info_profile_by_unique_key(&key) {
            Ok(_) => {
                // 存在，继续更新
            }
            Err(ProfileError::NotFound) => return Err(ProfileError::NotFound),
            Err(e) => return Err(e),
        }

        // 3. 构建待更新的列值 HashMap，排除主键
        let mut values = HashMap::new();
        values.insert("networkId".to_string(), profile.network_id.clone());
        values.insert("serviceType".to_string(), profile.service_type.clone());
        values.insert("serviceName".to_string(), profile.service_name.clone());
        values.insert("serviceDisplayName".to_string(), profile.service_display_name.clone());
        values.insert("customData".to_string(), profile.custom_data.clone());
        values.insert("customDataLen".to_string(), profile.custom_data_len.to_string());
        values.insert("bundleName".to_string(), profile.bundle_name.clone());
        values.insert("moduleName".to_string(), profile.module_name.clone());
        values.insert("abilityName".to_string(), profile.ability_name.clone());
        values.insert("authBoxType".to_string(), profile.auth_box_type.to_string());
        values.insert("authType".to_string(), profile.auth_type.to_string());
        values.insert("pinExchangeType".to_string(), profile.pin_exchange_type.to_string());
        values.insert("pinCode".to_string(), profile.pin_code.clone());
        values.insert("description".to_string(), profile.description.clone());
        values.insert("serviceDicoveryScope".to_string(), profile.service_dicovery_scope.clone());
        values.insert("extraInfo".to_string(), profile.extra_info.clone());

        // 4. 构造 WHERE 子句和绑定参数
        let where_clause = "deviceId = ? AND userId = ? AND tokenId = ? AND serviceId = ?";
        let args: Vec<String> = vec![
            device_id.clone(),
            user_id.to_string(),
            token_id.clone(),
            service_id.to_string(),
        ];

        // 5. 调用适配器执行更新
        match self.rdb_adapter.lock().unwrap().as_ref().unwrap().update("service_info_profile", &values, where_clause, &args) {
            Ok(()) => Ok(()),
            Err(_) => Err(ProfileError::RdbUpdateFail),
        }
    }
}
// END GENERATED BODY unit.rust.service.info.profile.update

// unit_id: unit.rust.service.info.profile.delete
// description: 按唯一键删除服务信息画像。若目标行不存在则视为成功（幂等）。参数无效返回 InvalidParams，数据库错误返回 RdbDeleteFail。
// calls: unit.rust.service.info.profile.get_by_unique_key
// requirements_refs: requirements://core/files/src_serviceinfoprofile_manager_service_info_profile_manager_cpp
// BEGIN GENERATED BODY unit.rust.service.info.profile.delete
impl crate::service_info_profile::ServiceInfoProfileManager {
    pub fn delete_service_info_profile(&self, key: &crate::ServiceInfoUniqueKey) -> Result<(), crate::ProfileError> {

        if key.device_id.is_empty() || key.token_id.is_empty() || key.user_id == crate::DEFAULT_USER_ID || key.service_id == crate::DEFAULT_SERVICE_ID {
            return Err(crate::ProfileError::InvalidParams);
        }
        match self.get_service_info_profile_by_unique_key(key) {
            Err(crate::ProfileError::NotFound) => return Ok(()),
            Err(e) => return Err(e),
            Ok(_) => {}
        }
        let where_clause = "deviceId = ? AND userId = ? AND tokenId = ? AND serviceId = ?";
        let args = vec![
            key.device_id.clone(),
            key.user_id.to_string(),
            key.token_id.clone(),
            key.service_id.to_string(),
        ];
        self.get_adapter()?.delete("service_info_profile", where_clause, &args)
            .map_err(|_| crate::ProfileError::RdbDeleteFail)
    }
}
// END GENERATED BODY unit.rust.service.info.profile.delete

// unit_id: unit.rust.service.info.profile.get_by_token_id
// description: 根据 deviceId, userId, tokenId 查询所有匹配的服务信息画像列表。若无结果返回 NotFound，参数无效返回 InvalidParams，数据库错误返回 RdbQueryFail。返回结果顺序未定义。
// requirements_refs: requirements://core/files/src_serviceinfoprofile_manager_service_info_profile_manager_cpp
// BEGIN GENERATED BODY unit.rust.service.info.profile.get_by_token_id
impl ServiceInfoProfileManager {
    pub fn get_service_info_profile_list_by_token_id(
        &self,
        key: &crate::ServiceInfoUniqueKey,
    ) -> Result<Vec<crate::ServiceInfoProfile>, crate::ProfileError> {

        // 参数校验
        if key.device_id.is_empty() || key.user_id == crate::DEFAULT_USER_ID || key.token_id.is_empty() {
            return Err(crate::ProfileError::InvalidParams);
        }

        // 构造 SQL 与参数
        let sql = "SELECT * FROM service_info_profile WHERE deviceId = ? AND userId = ? AND tokenId = ?";
        let args = vec![
            key.device_id.clone(),
            key.user_id.to_string(),
            key.token_id.clone(),
        ];

        // 执行查询
        let rows = self
            .adapter()?
            .query(sql, &args)
            .map_err(|_| crate::ProfileError::RdbQueryFail)?;

        // 转换结果
        let mut profiles = Vec::new();
        for row in rows {
            let profile = ServiceInfoProfileManager::row_to_service_info_profile(&row)?;
            profiles.push(profile);
        }

        // 检查是否为空
        if profiles.is_empty() {
            return Err(crate::ProfileError::NotFound);
        }

        Ok(profiles)
    }

}
// END GENERATED BODY unit.rust.service.info.profile.get_by_token_id
// description: 获取表中所有服务信息画像。若无记录返回 NotFound，数据库错误返回 RdbQueryFail。返回顺序由数据库引擎决定。
// requirements_refs: requirements://core/files/src_serviceinfoprofile_manager_service_info_profile_manager_cpp
// BEGIN GENERATED BODY unit.rust.service.info.profile.get_all
impl ServiceInfoProfileManager {
    pub fn get_all_service_info_profile_list(&self) -> Result<Vec<ServiceInfoProfile>, ProfileError> {

        let sql = "SELECT * FROM service_info_profile";
        let rows = self.adapter()?
            .query(sql, &[])
            .map_err(|_| ProfileError::RdbQueryFail)?;
        let mut profiles = Vec::with_capacity(rows.len());
        for row in &rows {
            let profile = ServiceInfoProfile::from_entries(row)
                .map_err(|_| ProfileError::RdbQueryFail)?;
            profiles.push(profile);
        }
        if profiles.is_empty() {
            return Err(ProfileError::NotFound);
        }
        Ok(profiles)
    }
}
// END GENERATED BODY unit.rust.service.info.profile.get_all

// unit_id: unit.rust.service.info.profile.get_by_bundle_name
// description: 根据 deviceId, userId, bundleName 查询匹配的服务信息画像列表。若无结果返回 NotFound，参数无效返回 InvalidParams，数据库错误返回 RdbQueryFail。
// requirements_refs: requirements://core/files/src_serviceinfoprofile_manager_service_info_profile_manager_cpp
// BEGIN GENERATED BODY unit.rust.service.info.profile.get_by_bundle_name
impl crate::service_info_profile::ServiceInfoProfileManager {
    pub fn get_service_info_profile_list_by_bundle_name(
        &self,
        key: &crate::ServiceInfoUniqueKey,
    ) -> Result<Vec<crate::ServiceInfoProfile>, crate::ProfileError> {

        if key.device_id.is_empty() || key.user_id == crate::DEFAULT_USER_ID || key.bundle_name.is_empty() {
            return Err(crate::ProfileError::InvalidParams);
        }
        let sql = "SELECT * FROM service_info_profile WHERE deviceId = ? AND userId = ? AND bundleName = ?";
        let args: Vec<String> = vec![
            key.device_id.clone(),
            key.user_id.to_string(),
            key.bundle_name.clone(),
        ];
        let rows = self.adapter()?
            .query(sql, &args)
            .map_err(|_| crate::ProfileError::RdbQueryFail)?;
        if rows.is_empty() {
            return Err(crate::ProfileError::NotFound);
        }
        let mut result = Vec::with_capacity(rows.len());
        for row in rows {
            let profile = Self::row_to_service_info_profile(&row)?;
            result.push(profile);
        }
        Ok(result)
    }

    fn row_to_service_info_profile(
        row: &std::collections::HashMap<String, String>,
    ) -> Result<crate::ServiceInfoProfile, crate::ProfileError> {
        let get_string = |key: &str| -> Result<String, crate::ProfileError> {
            row.get(key).cloned().ok_or(crate::ProfileError::RdbQueryFail)
        };
        let get_i32 = |key: &str| -> Result<i32, crate::ProfileError> {
            row.get(key)
                .ok_or(crate::ProfileError::RdbQueryFail)?
                .parse::<i32>()
                .map_err(|_| crate::ProfileError::RdbQueryFail)
        };
        Ok(crate::ServiceInfoProfile {
            device_id: get_string("deviceId")?,
            user_id: get_i32("userId")?,
            network_id: get_string("networkId")?,
            token_id: get_string("tokenId")?,
            service_id: get_i32("serviceId")?,
            service_type: get_string("serviceType")?,
            service_name: get_string("serviceName")?,
            service_display_name: get_string("serviceDisplayName")?,
            custom_data: get_string("customData")?,
            custom_data_len: get_i32("customDataLen")?,
            bundle_name: get_string("bundleName")?,
            module_name: get_string("moduleName")?,
            ability_name: get_string("abilityName")?,
            auth_box_type: get_i32("authBoxType")?,
            auth_type: get_i32("authType")?,
            pin_exchange_type: get_i32("pinExchangeType")?,
            pin_code: get_string("pinCode")?,
            description: get_string("description")?,
            service_dicovery_scope: get_string("serviceDicoveryScope")?,
            extra_info: get_string("extraInfo")?,
        })
    }
}
// END GENERATED BODY unit.rust.service.info.profile.get_by_bundle_name
