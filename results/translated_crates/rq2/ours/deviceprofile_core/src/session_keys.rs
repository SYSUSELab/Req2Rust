pub use crate::*;

// 通过 Asset 服务管理会话密钥的 CRUD，实现唯一 ID 生成、大小约束和 Asset 交互。

use crate::PermissionManager;
use crate::ProfileError;
use std::sync::Arc;
use std::sync::Mutex;


// unit_id: unit.rust.session.keys.struct
// description: 持有 IAssetAdapter 的 trait 对象，并提供会话密钥大小限制常量。字段 adapter 用于与 Asset 服务交互。
// BEGIN GENERATED BODY unit.rust.session.keys.struct
pub struct SessionKeyManager {
    adapter: std::sync::Arc<dyn crate::IAssetAdapter>,
}

impl SessionKeyManager {
    const MAX_SESSIONKEY_SIZE: usize = 8 * 1024;
}
// END GENERATED BODY unit.rust.session.keys.struct

// unit_id: unit.rust.session.keys.instance
// description: 返回全局 Singleton 引用。若尚未初始化则返回 ProfileError::ServiceStopped。外部需在调用前确保单例已构造。
// requirements_refs: requirements://core/files/include_sessionkeymanager_session_key_manager_h
// BEGIN GENERATED BODY unit.rust.session.keys.instance
pub(crate) static INSTANCE: std::sync::OnceLock<SessionKeyManager> = std::sync::OnceLock::new();

pub fn instance() -> Result<&'static SessionKeyManager, crate::ProfileError> {
    INSTANCE.get().ok_or(crate::ProfileError::ServiceStopped)
}
// END GENERATED BODY unit.rust.session.keys.instance

// unit_id: unit.rust.session.keys.generate_unique_id
// description: 生成唯一的会话密钥 ID。通过反复生成随机 i32 并检查 Asset 中是否已存在该别名，直到找到一个未使用的 ID。
// BEGIN GENERATED BODY unit.rust.session.keys.generate_unique_id
impl SessionKeyManager {
    fn generate_unique_id(&self, user_id: u32) -> Result<i32, ProfileError> {
        use std::time::{SystemTime, UNIX_EPOCH};
        let seed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos() as u64;
        let mut state = seed;
        loop {
            state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            let candidate = (state & 0x7FFFFFFF) as i32;
            match self.get_session_key(user_id, candidate) {
                Ok(_) => continue,
                Err(_) => return Ok(candidate),
            }
        }
    }
}
// END GENERATED BODY unit.rust.session.keys.generate_unique_id

// unit_id: unit.rust.session.keys.put
// description: 验证输入、生成唯一 ID 并调用 Asset 服务存储会话密钥。返回生成的 sessionKeyId。
// calls: unit.rust.session.keys.generate_unique_id
// requirements_refs: requirements://core/files/src_sessionkeymanager_session_key_manager_cpp
// BEGIN GENERATED BODY unit.rust.session.keys.put
impl SessionKeyManager {
    pub fn put_session_key(&self, user_id: u32, session_key: &[u8]) -> Result<i32, ProfileError> {

        if user_id == 0 {
            return Err(ProfileError::InvalidParams);
        }
        if session_key.is_empty() || session_key.len() > Self::MAX_SESSIONKEY_SIZE {
            return Err(ProfileError::InvalidParams);
        }

        let session_key_id = self.generate_unique_id(user_id)?;

        let alias_blob = session_key_id.to_ne_bytes().to_vec();

        const SEC_ASSET_ACCESSIBILITY_DEVICE_FIRST_UNLOCKED: i32 = 1;

        let attrs = vec![
            crate::AssetAttr { attr_type: crate::TAG_ALIAS, value: alias_blob },
            crate::AssetAttr { attr_type: crate::TAG_USER_ID, value: user_id.to_ne_bytes().to_vec() },
            crate::AssetAttr { attr_type: crate::TAG_SECRET, value: session_key.to_vec() },
            crate::AssetAttr { attr_type: crate::TAG_ACCESSIBILITY, value: SEC_ASSET_ACCESSIBILITY_DEVICE_FIRST_UNLOCKED.to_ne_bytes().to_vec() },
        ];

        self.adapter.put_asset(&attrs)?;
        Ok(session_key_id)
    }
}
// END GENERATED BODY unit.rust.session.keys.put

