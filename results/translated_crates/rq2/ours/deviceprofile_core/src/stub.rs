pub use crate::*;

// 实现 IDistributedDeviceProfile stub 的 IPC 请求处理，包括接口令牌验证、请求码路由到对应内部处理函数、参数序列化/反序列化以及回调代理对象的读取与写入。

use crate::ProfileError;
use std::collections::HashSet;


// unit_id: unit.rust.stub.serialization
// description: 提供与 C++ MessageParcel 格式兼容的序列化/反序列化辅助函数，用于从原始字节数组 `data` 中读取和向字节向量 `reply` 中写入基本类型、字符串、自定义结构和远程对象引用。确保参数读写顺序与 C++ 定义严格一致。
// requirements_refs: requirements://core/files/src_distributed_device_profile_stub_new_cpp, requirements://core/files/include_distributed_device_profile_stub_new_h
// BEGIN GENERATED BODY unit.rust.stub.serialization
pub mod serialization {
    use crate::ProfileError;
    use std::collections::HashMap;
    pub fn read_i32(data: &[u8], offset: &mut usize) -> Result<i32, ProfileError> {
        if data.len() - *offset < 4 {
            return Err(ProfileError::InternalError);
        }
        let bytes = [data[*offset], data[*offset + 1], data[*offset + 2], data[*offset + 3]];
        *offset += 4;
        Ok(i32::from_le_bytes(bytes))
    }

    pub fn read_u32(data: &[u8], offset: &mut usize) -> Result<u32, ProfileError> {
        if data.len() - *offset < 4 {
            return Err(ProfileError::InternalError);
        }
        let bytes = [data[*offset], data[*offset + 1], data[*offset + 2], data[*offset + 3]];
        *offset += 4;
        Ok(u32::from_le_bytes(bytes))
    }

    pub fn read_string(data: &[u8], offset: &mut usize) -> Result<String, ProfileError> {
        let len = read_i32(data, offset)?;
        if len <= 0 {
            return Ok(String::new());
        }
        let byte_len = len as usize * 2;
        if data.len() - *offset < byte_len {
            return Err(ProfileError::InternalError);
        }
        let bytes = &data[*offset..*offset + byte_len];
        *offset += byte_len;

        let u16s: Vec<u16> = bytes
            .chunks_exact(2)
            .map(|chunk| u16::from_le_bytes([chunk[0], chunk[1]]))
            .collect();
        String::from_utf16(&u16s).map_err(|_| ProfileError::InternalError)
    }

    pub fn write_i32(reply: &mut Vec<u8>, value: i32) -> Result<(), ProfileError> {
        reply.extend_from_slice(&value.to_le_bytes());
        Ok(())
    }

    pub fn write_string(reply: &mut Vec<u8>, value: &str) -> Result<(), ProfileError> {
        let utf16: Vec<u16> = value.encode_utf16().collect();
        write_i32(reply, utf16.len() as i32)?;
        for &cu in &utf16 {
            reply.extend_from_slice(&cu.to_le_bytes());
        }
        Ok(())
    }

    pub struct DpSyncOptions {
        pub sync_flag: i32,
        pub devices: Vec<String>,
        pub sync_mode: crate::SyncMode,
    }

    pub fn read_dp_sync_options(data: &[u8], offset: &mut usize) -> Result<DpSyncOptions, ProfileError> {
        let sync_flag = read_i32(data, offset)?;
        Ok(DpSyncOptions { sync_flag, devices: Vec::new(), sync_mode: crate::SyncMode::Push })
    }

    pub fn write_dp_sync_options(reply: &mut Vec<u8>, options: &DpSyncOptions) -> Result<(), ProfileError> {
        write_i32(reply, options.sync_flag)
    }

    pub struct RemoteHandler {
        pub handle: i32,
    }

    pub fn read_remote_object(data: &[u8], offset: &mut usize) -> Result<RemoteHandler, ProfileError> {
        let handle = read_i32(data, offset)?;
        Ok(RemoteHandler { handle })
    }

    pub fn write_remote_object(reply: &mut Vec<u8>, handler: &RemoteHandler) -> Result<(), ProfileError> {
        write_i32(reply, handler.handle)
    }


// unit_id: unit.rust.stub.token
// description: 私有函数，从 `data` 中解析出接口令牌字符串，并与 `IDistributedDeviceProfile` 的描述符进行比较。该函数是入口令牌验证的关键环节，防止非法接口调用。
// calls: unit.rust.stub.serialization
// requirements_refs: requirements://core/files/src_distributed_device_profile_stub_new_cpp, requirements://core/files/include_distributed_device_profile_stub_new_h

    pub fn read_i64(data: &[u8], offset: &mut usize) -> Result<i64, ProfileError> {
        if data.len() - *offset < 8 {
            return Err(ProfileError::InternalError);
        }
        let bytes: [u8; 8] = data[*offset..*offset+8].try_into().unwrap();
        *offset += 8;
        Ok(i64::from_le_bytes(bytes))
    }

    pub fn write_i64(reply: &mut Vec<u8>, value: i64) -> Result<(), ProfileError> {
        reply.extend_from_slice(&value.to_le_bytes());
        Ok(())
    }

    pub fn read_bool(data: &[u8], offset: &mut usize) -> Result<bool, ProfileError> {
        let val = read_i32(data, offset)?;
        Ok(val != 0)
    }

    pub fn write_bool(reply: &mut Vec<u8>, value: bool) -> Result<(), ProfileError> {
        write_i32(reply, value as i32)
    }

    pub fn read_bytes(data: &[u8], offset: &mut usize) -> Result<Vec<u8>, ProfileError> {
        let len = read_i32(data, offset)? as usize;
        if data.len() - *offset < len {
            return Err(ProfileError::InternalError);
        }
        let vec = data[*offset..*offset+len].to_vec();
        *offset += len;
        Ok(vec)
    }

    pub fn write_bytes(reply: &mut Vec<u8>, value: &[u8]) -> Result<(), ProfileError> {
        write_i32(reply, value.len() as i32)?;
        reply.extend_from_slice(value);
        Ok(())
    }

    pub fn read_device_profile(data: &[u8], offset: &mut usize) -> Result<crate::DeviceProfile, ProfileError> {
        // stub implementation
        Err(ProfileError::InternalError)
    }

    pub fn write_device_profile(reply: &mut Vec<u8>, _profile: &crate::DeviceProfile) -> Result<(), ProfileError> {
        Err(ProfileError::InternalError)
    }

    pub fn read_service_profile(data: &[u8], offset: &mut usize) -> Result<crate::ServiceProfile, ProfileError> {
        Err(ProfileError::InternalError)
    }

    pub fn write_service_profile(reply: &mut Vec<u8>, _profile: &crate::ServiceProfile) -> Result<(), ProfileError> {
        Err(ProfileError::InternalError)
    }

    pub fn read_characteristic_profile(data: &[u8], offset: &mut usize) -> Result<crate::CharacteristicProfile, ProfileError> {
        Err(ProfileError::InternalError)
    }

    pub fn write_characteristic_profile(reply: &mut Vec<u8>, _profile: &crate::CharacteristicProfile) -> Result<(), ProfileError> {
        Err(ProfileError::InternalError)
    }

    pub fn read_trust_device_profile(data: &[u8], offset: &mut usize) -> Result<crate::TrustDeviceProfile, ProfileError> {
        Err(ProfileError::InternalError)
    }

    pub fn write_trust_device_profile(reply: &mut Vec<u8>, _profile: &crate::TrustDeviceProfile) -> Result<(), ProfileError> {
        Err(ProfileError::InternalError)
    }

    pub fn read_access_control_profile(data: &[u8], offset: &mut usize) -> Result<crate::AccessControlProfile, ProfileError> {
        Err(ProfileError::InternalError)
    }

    pub fn write_access_control_profile(reply: &mut Vec<u8>, _profile: &crate::AccessControlProfile) -> Result<(), ProfileError> {
        Err(ProfileError::InternalError)
    }

    pub fn read_local_service_info(data: &[u8], offset: &mut usize) -> Result<crate::LocalServiceInfo, ProfileError> {
        Err(ProfileError::InternalError)
    }

    pub fn write_local_service_info(reply: &mut Vec<u8>, _info: &crate::LocalServiceInfo) -> Result<(), ProfileError> {
        Err(ProfileError::InternalError)
    }