// unit_id: unit.rust.session.keys.get
// description: 通过 Asset 服务查询并返回 session key 的 secret blob。
// requirements_refs: requirements://core/files/src_sessionkeymanager_session_key_manager_cpp
// BEGIN GENERATED BODY unit.rust.session.keys.get
impl SessionKeyManager {
    pub fn get_session_key(&self, user_id: u32, session_key_id: i32) -> Result<Vec<u8>, ProfileError> {

        if user_id == 0 {
            return Err(ProfileError::InvalidParams);
        }

        let tag_alias: i32 = crate::TAG_ALIAS;
        let tag_user_id: i32 = crate::TAG_USER_ID;
        let tag_return_type: i32 = crate::TAG_RETURN_TYPE;
        let tag_secret: i32 = crate::TAG_SECRET;
        let return_all: i32 = 0;

        let mut query_attrs = Vec::new();
        query_attrs.push(AssetAttr::new(tag_alias, &session_key_id.to_ne_bytes().to_vec()));
        query_attrs.push(AssetAttr::new(tag_user_id, &user_id.to_ne_bytes().to_vec()));
        query_attrs.push(AssetAttr::new(tag_return_type, &return_all.to_ne_bytes().to_vec()));

        let result_attrs = self.adapter.get_asset(&query_attrs)?;

        let secret_blob = result_attrs.iter()
            .find(|attr| attr.attr_type == tag_secret)
            .map(|attr| &attr.value)
            .ok_or(ProfileError::DpGetAssetError)?;

        if secret_blob.is_empty() || secret_blob.len() > 8192 {
            return Err(ProfileError::DpGetAssetError);
        }

        Ok(secret_blob.clone())
    }
}
// END GENERATED BODY unit.rust.session.keys.get

// unit_id: unit.rust.session.keys.update
// description: 更新现存会话密钥的 secret 字段。注意本方法不验证新密钥大小。
// requirements_refs: requirements://core/files/src_sessionkeymanager_session_key_manager_cpp
// BEGIN GENERATED BODY unit.rust.session.keys.update
impl SessionKeyManager {
    pub fn update_session_key(&self, user_id: u32, session_key_id: i32, new_key: &[u8]) -> Result<(), ProfileError> {

        if user_id == 0 {
            return Err(ProfileError::InvalidParams);
        }
        let alias_bytes = session_key_id.to_ne_bytes().to_vec();
        let user_bytes = user_id.to_ne_bytes().to_vec();
        let query_attrs = vec![
            crate::AssetAttr::new(crate::TAG_ALIAS, &alias_bytes),
            crate::AssetAttr::new(crate::TAG_USER_ID, &user_bytes),
        ];
        let update_attrs = vec![
            crate::AssetAttr::new(crate::TAG_SECRET, new_key),
        ];
        self.adapter.update_asset(&query_attrs, &update_attrs)
    }
}
// END GENERATED BODY unit.rust.session.keys.update

// unit_id: unit.rust.session.keys.delete
// description: 根据用户和会话密钥 ID 删除 Asset 中的对应条目。
// requirements_refs: requirements://core/files/src_sessionkeymanager_session_key_manager_cpp
// BEGIN GENERATED BODY unit.rust.session.keys.delete
impl SessionKeyManager {
    pub fn delete_session_key(&self, user_id: u32, session_key_id: i32) -> Result<(), ProfileError> {

        if user_id == 0 {
            return Err(ProfileError::InvalidParams);
        }
        let alias_blob = session_key_id.to_ne_bytes().to_vec();
        let user_blob = user_id.to_ne_bytes().to_vec();
        let query_attrs = vec![
            crate::AssetAttr { attr_type: crate::TAG_ALIAS, value: alias_blob },
            crate::AssetAttr { attr_type: crate::TAG_USER_ID, value: user_blob },
        ];
        self.adapter.delete_asset(&query_attrs)
    }
}
// END GENERATED BODY unit.rust.session.keys.delete