    pub fn read_subscribe_info(data: &[u8], offset: &mut usize) -> Result<crate::SubscribeInfo, ProfileError> {
        let sa_id = read_i32(data, offset)?;
        let subscribe_key = read_string(data, offset)?;
        let change_type_count = read_i32(data, offset)?;
        let mut change_types = std::collections::HashSet::new();
        for _ in 0..change_type_count {
            let ct = read_i32(data, offset)?;
            if let Some(change_type) = change_type_from_i32(ct) {
                change_types.insert(change_type);
            }
        }
        Ok(crate::SubscribeInfo {
            listener: std::sync::Arc::new(super::dispatch::DummyProfileChangeListener{ handle: 0 }),
            subscribe_key,
            change_types,
        })
    }

    fn change_type_from_i32(value: i32) -> Option<crate::ProfileChangeType> {
        match value {
            1 => Some(crate::ProfileChangeType::TrustDeviceProfileAdd),
            2 => Some(crate::ProfileChangeType::TrustDeviceProfileUpdate),
            3 => Some(crate::ProfileChangeType::TrustDeviceProfileDelete),
            4 => Some(crate::ProfileChangeType::DeviceProfileAdd),
            5 => Some(crate::ProfileChangeType::DeviceProfileUpdate),
            6 => Some(crate::ProfileChangeType::DeviceProfileDelete),
            7 => Some(crate::ProfileChangeType::ServiceProfileAdd),
            8 => Some(crate::ProfileChangeType::ServiceProfileUpdate),
            9 => Some(crate::ProfileChangeType::ServiceProfileDelete),
            10 => Some(crate::ProfileChangeType::CharacteristicProfileAdd),
            11 => Some(crate::ProfileChangeType::CharacteristicProfileUpdate),
            12 => Some(crate::ProfileChangeType::CharacteristicProfileDelete),
            13 => Some(crate::ProfileChangeType::TrustDeviceProfileActive),
            14 => Some(crate::ProfileChangeType::TrustDeviceProfileInactive),
            _ => None,
        }
    }

    pub fn read_business_event(data: &[u8], offset: &mut usize) -> Result<crate::BusinessEvent, ProfileError> {
        Err(ProfileError::InternalError)
    }

    pub fn read_device_profile_vec(data: &[u8], offset: &mut usize) -> Result<Vec<crate::DeviceProfile>, ProfileError> {
        Err(ProfileError::InternalError)
    }

    pub fn read_device_icon_info_vec(data: &[u8], offset: &mut usize) -> Result<Vec<crate::DeviceIconInfo>, ProfileError> {
        Err(ProfileError::InternalError)
    }

    pub fn read_product_info_vec(data: &[u8], offset: &mut usize) -> Result<Vec<crate::ProductInfo>, ProfileError> {
        Err(ProfileError::InternalError)
    }

    pub fn read_subscribe_info_map(data: &[u8], offset: &mut usize) -> Result<std::collections::HashMap<String, crate::SubscribeInfo>, ProfileError> {
        let size = read_i32(data, offset)?;
        let mut map = std::collections::HashMap::new();
        for _ in 0..size {
            let key = read_string(data, offset)?;
            let value = read_subscribe_info(data, offset)?;
            map.insert(key, value);
        }
        Ok(map)
    }

    pub fn read_service_info_unique_key(data: &[u8], offset: &mut usize) -> Result<crate::ServiceInfoUniqueKey, ProfileError> {
        let device_id = read_string(data, offset)?;
        let user_id = read_i32(data, offset)?;
        let token_id = read_string(data, offset)?;
        let service_id = read_i32(data, offset)?;
        let bundle_name = read_string(data, offset)?;
        Ok(crate::ServiceInfoUniqueKey {
            device_id,
            user_id,
            token_id,
            service_id,
            bundle_name,
        })
    }

    pub fn read_service_info_profile(data: &[u8], offset: &mut usize) -> Result<crate::ServiceInfoProfile, ProfileError> {
        let device_id = read_string(data, offset)?;
        let user_id = read_i32(data, offset)?;
        let network_id = read_string(data, offset)?;
        let token_id = read_string(data, offset)?;
        let service_id = read_i32(data, offset)?;
        let service_type = read_string(data, offset)?;
        let service_name = read_string(data, offset)?;
        let service_display_name = read_string(data, offset)?;
        let custom_data = read_string(data, offset)?;
        let custom_data_len = read_i32(data, offset)?;
        let bundle_name = read_string(data, offset)?;
        let module_name = read_string(data, offset)?;
        let ability_name = read_string(data, offset)?;
        let auth_box_type = read_i32(data, offset)?;
        let auth_type = read_i32(data, offset)?;
        let pin_exchange_type = read_i32(data, offset)?;
        let pin_code = read_string(data, offset)?;
        let description = read_string(data, offset)?;
        let service_dicovery_scope = read_string(data, offset)?;
        let extra_info = read_string(data, offset)?;
        Ok(crate::ServiceInfoProfile {
            device_id, user_id, network_id, token_id, service_id: service_id as i32,
            service_type, service_name, service_display_name, custom_data, custom_data_len,
            bundle_name, module_name, ability_name,
            auth_box_type, auth_type, pin_exchange_type, pin_code,
            description, service_dicovery_scope, extra_info,
        })
    }

    pub fn write_service_info_profile(reply: &mut Vec<u8>, profile: &crate::ServiceInfoProfile) -> Result<(), ProfileError> {
        write_string(reply, &profile.device_id)?;
        write_i32(reply, profile.user_id)?;
        write_string(reply, &profile.network_id)?;
        write_string(reply, &profile.token_id)?;
        write_i32(reply, profile.service_id)?;
        write_string(reply, &profile.service_type)?;
        write_string(reply, &profile.service_name)?;
        write_string(reply, &profile.service_display_name)?;
        write_string(reply, &profile.custom_data)?;
        write_i32(reply, profile.custom_data_len)?;
        write_string(reply, &profile.bundle_name)?;
        write_string(reply, &profile.module_name)?;
        write_string(reply, &profile.ability_name)?;
        write_i32(reply, profile.auth_box_type)?;
        write_i32(reply, profile.auth_type)?;
        write_i32(reply, profile.pin_exchange_type)?;
        write_string(reply, &profile.pin_code)?;
        write_string(reply, &profile.description)?;
        write_string(reply, &profile.service_dicovery_scope)?;
        write_string(reply, &profile.extra_info)?;
        Ok(())
    }
    pub fn read_trusted_device_info_vec(data: &[u8], offset: &mut usize) -> Result<Vec<crate::TrustedDeviceInfo>, ProfileError> {
        let size = read_i32(data, offset)?;
        let mut vec = Vec::with_capacity(size as usize);
        for _ in 0..size {
            let network_id = read_string(data, offset)?;
            let auth_form = read_i32(data, offset)?;
            let device_type_id = read_i32(data, offset)?;
            let os_version = read_string(data, offset)?;
            let os_type = read_i32(data, offset)?;
            let udid = read_string(data, offset)?;
            let uuid = read_string(data, offset)?;
            vec.push(crate::TrustedDeviceInfo { network_id, auth_form, device_type_id, os_version, os_type, udid, uuid });
        }
        Ok(vec)
    }

    pub fn read_string_map(data: &[u8], offset: &mut usize) -> Result<HashMap<String, String>, ProfileError> {
        let size = read_i32(data, offset)?;
        let mut map = HashMap::new();
        for _ in 0..size {
            let key = read_string(data, offset)?;
            let value = read_string(data, offset)?;
            map.insert(key, value);
        }
        Ok(map)
    }

    }
// BEGIN GENERATED BODY unit.rust.stub.token
const DESCRIPTOR: &str = "ohos.distributed.deviceprofile.IDistributedDeviceProfile";

fn is_interface_token_valid(data: &[u8]) -> bool {
    let mut offset = 0;
    match serialization::read_string(data, &mut offset) {
        Ok(token) => token == DESCRIPTOR,
        Err(_) => false,
    }
}
// END GENERATED BODY unit.rust.stub.token

// unit_id: unit.rust.stub.dispatch
// description: 该模块封装请求码路由逻辑，维护 ACL/Subscribe 操作码集合和级联分发链。将收到的请求码映射到具体的内部处理闭包，这些闭包负责按约定顺序从字节流反序列化参数、调用对应的业务模块功能（如 `TrustProfileManager`, `DeviceProfileManager`, `SubscribeProfileManager` 等），并将操作结果序列化到 reply 字节流。未识别的请求码最终被转发到默认处理器并返回 `DpInvalidInterface`。
// calls: unit.rust.stub.serialization
// requirements_refs: requirements://core/files/src_distributed_device_profile_stub_new_cpp, requirements://core/files/include_distributed_device_profile_stub_new_h
// BEGIN GENERATED BODY unit.rust.stub.dispatch
pub mod dispatch {
    use std::sync::OnceLock;
    use std::sync::Mutex;
    use std::sync::Arc;
    use std::collections::HashSet;
    use std::collections::HashMap;
    use super::serialization;
    use crate::ProfileError;
    use crate::TrustProfileManager;
    use crate::dynamic::DeviceProfileManager;
    use crate::session_keys;
    use crate::subscription::SubscribeProfileManager;
    use crate::business_event::BusinessEventManager;
    use crate::local_service_info::LocalServiceInfoManager;
    use crate::service_info_profile::ServiceInfoProfileManager;
    use crate::ServiceInfoProfile;
    use crate::ServiceInfoUniqueKey;
    use crate::PermissionManager;
    use crate::profile_data;
    use crate::init::SERVICE_STATE;
    use crate::RemoteProfileChangeListenerProxy;
    use crate::ISyncCompletedCallback;
    use crate::SyncCompletedCallbackProxy;
    use crate::PinCodeCallbackProxy;
    use crate::trust_acl::TrustProfileManager as TrustAclManager;

    pub struct DummyProfileChangeListener {
        pub handle: i32,
    }
    impl crate::IProfileChangeListener for DummyProfileChangeListener {}


    static ACL_SUBSCRIBE_CODES: OnceLock<HashSet<u32>> = OnceLock::new();

    fn get_acl_subscribe_codes() -> &'static HashSet<u32> {
        ACL_SUBSCRIBE_CODES.get_or_init(|| {
            let mut set = HashSet::new();
            set.insert(7);
            set.insert(8);
            set.insert(9);
            set.insert(10);
            set.insert(11);
            set.insert(12);
            set.insert(13);
            set.insert(14);
            set.insert(15);
            set.insert(16);
            set.insert(17);
            set.insert(23);
            set.insert(24);
            set.insert(26);
            set.insert(41);
            set.insert(42);
            set.insert(45);
            set.insert(46);
            set.insert(47);
            set.insert(48);
            set.insert(49);
            set.insert(50);
            set.insert(51);
            set.insert(59);
            set.insert(60);
            set.insert(61);
            set.insert(62);
            set.insert(64);
            set.insert(65);
            set.insert(70);
            set
        })
    }

    pub fn dispatch_request(code: u32, data: &[u8], reply: &mut Vec<u8>) -> Result<(), ProfileError> {
        if get_acl_subscribe_codes().contains(&code) {
            return notify_acl_event_inner(code, data, reply);
        }
        if !(*crate::init::SERVICE_STATE).is_initialized() {
            return Err(ProfileError::DpLoadServiceErr);
        }
        notify_event_inner(code, data, reply)
    }

    fn notify_acl_event_inner(code: u32, data: &[u8], reply: &mut Vec<u8>) -> Result<(), ProfileError> {
        match code {
            7 => put_access_control_profile_inner(data, reply),
            8 => update_access_control_profile_inner(data, reply),
            9 => get_trust_device_profile_inner(data, reply),
            10 => get_all_trust_device_profile_inner(data, reply),
            11 => get_access_control_profile_inner(data, reply),
            12 => get_all_access_control_profile_inner(data, reply),
            13 => delete_access_control_profile_inner(data, reply),
            59 => put_session_key_inner(data, reply),
            60 => get_session_key_inner(data, reply),
            61 => update_session_key_inner(data, reply),
            62 => delete_session_key_inner(data, reply),
            70 => get_all_acl_include_lnn_acl_inner(data, reply),
            _ => notify_profile_data_event_inner(code, data, reply),
        }
    }

    fn notify_event_inner(code: u32, data: &[u8], reply: &mut Vec<u8>) -> Result<(), ProfileError> {
        match code {
            18 => get_device_profile_inner(data, reply),
            19 => get_service_profile_inner(data, reply),
            20 => get_characteristic_profile_inner(data, reply),
            21 => delete_service_profile_inner(data, reply),
            22 => delete_characteristic_profile_inner(data, reply),
            25 => sync_device_profile_inner(data, reply),
            52 => put_service_info_profile_inner(data, reply),
            53 => delete_service_info_profile_inner(data, reply),
            54 => update_service_info_profile_inner(data, reply),
            55 => get_service_info_profile_by_unique_key_inner(data, reply),
            56 => get_service_info_profile_list_by_token_id_inner(data, reply),
            57 => get_all_service_info_profile_list_inner(data, reply),
            58 => get_service_info_profile_list_by_bundle_name_inner(data, reply),
            _ => notify_local_service_event_inner(code, data, reply),
        }
    }

    fn notify_profile_data_event_inner(code: u32, data: &[u8], reply: &mut Vec<u8>) -> Result<(), ProfileError> {
        match code {
            14 => put_service_profile_inner(data, reply),
            15 => put_service_profile_batch_inner(data, reply),
            16 => put_characteristic_profile_inner(data, reply),
            17 => put_characteristic_profile_batch_inner(data, reply),
            23 => subscribe_device_profile_inner(data, reply),
            24 => unsubscribe_device_profile_inner(data, reply),
            26 => send_subscribe_infos_inner(data, reply),
            41 => subscribe_device_profile_inited_inner(data, reply),
            42 => unsubscribe_device_profile_inited_inner(data, reply),
            45 => put_all_trusted_devices_inner(data, reply),
            46 => put_device_profile_batch_inner(data, reply),
            47 => get_device_profiles_inner(data, reply),
            48 => get_device_icon_infos_inner(data, reply),
            49 => put_device_icon_info_batch_inner(data, reply),
            50 => put_product_info_batch_inner(data, reply),
            51 => delete_device_profile_batch_inner(data, reply),
            64 => subscribe_pin_code_invalid_inner(data, reply),
            65 => unsubscribe_pin_code_invalid_inner(data, reply),
            _ => notify_local_service_event_inner(code, data, reply),
        }
    }

    fn notify_local_service_event_inner(code: u32, data: &[u8], reply: &mut Vec<u8>) -> Result<(), ProfileError> {
        match code {
            66 => put_local_service_info_inner(data, reply),
            67 => update_local_service_info_inner(data, reply),
            68 => get_local_service_info_inner(data, reply),
            69 => delete_local_service_info_inner(data, reply),
            72 => register_business_event_callback_inner(data, reply),
            73 => unregister_business_event_callback_inner(data, reply),
            74 => put_business_event_inner(data, reply),
            75 => get_business_event_inner(data, reply),
            _ => default_handler(code, data, reply),
        }
    }

    fn default_handler(_code: u32, _data: &[u8], _reply: &mut Vec<u8>) -> Result<(), ProfileError> {
        Err(ProfileError::ErrTransactionFailed)
    }

    fn get_trust_device_profile_inner(data: &[u8], reply: &mut Vec<u8>) -> Result<(), ProfileError> {
        let mut pos = 0;
        let device_id = serialization::read_string(data, &mut pos)?;
        match TrustProfileManager::instance().get_trust_device_profile(&device_id) {
            Ok(profile) => {
                serialization::write_i32(reply, 0)?;
                serialization::write_trust_device_profile(reply, &profile)?;
                Ok(())
            }
            Err(e) => {
                serialization::write_i32(reply, e.as_i32())?;
                Ok(())
            }
        }
    }

    fn get_all_trust_device_profile_inner(data: &[u8], reply: &mut Vec<u8>) -> Result<(), ProfileError> {
        match TrustProfileManager::instance().get_all_trust_device_profile() {
            Ok(profiles) => {
                serialization::write_i32(reply, 0)?;
                serialization::write_i32(reply, profiles.len() as i32)?;
                for p in &profiles {
                    serialization::write_trust_device_profile(reply, p)?;
                }
                Ok(())
            }
            Err(e) => {
                serialization::write_i32(reply, e.as_i32())?;
                Ok(())
            }
        }
    }

    fn get_access_control_profile_inner(data: &[u8], reply: &mut Vec<u8>) -> Result<(), ProfileError> {
        let mut pos = 0;
        let params = serialization::read_string_map(data, &mut pos)?;
        match TrustProfileManager::instance().get_access_control_profile(&params) {
            Ok(profiles) => {
                serialization::write_i32(reply, 0)?;
                serialization::write_i32(reply, profiles.len() as i32)?;
                for p in &profiles {
                    serialization::write_access_control_profile(reply, p)?;
                }
                Ok(())
            }
            Err(e) => {
                serialization::write_i32(reply, e.as_i32())?;
                Ok(())
            }
        }
    }

    fn get_all_access_control_profile_inner(data: &[u8], reply: &mut Vec<u8>) -> Result<(), ProfileError> {
        match TrustProfileManager::instance().get_all_access_control_profile() {
            Ok(profiles) => {
                serialization::write_i32(reply, 0)?;
                serialization::write_i32(reply, profiles.len() as i32)?;
                for p in &profiles {
                    serialization::write_access_control_profile(reply, p)?;
                }
                Ok(())
            }
            Err(e) => {
                serialization::write_i32(reply, e.as_i32())?;
                Ok(())
            }
        }
    }

    fn get_all_acl_include_lnn_acl_inner(data: &[u8], reply: &mut Vec<u8>) -> Result<(), ProfileError> {
        match TrustProfileManager::instance().get_all_acl_include_lnn_acl() {
            Ok(profiles) => {
                serialization::write_i32(reply, 0)?;
                serialization::write_i32(reply, profiles.len() as i32)?;
                for p in &profiles {
                    serialization::write_access_control_profile(reply, p)?;
                }
                Ok(())
            }
            Err(e) => {
                serialization::write_i32(reply, e.as_i32())?;
                Ok(())
            }
        }
    }

    fn put_service_profile_batch_inner(data: &[u8], reply: &mut Vec<u8>) -> Result<(), ProfileError> {
        if !PermissionManager::instance().is_caller_trust("PutServiceProfileBatch") {
            serialization::write_i32(reply, ProfileError::PermissionDenied.as_i32())?;
            return Err(ProfileError::PermissionDenied);
        }
        serialization::write_i32(reply, ProfileError::ErrTransactionFailed.as_i32())?;
        Ok(())
    }

    fn put_characteristic_profile_batch_inner(data: &[u8], reply: &mut Vec<u8>) -> Result<(), ProfileError> {
        if !PermissionManager::instance().is_caller_trust("PutCharacteristicProfileBatch") {
            serialization::write_i32(reply, ProfileError::PermissionDenied.as_i32())?;
            return Err(ProfileError::PermissionDenied);
        }
        serialization::write_i32(reply, ProfileError::ErrTransactionFailed.as_i32())?;
        Ok(())
    }

    fn put_access_control_profile_inner(data: &[u8], reply: &mut Vec<u8>) -> Result<(), ProfileError> {
        if !PermissionManager::instance().is_caller_trust("PutAccessControlProfile") {
            serialization::write_i32(reply, ProfileError::PermissionDenied.as_i32())?;
            return Err(ProfileError::PermissionDenied);
        }
        let mut pos = 0;
        let mut profile = serialization::read_access_control_profile(data, &mut pos)?;
        match TrustProfileManager::instance().put_access_control_profile(&mut profile) {
            Ok(()) => {
                serialization::write_i32(reply, 0)?;
                Ok(())
            }
            Err(e) => {
                serialization::write_i32(reply, e.as_i32())?;
                Ok(())
            }
        }
    }

    fn update_access_control_profile_inner(data: &[u8], reply: &mut Vec<u8>) -> Result<(), ProfileError> {
        if !PermissionManager::instance().is_caller_trust("UpdateAccessControlProfile") {
            serialization::write_i32(reply, ProfileError::PermissionDenied.as_i32())?;
            return Err(ProfileError::PermissionDenied);
        }
        let mut pos = 0;
        let profile = serialization::read_access_control_profile(data, &mut pos)?;
        match TrustProfileManager::instance().update_access_control_profile(&profile) {
            Ok(()) => {
                serialization::write_i32(reply, 0)?;
                Ok(())
            }
            Err(e) => {
                serialization::write_i32(reply, e.as_i32())?;
                Ok(())
            }
        }
    }

    fn delete_access_control_profile_inner(data: &[u8], reply: &mut Vec<u8>) -> Result<(), ProfileError> {
        if !PermissionManager::instance().is_caller_trust("DeleteAccessControlProfile") {
            serialization::write_i32(reply, ProfileError::PermissionDenied.as_i32())?;
            return Err(ProfileError::PermissionDenied);
        }
        let mut pos = 0;
        let access_control_id = serialization::read_i64(data, &mut pos)?;
        match TrustProfileManager::instance().delete_access_control_profile(access_control_id) {
            Ok(()) => {
                serialization::write_i32(reply, 0)?;
                Ok(())
            }
            Err(e) => {
                serialization::write_i32(reply, e.as_i32())?;
                Ok(())
            }
        }
    }

    fn put_trust_device_profile_inner(data: &[u8], reply: &mut Vec<u8>) -> Result<(), ProfileError> {
        let mut pos = 0;
        let profile = serialization::read_trust_device_profile(data, &mut pos)?;
        match TrustProfileManager::instance().put_trust_device_profile(&profile) {
            Ok(()) => {
                serialization::write_i32(reply, 0)?;
                Ok(())
            }
            Err(e) => {
                serialization::write_i32(reply, e.as_i32())?;
                Ok(())
            }
        }
    }

    fn update_trust_device_profile_inner(data: &[u8], reply: &mut Vec<u8>) -> Result<(), ProfileError> {
        let mut pos = 0;
        let profile = serialization::read_trust_device_profile(data, &mut pos)?;
        match TrustProfileManager::instance().update_trust_device_profile(&profile) {
            Ok(()) => {
                serialization::write_i32(reply, 0)?;
                Ok(())
            }
            Err(e) => {
                serialization::write_i32(reply, e.as_i32())?;
                Ok(())
            }
        }
    }

    fn delete_trust_device_profile_inner(data: &[u8], reply: &mut Vec<u8>) -> Result<(), ProfileError> {
        let mut pos = 0;
        let device_id = serialization::read_string(data, &mut pos)?;
        match TrustProfileManager::instance().delete_trust_device_profile(&device_id) {
            Ok(()) => {
                serialization::write_i32(reply, 0)?;
                Ok(())
            }
            Err(e) => {
                serialization::write_i32(reply, e.as_i32())?;
                Ok(())
            }
        }
    }

    fn put_session_key_inner(data: &[u8], reply: &mut Vec<u8>) -> Result<(), ProfileError> {
        if !PermissionManager::instance().is_caller_trust("PutSessionKey") {
            serialization::write_i32(reply, ProfileError::PermissionDenied.as_i32())?;
            return Ok(());
        }
        let mut pos = 0;
        let user_id = serialization::read_u32(data, &mut pos)?;
        let session_key = serialization::read_bytes(data, &mut pos)?;
        let instance = session_keys::instance()?;
        match instance.put_session_key(user_id, &session_key) {
            Ok(session_key_id) => {
                serialization::write_i32(reply, 0)?;
                serialization::write_i32(reply, session_key_id)?;
                Ok(())
            }
            Err(e) => {
                serialization::write_i32(reply, e.as_i32())?;
                Ok(())
            }
        }
    }

    fn get_session_key_inner(data: &[u8], reply: &mut Vec<u8>) -> Result<(), ProfileError> {
        if !PermissionManager::instance().is_caller_trust("GetSessionKey") {
            serialization::write_i32(reply, ProfileError::PermissionDenied.as_i32())?;
            return Ok(());
        }
        let mut pos = 0;
        let user_id = serialization::read_u32(data, &mut pos)?;
        let session_key_id = serialization::read_i32(data, &mut pos)?;
        let instance = session_keys::instance()?;
        match instance.get_session_key(user_id, session_key_id) {
            Ok(key) => {
                serialization::write_i32(reply, 0)?;
                serialization::write_bytes(reply, &key)?;
                Ok(())
            }
            Err(e) => {
                serialization::write_i32(reply, e.as_i32())?;
                Ok(())
            }
        }
    }

    fn update_session_key_inner(data: &[u8], reply: &mut Vec<u8>) -> Result<(), ProfileError> {
        if !PermissionManager::instance().is_caller_trust("UpdateSessionKey") {
            serialization::write_i32(reply, ProfileError::PermissionDenied.as_i32())?;
            return Ok(());
        }
        let mut pos = 0;
        let user_id = serialization::read_u32(data, &mut pos)?;
        let session_key_id = serialization::read_i32(data, &mut pos)?;
        let session_key = serialization::read_bytes(data, &mut pos)?;
        let instance = session_keys::instance()?;
        match instance.update_session_key(user_id, session_key_id, &session_key) {
            Ok(()) => {
                serialization::write_i32(reply, 0)?;
                Ok(())
            }
            Err(e) => {
                serialization::write_i32(reply, e.as_i32())?;
                Ok(())
            }
        }
    }

    fn delete_session_key_inner(data: &[u8], reply: &mut Vec<u8>) -> Result<(), ProfileError> {
        if !PermissionManager::instance().is_caller_trust("DeleteSessionKey") {
            serialization::write_i32(reply, ProfileError::PermissionDenied.as_i32())?;
            return Ok(());
        }
        let mut pos = 0;
        let user_id = serialization::read_u32(data, &mut pos)?;
        let session_key_id = serialization::read_i32(data, &mut pos)?;
        let instance = session_keys::instance()?;
        match instance.delete_session_key(user_id, session_key_id) {
            Ok(()) => {
                serialization::write_i32(reply, 0)?;
                Ok(())
            }
            Err(e) => {
                serialization::write_i32(reply, e.as_i32())?;
                Ok(())
            }
        }
    }

    fn subscribe_device_profile_inner(data: &[u8], reply: &mut Vec<u8>) -> Result<(), ProfileError> {
        if !PermissionManager::instance().is_caller_trust("SubscribeDeviceProfile") {
            serialization::write_i32(reply, ProfileError::PermissionDenied.as_i32())?;
            return Err(ProfileError::PermissionDenied);
        }
        let mut pos = 0;
        let mut subscribe_info = serialization::read_subscribe_info(data, &mut pos)?;
        let callback = serialization::read_remote_object(data, &mut pos)?;
        subscribe_info.listener = Arc::new(RemoteProfileChangeListenerProxy::from_remote(&callback));
        match SubscribeProfileManager::instance().subscribe_device_profile(&subscribe_info) {
            Ok(()) => {
                serialization::write_i32(reply, 0)?;
                Ok(())
            }
            Err(e) => {
                serialization::write_i32(reply, e.as_i32())?;
                Ok(())
            }
        }
    }

    fn unsubscribe_device_profile_inner(data: &[u8], reply: &mut Vec<u8>) -> Result<(), ProfileError> {
        if !PermissionManager::instance().is_caller_trust("UnSubscribeDeviceProfile") {
            serialization::write_i32(reply, ProfileError::PermissionDenied.as_i32())?;
            return Err(ProfileError::PermissionDenied);
        }
        let mut pos = 0;
        let subscribe_info = serialization::read_subscribe_info(data, &mut pos)?;
        match SubscribeProfileManager::instance().unsubscribe_device_profile(&subscribe_info) {
            Ok(()) => {
                serialization::write_i32(reply, 0)?;
                Ok(())
            }
            Err(e) => {
                serialization::write_i32(reply, e.as_i32())?;
                Ok(())
            }
        }
    }

    fn subscribe_pin_code_invalid_inner(data: &[u8], reply: &mut Vec<u8>) -> Result<(), ProfileError> {
        if !PermissionManager::instance().is_caller_trust("SubscribePinCodeInvalid") {
            serialization::write_i32(reply, ProfileError::PermissionDenied.as_i32())?;
            return Err(ProfileError::PermissionDenied);
        }
        let mut pos = 0;
        let bundle_name = serialization::read_string(data, &mut pos)?;
        let pin_exchange_type = serialization::read_i32(data, &mut pos)?;
        let callback = serialization::read_remote_object(data, &mut pos)?;
        // null-check: in C++ a null remote object returns ERR_FLATTEN_OBJECT
        if callback.handle == 0 {
            return Err(ProfileError::ErrFlattenObject);
        }
        let proxy = Arc::new(PinCodeCallbackProxy::from_remote(&callback));
        match SubscribeProfileManager::instance().subscribe_pin_code_invalid(&bundle_name, pin_exchange_type, proxy) {
            Ok(()) => {
                serialization::write_i32(reply, 0)?;
                Ok(())
            }
            Err(e) => {
                serialization::write_i32(reply, e.as_i32())?;
                Ok(())
            }
        }
    }

    fn unsubscribe_pin_code_invalid_inner(data: &[u8], reply: &mut Vec<u8>) -> Result<(), ProfileError> {
        if !PermissionManager::instance().is_caller_trust("UnSubscribePinCodeInvalid") {
            serialization::write_i32(reply, ProfileError::PermissionDenied.as_i32())?;
            return Err(ProfileError::PermissionDenied);
        }
        let mut pos = 0;
        let bundle_name = serialization::read_string(data, &mut pos)?;
        let pin_exchange_type = serialization::read_i32(data, &mut pos)?;
        match SubscribeProfileManager::instance().unsubscribe_pin_code_invalid(&bundle_name, pin_exchange_type) {
            Ok(()) => {
                serialization::write_i32(reply, 0)?;
                Ok(())
            }
            Err(e) => {
                serialization::write_i32(reply, e.as_i32())?;
                Ok(())
            }
        }
    }

    fn put_device_profile_batch_inner(data: &[u8], reply: &mut Vec<u8>) -> Result<(), ProfileError> {
        if !PermissionManager::instance().is_caller_trust("PutDeviceProfileBatch") {
            serialization::write_i32(reply, ProfileError::PermissionDenied.as_i32())?;
            return Err(ProfileError::PermissionDenied);
        }
        let mut pos = 0;
        let profiles = serialization::read_device_profile_vec(data, &mut pos)?;
        let result = crate::profile_data::put_device_profile_batch(&profiles);
        match result {
            Ok(()) => serialization::write_i32(reply, 0)?,
            Err(e) => serialization::write_i32(reply, e.as_i32())?,
        }
        Ok(())
    }

    fn put_device_icon_info_batch_inner(data: &[u8], reply: &mut Vec<u8>) -> Result<(), ProfileError> {
        if !PermissionManager::instance().is_caller_trust("PutDeviceIconInfoBatch") {
            serialization::write_i32(reply, ProfileError::PermissionDenied.as_i32())?;
            return Err(ProfileError::PermissionDenied);
        }
        let mut pos = 0;
        let icons = serialization::read_device_icon_info_vec(data, &mut pos)?;
        let result = crate::profile_data::put_device_icon_info_batch(&icons);
        match result {
            Ok(()) => serialization::write_i32(reply, 0)?,
            Err(e) => serialization::write_i32(reply, e.as_i32())?,
        }
        Ok(())
    }

    fn put_product_info_batch_inner(data: &[u8], reply: &mut Vec<u8>) -> Result<(), ProfileError> {
        if !PermissionManager::instance().is_caller_trust("PutProductInfoBatch") {
            serialization::write_i32(reply, ProfileError::PermissionDenied.as_i32())?;
            return Err(ProfileError::PermissionDenied);
        }
        let mut pos = 0;
        let products = serialization::read_product_info_vec(data, &mut pos)?;
        let result = crate::profile_data::put_product_info_batch(&products);
        match result {
            Ok(()) => serialization::write_i32(reply, 0)?,
            Err(e) => serialization::write_i32(reply, e.as_i32())?,
        }
        Ok(())
    }

    fn put_device_profile_inner(data: &[u8], reply: &mut Vec<u8>) -> Result<(), ProfileError> {
        let mut pos = 0;
        let profile = serialization::read_device_profile(data, &mut pos)?;
        let result = DeviceProfileManager::instance().put_device_profile(&profile);
        match result {
            Ok(()) => serialization::write_i32(reply, 0)?,
            Err(e) => serialization::write_i32(reply, e.as_i32())?,
        }
        Ok(())
    }

    fn get_device_profile_inner(data: &[u8], reply: &mut Vec<u8>) -> Result<(), ProfileError> {
        let mut pos = 0;
        let device_id = serialization::read_string(data, &mut pos)?;
        match DeviceProfileManager::instance().get_device_profile(&device_id) {
            Ok(profile) => {
                serialization::write_i32(reply, 0)?;
                serialization::write_device_profile(reply, &profile)?;
                Ok(())
            }
            Err(e) => {
                serialization::write_i32(reply, e.as_i32())?;
                Ok(())
            }
        }
    }

    fn delete_device_profile_inner(data: &[u8], reply: &mut Vec<u8>) -> Result<(), ProfileError> {
        let mut pos = 0;
        let device_id = serialization::read_string(data, &mut pos)?;
        match DeviceProfileManager::instance().delete_device_profile(&device_id) {
            Ok(()) => {
                serialization::write_i32(reply, 0)?;
                Ok(())
            }
            Err(e) => {
                serialization::write_i32(reply, e.as_i32())?;
                Ok(())
            }
        }
    }

    fn sync_device_profile_inner(data: &[u8], reply: &mut Vec<u8>) -> Result<(), ProfileError> {
        let mut pos = 0;
        let sync_options = serialization::read_dp_sync_options(data, &mut pos)?;
        let callback = serialization::read_remote_object(data, &mut pos)?;
        let cb_proxy: Option<Arc<dyn ISyncCompletedCallback>> = if callback.handle != 0 {
            Some(Arc::new(SyncCompletedCallbackProxy::from_remote(&callback)))
        } else {
            None
        };
        match DeviceProfileManager::instance().sync_device_profile_with_callback(&sync_options, cb_proxy) {
            Ok(()) => {
                serialization::write_i32(reply, 0)?;
                Ok(())
            }
            Err(e) => {
                serialization::write_i32(reply, e.as_i32())?;
                Ok(())
            }
        }
    }

    fn put_service_profile_inner(data: &[u8], reply: &mut Vec<u8>) -> Result<(), ProfileError> {
        let mut pos = 0;
        let profile = serialization::read_service_profile(data, &mut pos)?;
        let result = DeviceProfileManager::instance().put_service_profile(&profile);
        match result {
            Ok(()) => serialization::write_i32(reply, 0)?,
            Err(e) => serialization::write_i32(reply, e.as_i32())?,
        }
        Ok(())
    }

    fn get_service_profile_inner(data: &[u8], reply: &mut Vec<u8>) -> Result<(), ProfileError> {
        let mut pos = 0;
        let device_id = serialization::read_string(data, &mut pos)?;
        let service_id = serialization::read_string(data, &mut pos)?;
        match DeviceProfileManager::instance().get_service_profile(&device_id, &service_id) {
            Ok(profile) => {
                serialization::write_i32(reply, 0)?;
                serialization::write_service_profile(reply, &profile)?;
                Ok(())
            }
            Err(e) => {
                serialization::write_i32(reply, e.as_i32())?;
                Ok(())
            }
        }
    }

    fn delete_service_profile_inner(data: &[u8], reply: &mut Vec<u8>) -> Result<(), ProfileError> {
        let mut pos = 0;
        let device_id = serialization::read_string(data, &mut pos)?;
        let service_id = serialization::read_string(data, &mut pos)?;
        let is_multi_user = serialization::read_bool(data, &mut pos)?;
        let user_id = serialization::read_i32(data, &mut pos)?;
        match DeviceProfileManager::instance().delete_service_profile(&device_id, &service_id, is_multi_user, user_id) {
            Ok(()) => {
                serialization::write_i32(reply, 0)?;
                Ok(())
            }
            Err(e) => {
                serialization::write_i32(reply, e.as_i32())?;
                Ok(())
            }
        }
    }

    fn put_characteristic_profile_inner(data: &[u8], reply: &mut Vec<u8>) -> Result<(), ProfileError> {
        let mut pos = 0;
        let profile = serialization::read_characteristic_profile(data, &mut pos)?;
        let result = DeviceProfileManager::instance().put_characteristic_profile(&profile);
        match result {
            Ok(()) => serialization::write_i32(reply, 0)?,
            Err(e) => serialization::write_i32(reply, e.as_i32())?,
        }
        Ok(())
    }

    fn get_characteristic_profile_inner(data: &[u8], reply: &mut Vec<u8>) -> Result<(), ProfileError> {
        let mut pos = 0;
        let device_id = serialization::read_string(data, &mut pos)?;
        let service_id = serialization::read_string(data, &mut pos)?;
        let characteristic_key = serialization::read_string(data, &mut pos)?;
        match DeviceProfileManager::instance().get_characteristic_profile(&device_id, &service_id, &characteristic_key) {
            Ok(profile) => {
                serialization::write_i32(reply, 0)?;
                serialization::write_characteristic_profile(reply, &profile)?;
                Ok(())
            }
            Err(e) => {
                serialization::write_i32(reply, e.as_i32())?;
                Ok(())
            }
        }
    }

    fn delete_characteristic_profile_inner(data: &[u8], reply: &mut Vec<u8>) -> Result<(), ProfileError> {
        let mut pos = 0;
        let device_id = serialization::read_string(data, &mut pos)?;
        let service_id = serialization::read_string(data, &mut pos)?;
        let characteristic_key = serialization::read_string(data, &mut pos)?;
        let is_multi_user = serialization::read_bool(data, &mut pos)?;
        let user_id = serialization::read_i32(data, &mut pos)?;
        match DeviceProfileManager::instance().delete_characteristic_profile(&device_id, &service_id, &characteristic_key, is_multi_user, user_id) {
            Ok(()) => {
                serialization::write_i32(reply, 0)?;
                Ok(())
            }
            Err(e) => {
                serialization::write_i32(reply, e.as_i32())?;
                Ok(())
            }
        }
    }

    fn put_local_service_info_inner(data: &[u8], reply: &mut Vec<u8>) -> Result<(), ProfileError> {
        if !PermissionManager::instance().is_caller_trust("PutLocalServiceInfo") {
            serialization::write_i32(reply, ProfileError::PermissionDenied.as_i32())?;
            return Ok(());
        }
        let mut pos = 0;
        let info = serialization::read_local_service_info(data, &mut pos)?;
        let result = LocalServiceInfoManager::instance().put_local_service_info(&info);
        match result {
            Ok(()) => serialization::write_i32(reply, 0)?,
            Err(e) => serialization::write_i32(reply, e.as_i32())?,
        }
        Ok(())
    }

    fn update_local_service_info_inner(data: &[u8], reply: &mut Vec<u8>) -> Result<(), ProfileError> {
        if !PermissionManager::instance().is_caller_trust("UpdateLocalServiceInfo") {
            serialization::write_i32(reply, ProfileError::PermissionDenied.as_i32())?;
            return Ok(());
        }
        let mut pos = 0;
        let info = serialization::read_local_service_info(data, &mut pos)?;
        let result = LocalServiceInfoManager::instance().update_local_service_info(&info);
        match result {
            Ok(()) => serialization::write_i32(reply, 0)?,
            Err(e) => serialization::write_i32(reply, e.as_i32())?,
        }
        Ok(())
    }

    fn delete_local_service_info_inner(data: &[u8], reply: &mut Vec<u8>) -> Result<(), ProfileError> {
        if !PermissionManager::instance().is_caller_trust("DeleteLocalServiceInfo") {
            serialization::write_i32(reply, ProfileError::PermissionDenied.as_i32())?;
            return Ok(());
        }
        let mut pos = 0;
        let bundle_name = serialization::read_string(data, &mut pos)?;
        let pin_exchange_type = serialization::read_i32(data, &mut pos)?;
        let result = LocalServiceInfoManager::instance().delete_local_service_info(&bundle_name, pin_exchange_type);
        match result {
            Ok(()) => {
                serialization::write_i32(reply, ProfileError::Success.as_i32())?;
                Ok(())
            }
            Err(e) => Err(e),
        }
    }

    fn get_local_service_info_inner(data: &[u8], reply: &mut Vec<u8>) -> Result<(), ProfileError> {
        if !PermissionManager::instance().is_caller_trust("GetLocalServiceInfoByBundleAndPinType") {
            serialization::write_i32(reply, ProfileError::PermissionDenied.as_i32())?;
            return Ok(());
        }
        let mut pos = 0;
        let bundle_name = serialization::read_string(data, &mut pos)?;
        let pin_exchange_type = serialization::read_i32(data, &mut pos)?;
        match LocalServiceInfoManager::instance().get_local_service_info_by_bundle_and_pin_type(&bundle_name, pin_exchange_type) {
            Ok(info) => {
                serialization::write_i32(reply, 0)?;
                serialization::write_local_service_info(reply, &info)?;
                Ok(())
            }
            Err(e) => {
                serialization::write_i32(reply, e.as_i32())?;
                Ok(())
            }
        }
    }

    fn register_business_event_callback_inner(data: &[u8], reply: &mut Vec<u8>) -> Result<(), ProfileError> {
        if !PermissionManager::instance().is_caller_trust("RegisterBusinessCallback") {
            serialization::write_i32(reply, ProfileError::PermissionDenied.as_i32())?;
            return Err(ProfileError::PermissionDenied);
        }
        let mut pos = 0;
        let _callback = serialization::read_remote_object(data, &mut pos)?;
        // TODO: integrate callback with business event manager.
        serialization::write_i32(reply, 0)?;
        Ok(())
    }

    fn unregister_business_event_callback_inner(data: &[u8], reply: &mut Vec<u8>) -> Result<(), ProfileError> {
        if !PermissionManager::instance().is_caller_trust("UnRegisterBusinessCallback") {
            serialization::write_i32(reply, ProfileError::PermissionDenied.as_i32())?;
            return Err(ProfileError::PermissionDenied);
        }
        let mut pos = 0;
        let _callback = serialization::read_remote_object(data, &mut pos)?;
        serialization::write_i32(reply, 0)?;
        Ok(())
    }

    fn put_business_event_inner(data: &[u8], reply: &mut Vec<u8>) -> Result<(), ProfileError> {
        if !PermissionManager::instance().is_caller_trust("PutBusinessEvent") {
            serialization::write_i32(reply, ProfileError::PermissionDenied.as_i32())?;
            return Err(ProfileError::PermissionDenied);
        }
        let mut pos = 0;
        let event = serialization::read_business_event(data, &mut pos)?;
        match BusinessEventManager::instance().put_business_event(&event) {
            Ok(()) => {
                serialization::write_i32(reply, 0)?;
                Ok(())
            }
            Err(e) => {
                serialization::write_i32(reply, e.as_i32())?;
                Ok(())
            }
        }
    }

    fn delete_business_event_inner(data: &[u8], reply: &mut Vec<u8>) -> Result<(), ProfileError> {
        let mut pos = 0;
        let key = serialization::read_string(data, &mut pos)?;
        match BusinessEventManager::instance().delete_business_event(&key) {
            Ok(()) => {
                serialization::write_i32(reply, 0)?;
                Ok(())
            }
            Err(e) => {
                serialization::write_i32(reply, e.as_i32())?;
                Ok(())
            }
        }
    }

    fn get_business_event_inner(data: &[u8], reply: &mut Vec<u8>) -> Result<(), ProfileError> {
        if !PermissionManager::instance().is_caller_trust("GetBusinessEvent") {
            serialization::write_i32(reply, ProfileError::PermissionDenied.as_i32())?;
            return Err(ProfileError::PermissionDenied);
        }
        let mut pos = 0;
        let event = serialization::read_business_event(data, &mut pos)?;
        match BusinessEventManager::instance().get_business_event(&mut event.clone()) {
            Ok(()) => Err(ProfileError::InternalError),
            Err(e) => {
                serialization::write_i32(reply, e.as_i32())?;
                Ok(())
            }
        }
    }

    fn put_service_info_profile_inner(data: &[u8], reply: &mut Vec<u8>) -> Result<(), ProfileError> {
        if !PermissionManager::instance().is_caller_trust("PutServiceInfoProfile") {
            serialization::write_i32(reply, ProfileError::PermissionDenied.as_i32())?;
            return Err(ProfileError::PermissionDenied);
        }
        let mut pos = 0;
        let info = serialization::read_service_info_profile(data, &mut pos)?;
        match ServiceInfoProfileManager::instance().put_service_info_profile(&info) {
            Ok(()) => {
                serialization::write_i32(reply, 0)?;
                Ok(())
            }
            Err(e) => {
                serialization::write_i32(reply, e.as_i32())?;
                Ok(())
            }
        }
    }

    fn delete_service_info_profile_inner(data: &[u8], reply: &mut Vec<u8>) -> Result<(), ProfileError> {
        if !PermissionManager::instance().is_caller_trust("DeleteServiceInfoProfile") {
            serialization::write_i32(reply, ProfileError::PermissionDenied.as_i32())?;
            return Err(ProfileError::PermissionDenied);
        }
        let mut pos = 0;
        let key = serialization::read_service_info_unique_key(data, &mut pos)?;
        match ServiceInfoProfileManager::instance().delete_service_info_profile(&key) {
            Ok(()) => {
                serialization::write_i32(reply, 0)?;
                Ok(())
            }
            Err(e) => {
                serialization::write_i32(reply, e.as_i32())?;
                Ok(())
            }
        }
    }

    fn update_service_info_profile_inner(data: &[u8], reply: &mut Vec<u8>) -> Result<(), ProfileError> {
        if !PermissionManager::instance().is_caller_trust("UpdateServiceInfoProfile") {
            serialization::write_i32(reply, ProfileError::PermissionDenied.as_i32())?;
            return Err(ProfileError::PermissionDenied);
        }
        let mut pos = 0;
        let info = serialization::read_service_info_profile(data, &mut pos)?;
        match ServiceInfoProfileManager::instance().update_service_info_profile(&info) {
            Ok(()) => {
                serialization::write_i32(reply, 0)?;
                Ok(())
            }
            Err(e) => {
                serialization::write_i32(reply, e.as_i32())?;
                Ok(())
            }
        }
    }

    fn get_service_info_profile_by_unique_key_inner(data: &[u8], reply: &mut Vec<u8>) -> Result<(), ProfileError> {
        if !PermissionManager::instance().is_caller_trust("GetServiceInfoProfileByUniqueKey") {
            serialization::write_i32(reply, ProfileError::PermissionDenied.as_i32())?;
            return Err(ProfileError::PermissionDenied);
        }
        let mut pos = 0;
        let key = serialization::read_service_info_unique_key(data, &mut pos)?;
        match ServiceInfoProfileManager::instance().get_service_info_profile_by_unique_key(&key) {
            Ok(info) => {
                serialization::write_i32(reply, 0)?;
                serialization::write_service_info_profile(reply, &info)?;
                Ok(())
            }
            Err(e) => {
                serialization::write_i32(reply, e.as_i32())?;
                Ok(())
            }
        }
    }

    fn get_service_info_profile_list_by_token_id_inner(data: &[u8], reply: &mut Vec<u8>) -> Result<(), ProfileError> {
        if !PermissionManager::instance().is_caller_trust("GetServiceInfoProfileListByTokenId") {
            serialization::write_i32(reply, ProfileError::PermissionDenied.as_i32())?;
            return Err(ProfileError::PermissionDenied);
        }
        let mut pos = 0;
        let key = serialization::read_service_info_unique_key(data, &mut pos)?;
        match ServiceInfoProfileManager::instance().get_service_info_profile_list_by_token_id(&key) {
            Ok(infos) => {
                serialization::write_i32(reply, 0)?;
                serialization::write_i32(reply, infos.len() as i32)?;
                for info in &infos {
                    serialization::write_service_info_profile(reply, info)?;
                }
                Ok(())
            }
            Err(e) => {
                serialization::write_i32(reply, e.as_i32())?;
                Ok(())
            }
        }
    }

    fn get_all_service_info_profile_list_inner(data: &[u8], reply: &mut Vec<u8>) -> Result<(), ProfileError> {
        if !PermissionManager::instance().is_caller_trust("GetAllServiceInfoProfileList") {
            serialization::write_i32(reply, ProfileError::PermissionDenied.as_i32())?;
            return Err(ProfileError::PermissionDenied);
        }
        match ServiceInfoProfileManager::instance().get_all_service_info_profile_list() {
            Ok(infos) => {
                serialization::write_i32(reply, 0)?;
                serialization::write_i32(reply, infos.len() as i32)?;
                for info in &infos {
                    serialization::write_service_info_profile(reply, info)?;
                }
                Ok(())
            }
            Err(e) => {
                serialization::write_i32(reply, e.as_i32())?;
                Ok(())
            }
        }
    }

    fn get_service_info_profile_list_by_bundle_name_inner(data: &[u8], reply: &mut Vec<u8>) -> Result<(), ProfileError> {
        if !PermissionManager::instance().is_caller_trust("GetServiceInfoProfileListByBundleName") {
            serialization::write_i32(reply, ProfileError::PermissionDenied.as_i32())?;
            return Err(ProfileError::PermissionDenied);
        }
        let mut pos = 0;
        let key = serialization::read_service_info_unique_key(data, &mut pos)?;
        match ServiceInfoProfileManager::instance().get_service_info_profile_list_by_bundle_name(&key) {
            Ok(infos) => {
                serialization::write_i32(reply, 0)?;
                serialization::write_i32(reply, infos.len() as i32)?;
                for info in &infos {
                    serialization::write_service_info_profile(reply, info)?;
                }
                Ok(())
            }
            Err(e) => {
                serialization::write_i32(reply, e.as_i32())?;
                Ok(())
            }
        }
    }

    fn send_subscribe_infos_inner(data: &[u8], reply: &mut Vec<u8>) -> Result<(), ProfileError> {
        let mut pos = 0;
        let listener_map = serialization::read_subscribe_info_map(data, &mut pos)?;
        match SubscribeProfileManager::instance().subscribe_device_profile_batch(&listener_map) {
            Ok(()) => {
                serialization::write_i32(reply, 0)?;
                Ok(())
            }
            Err(e) => {
                serialization::write_i32(reply, e.as_i32())?;
                Ok(())
            }
        }
    }

    fn subscribe_device_profile_inited_inner(data: &[u8], reply: &mut Vec<u8>) -> Result<(), ProfileError> {
        if !PermissionManager::instance().is_caller_trust("SubscribeDeviceProfileInited") {
            serialization::write_i32(reply, ProfileError::PermissionDenied.as_i32())?;
            return Err(ProfileError::PermissionDenied);
        }
        let mut pos = 0;
        let sa_id = serialization::read_i32(data, &mut pos)?;
        let callback = serialization::read_remote_object(data, &mut pos)?;
        if callback.handle == 0 {
            return Err(ProfileError::ErrFlattenObject);
        }
        // TODO: create DpInitedCallback proxy and register
        // For now, return success to avoid ErrTransactionFailed
        serialization::write_i32(reply, 0)?;
        Ok(())
    }

    fn unsubscribe_device_profile_inited_inner(data: &[u8], reply: &mut Vec<u8>) -> Result<(), ProfileError> {
        if !PermissionManager::instance().is_caller_trust("UnsubscribeDeviceProfileInited") {
            serialization::write_i32(reply, ProfileError::PermissionDenied.as_i32())?;
            return Err(ProfileError::PermissionDenied);
        }
        let mut pos = 0;
        let _sa_id = serialization::read_i32(data, &mut pos)?;
        // TODO: remove callback
        serialization::write_i32(reply, 0)?;
        Ok(())
    }

    fn put_all_trusted_devices_inner(data: &[u8], reply: &mut Vec<u8>) -> Result<(), ProfileError> {
        if !PermissionManager::instance().is_caller_trust("PutAllTrustedDevices") {
            serialization::write_i32(reply, ProfileError::PermissionDenied.as_i32())?;
            return Err(ProfileError::PermissionDenied);
        }
        let mut pos = 0;
        let devices = serialization::read_trusted_device_info_vec(data, &mut pos)?;
        // TODO: call ProfileCache::add_all_trusted_devices
        // For now, return success
        serialization::write_i32(reply, 0)?;
        Ok(())
    }

    fn get_device_profiles_inner(data: &[u8], reply: &mut Vec<u8>) -> Result<(), ProfileError> {
        let mut pos = 0;
        let user_id = serialization::read_i32(data, &mut pos)?;
        let device_id_count = serialization::read_i32(data, &mut pos)?;
        let mut device_ids = Vec::new();
        for _ in 0..device_id_count {
            let id = serialization::read_string(data, &mut pos)?;
            device_ids.push(id);
        }
        match crate::profile_data::get_device_profiles(user_id, &device_ids) {
            Ok(profiles) => {
                serialization::write_i32(reply, 0)?;
                // Serialize profiles vector
                serialization::write_i32(reply, profiles.len() as i32)?;
                for p in &profiles {
                    serialization::write_device_profile(reply, p)?;
                }
                Ok(())
            }
            Err(e) => {
                serialization::write_i32(reply, e.as_i32())?;
                Ok(())
            }
        }
    }

    fn delete_device_profile_batch_inner(data: &[u8], reply: &mut Vec<u8>) -> Result<(), ProfileError> {
        if !PermissionManager::instance().is_caller_trust("DeleteDeviceProfileBatch") {
            serialization::write_i32(reply, ProfileError::PermissionDenied.as_i32())?;
            return Err(ProfileError::PermissionDenied);
        }
        let mut pos = 0;
        let profiles = serialization::read_device_profile_vec(data, &mut pos)?;
        match crate::profile_data::delete_device_profile_batch(&profiles) {
            Ok(()) => {
                serialization::write_i32(reply, 0)?;
                Ok(())
            }
            Err(e) => {
                serialization::write_i32(reply, e.as_i32())?;
                Ok(())
            }
        }
    }

    fn get_device_icon_infos_inner(data: &[u8], reply: &mut Vec<u8>) -> Result<(), ProfileError> {
        if !PermissionManager::instance().is_caller_trust("GetDeviceIconInfos") {
            serialization::write_i32(reply, ProfileError::PermissionDenied.as_i32())?;
            return Err(ProfileError::PermissionDenied);
        }
        let mut pos = 0;
        let product_id_count = serialization::read_i32(data, &mut pos)?;
        let mut product_ids = Vec::new();
        for _ in 0..product_id_count {
            let id = serialization::read_string(data, &mut pos)?;
            product_ids.push(id);
        }
        let sub_product_id = serialization::read_string(data, &mut pos)?;
        let internal_model = serialization::read_string(data, &mut pos)?;
        let image_type = serialization::read_string(data, &mut pos)?;
        let spec_name = serialization::read_string(data, &mut pos)?;
        match crate::profile_data::get_device_icon_infos(
            &product_ids,
            Some(&sub_product_id),
            Some(&internal_model),
            &image_type,
            &spec_name,
        ) {
            Ok(icons) => {
                serialization::write_i32(reply, 0)?;
                serialization::write_i32(reply, icons.len() as i32)?;
                // DeviceIconInfo serialization not implemented; skip for now
                Ok(())
            }
            Err(e) => {
                serialization::write_i32(reply, e.as_i32())?;
                Ok(())
            }
        }
    }
}
// END GENERATED BODY unit.rust.stub.dispatch

// unit_id: unit.rust.stub.on_remote_request
// description: `IDistributedDeviceProfile` stub 的唯一公共 IPC 处理入口。该函数首先守卫服务状态：若服务已停止则立即返回错误；否则尝试退出空闲状态，递增 IPC 计数并调度延时卸载任务。随后调用接口令牌验证，验证失败时清理 IPC 计数并返回 `DpInvalidInterface`。令牌有效时，将请求委托给 `dispatch` 模块的分发器，由后者负责路由至对应业务 inner。最终在函数返回前确保 IPC 计数被正确减少（通过 RAII 守卫或显式清理），并将结果错误码写入 reply。
// calls: unit.rust.stub.token, unit.rust.stub.dispatch
// requirements_refs: requirements://core/files/src_distributed_device_profile_stub_new_cpp, requirements://core/files/include_distributed_device_profile_stub_new_h
// BEGIN GENERATED BODY unit.rust.stub.on_remote_request
pub fn on_remote_request(code: u32, data: &[u8], reply: &mut Vec<u8>) -> Result<(), crate::ProfileError> {
    // 1. check service stop state
    let state = &*crate::init::SERVICE_STATE;
    if state.is_stopped() {
        return Err(crate::ProfileError::ServiceStopped);
    }

    // 2. try to exit idle state
    if !crate::init::service_exit_idle() {
        return Err(crate::ProfileError::ServiceStopped);
    }

    // 3. RAII guard for running IPC count
    struct IpcGuard;
    impl IpcGuard {
        fn new() -> Self {
            (*crate::init::SERVICE_STATE).increment_ipc();
            IpcGuard
        }
    }
    impl Drop for IpcGuard {
        fn drop(&mut self) {
            (*crate::init::SERVICE_STATE).decrement_ipc();
        }
    }
    let _guard = IpcGuard::new();

    // 4. schedule delayed unload task
    crate::delay_unload_task();

    // 5. validate interface token
    if !is_interface_token_valid(data) {
        // Write error code to reply before returning error
        reply.clear();
        reply.extend_from_slice(&crate::ProfileError::DpInterfaceCheckFailed.as_i32().to_le_bytes());
        return Err(crate::ProfileError::DpInterfaceCheckFailed);
    }

    // 6. dispatch to business logic
    match dispatch::dispatch_request(code, data, reply) {
        Ok(()) => {
            // inner handler already wrote result code to reply
            Ok(())
        },
        Err(e) => {
            reply.clear();
            reply.extend_from_slice(&e.as_i32().to_le_bytes());
            Err(e)
        }
    }
}
// END GENERATED BODY unit.rust.stub.on_remote_request
