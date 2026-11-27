pub use crate::*;

// 基于 JSON 配置文件和访问令牌验证接口调用权限，支持进程名白名单和特殊权限令牌检查。

use crate::ProfileError;
use std::collections::HashMap;
use std::sync::Mutex;

const WHITELIST: &[&str] = &[
    "DeleteAccessControlProfile",
    "DeleteCharacteristicProfile",
    "DeleteDeviceProfileBatch",
    "DeleteLocalServiceInfo",
    "DeleteServiceInfoProfile",
    "DeleteServiceProfile",
    "DeleteSessionKey",
    "GetAccessControlProfile",
    "GetAllAccessControlProfile",
    "GetAllAclIncludeLnnAcl",
    "GetAllServiceInfoProfileList",
    "GetAllTrustDeviceProfile",
    "GetCharacteristicProfile",
    "GetDeviceIconInfos",
    "GetDeviceProfile",
    "GetDeviceProfiles",
    "GetLocalServiceInfoByBundleAndPinType",
    "GetServiceInfoProfileByUniqueKey",
    "GetServiceInfoProfileListByBundleName",
    "GetServiceInfoProfileListByTokenId",
    "GetServiceProfile",
    "GetSessionKey",
    "GetTrustDeviceProfile",
    "PutAccessControlProfile",
    "PutAllTrustedDevices",
    "PutCharacteristicProfile",
    "PutCharacteristicProfileBatch",
    "PutDeviceIconInfoBatch",
    "PutDeviceProfileBatch",
    "PutLocalServiceInfo",
    "PutProductInfoBatch",
    "PutServiceInfoProfile",
    "PutServiceProfile",
    "PutServiceProfileBatch",
    "PutSessionKey",
    "SubscribeDeviceProfile",
    "SyncDeviceProfile",
    "UnSubscribeDeviceProfile",
    "UpdateAccessControlProfile",
    "UpdateLocalServiceInfo",
    "UpdateServiceInfoProfile",
    "UpdateSessionKey",
];


// unit_id: unit.rust.permission.permission_manager
// description: 权限管理器结构体，持有接口操作名到允许的本地进程名集合的线程安全映射，供初始化后查询。
// BEGIN GENERATED BODY unit.rust.permission.permission_manager
pub struct PermissionManager {
    permission_map: std::sync::Mutex<std::collections::HashMap<String, std::collections::HashSet<String>>>,
}
// END GENERATED BODY unit.rust.permission.permission_manager

// unit_id: unit.rust.permission.instance
// description: 返回 PermissionManager 全局单例的不可变引用，使用惰性初始化保证只构造一次，首次调用时自动创建实例。
// BEGIN GENERATED BODY unit.rust.permission.instance
impl PermissionManager {
    pub fn instance() -> &'static Self {
        static PERMISSION_MANAGER: std::sync::OnceLock<PermissionManager> = std::sync::OnceLock::new();
        PERMISSION_MANAGER.get_or_init(|| PermissionManager {
            permission_map: std::sync::Mutex::new(std::collections::HashMap::new()),
        })
    }

    pub fn init(&self) -> Result<(), ProfileError> {
        crate::permission::init()
    }
}
// END GENERATED BODY unit.rust.permission.instance

// unit_id: unit.rust.permission.init
// description: 加载并解析权限配置文件，构建接口名到允许进程名集合的映射。对应 Stage-A unit.perm.init，实现从 '/system/etc/deviceprofile/permission.json' 读取并验证 JSON 结构，失败返回 ProfileError::JsonParseFail。
// calls: unit.rust.permission.instance
// requirements_refs: requirements://core/files/src_permissionmanager_permission_manager_cpp
// BEGIN GENERATED BODY unit.rust.permission.init
pub fn init() -> Result<(), ProfileError> {
    const MAX_INTERFACE_SIZE: usize = 60;
    const PERMISSION_FILE: &str = "/system/etc/deviceprofile/permission.json";

    let canonical_path = std::fs::canonicalize(PERMISSION_FILE)
        .map_err(|_| ProfileError::JsonParseFail)?;
    let content = std::fs::read_to_string(&canonical_path)
        .map_err(|_| ProfileError::JsonParseFail)?;

    let chars: Vec<char> = content.chars().collect();
    let mut pos: usize = 0;

    fn skip_whitespace(chars: &[char], pos: &mut usize) {
        while *pos < chars.len() && chars[*pos].is_whitespace() {
            *pos += 1;
        }
    }

    fn skip_string(chars: &[char], pos: &mut usize) {
        *pos += 1;
        while *pos < chars.len() && chars[*pos] != '\"' {
            if chars[*pos] == '\\' {
                *pos += 1;
            }
            *pos += 1;
        }
        if *pos < chars.len() {
            *pos += 1;
        }
    }

    fn parse_string(chars: &[char], pos: &mut usize) -> Result<String, ProfileError> {
        if *pos >= chars.len() || chars[*pos] != '\"' {
            return Err(ProfileError::JsonParseFail);
        }
        *pos += 1;
        let mut s = String::new();
        while *pos < chars.len() && chars[*pos] != '\"' {
            if chars[*pos] == '\\' {
                *pos += 1;
                if *pos >= chars.len() {
                    return Err(ProfileError::JsonParseFail);
                }
                match chars[*pos] {
                    '\"' => s.push('"'),
                    '\\' => s.push('\\'),
                    '/' => s.push('/'),
                    'b' => s.push('\u{0008}'),
                    'f' => s.push('\u{000c}'),
                    'n' => s.push('\n'),
                    'r' => s.push('\r'),
                    't' => s.push('\t'),
                    'u' => {
                        if *pos + 5 > chars.len() {
                            return Err(ProfileError::JsonParseFail);
                        }
                        let hex: String = chars[*pos+1..*pos+5].iter().collect();
                        let code = u32::from_str_radix(&hex, 16)
                            .map_err(|_| ProfileError::JsonParseFail)?;
                        let c = std::char::from_u32(code)
                            .ok_or(ProfileError::JsonParseFail)?;
                        s.push(c);
                        *pos += 4;
                    }
                    _ => return Err(ProfileError::JsonParseFail),
                }
            } else {
                s.push(chars[*pos]);
            }
            *pos += 1;
        }
        if *pos >= chars.len() {
            return Err(ProfileError::JsonParseFail);
        }
        *pos += 1;
        Ok(s)
    }

    fn skip_array(chars: &[char], pos: &mut usize) {
        let mut depth = 1;
        *pos += 1;
        while *pos < chars.len() && depth > 0 {
            match chars[*pos] {
                '[' => depth += 1,
                ']' => depth -= 1,
                '\"' => {
                    skip_string(chars, pos);
                    continue;
                }
                _ => {}
            }
            *pos += 1;
        }
    }

    fn skip_object(chars: &[char], pos: &mut usize) {
        let mut depth = 1;
        *pos += 1;
        while *pos < chars.len() && depth > 0 {
            match chars[*pos] {
                '{' => depth += 1,
                '}' => depth -= 1,
                '\"' => {
                    skip_string(chars, pos);
                    continue;
                }
                _ => {}
            }
            *pos += 1;
        }
    }

    fn skip_value(chars: &[char], pos: &mut usize) {
        skip_whitespace(chars, pos);
        if *pos >= chars.len() { return; }
        match chars[*pos] {
            '{' => skip_object(chars, pos),
            '[' => skip_array(chars, pos),
            '\"' => skip_string(chars, pos),
            _ => {
                while *pos < chars.len() && !chars[*pos].is_whitespace()
                    && chars[*pos] != ',' && chars[*pos] != ']' && chars[*pos] != '}' {
                    *pos += 1;
                }
            }
        }
    }

    fn parse_string_array(chars: &[char], pos: &mut usize) -> Result<std::collections::HashSet<String>, ProfileError> {
        skip_whitespace(chars, pos);
        if *pos >= chars.len() || chars[*pos] != '[' {
            return Err(ProfileError::JsonParseFail);
        }
        *pos += 1;
        let mut set = std::collections::HashSet::new();
        loop {
            skip_whitespace(chars, pos);
            if *pos >= chars.len() {
                return Err(ProfileError::JsonParseFail);
            }
            if chars[*pos] == ']' {
                *pos += 1;
                return Ok(set);
            }
            if chars[*pos] == '\"' {
                let s = parse_string(chars, pos)?;
                set.insert(s);
            } else {
                skip_value(chars, pos);
            }
            skip_whitespace(chars, pos);
            if *pos < chars.len() && chars[*pos] == ',' {
                *pos += 1;
            } else if *pos < chars.len() && chars[*pos] == ']' {
                // continue
            } else {
                return Err(ProfileError::JsonParseFail);
            }
        }
    }

    fn parse_object(chars: &[char], pos: &mut usize) -> Result<std::collections::HashMap<String, std::collections::HashSet<String>>, ProfileError> {
        skip_whitespace(chars, pos);
        if *pos >= chars.len() || chars[*pos] != '{' {
            return Err(ProfileError::JsonParseFail);
        }
        *pos += 1;
        let mut obj = std::collections::HashMap::new();
        loop {
            skip_whitespace(chars, pos);
            if *pos >= chars.len() {
                return Err(ProfileError::JsonParseFail);
            }
            if chars[*pos] == '}' {
                *pos += 1;
                return Ok(obj);
            }
            let key = parse_string(chars, pos)?;
            skip_whitespace(chars, pos);
            if *pos >= chars.len() || chars[*pos] != ':' {
                return Err(ProfileError::JsonParseFail);
            }
            *pos += 1;
            skip_whitespace(chars, pos);
            if *pos >= chars.len() {
                return Err(ProfileError::JsonParseFail);
            }
            if chars[*pos] == '[' {
                let values = parse_string_array(chars, pos)?;
                obj.insert(key, values);
            } else {
                skip_value(chars, pos);
            }
            skip_whitespace(chars, pos);
            if *pos < chars.len() && chars[*pos] == ',' {
                *pos += 1;
            } else if *pos < chars.len() && chars[*pos] == '}' {
                // continue
            } else {
                return Err(ProfileError::JsonParseFail);
            }
        }
    }

    // Parse top-level object
    skip_whitespace(&chars, &mut pos);
    if pos >= chars.len() || chars[pos] != '{' {
        return Err(ProfileError::JsonParseFail);
    }
    pos += 1;
    let mut new_map = std::collections::HashMap::new();
    let mut key_count: usize = 0;
    loop {
        skip_whitespace(&chars, &mut pos);
        if pos >= chars.len() {
            return Err(ProfileError::JsonParseFail);
        }
        if chars[pos] == '}' {
            pos += 1;
            break;
        }
        // parse key
        let key = parse_string(&chars, &mut pos)?;
        key_count += 1;
        skip_whitespace(&chars, &mut pos);
        if pos >= chars.len() || chars[pos] != ':' {
            return Err(ProfileError::JsonParseFail);
        }
        pos += 1;
        skip_whitespace(&chars, &mut pos);
        // value must be a string array; skip non-array values to match C++ tolerance
        if pos >= chars.len() || chars[pos] != '[' {
            skip_value(&chars, &mut pos);
            continue;
        }
        let values = parse_string_array(&chars, &mut pos)?;
        new_map.insert(key, values);
        skip_whitespace(&chars, &mut pos);
        if pos < chars.len() && chars[pos] == ',' {
            pos += 1;
        } else if pos < chars.len() && chars[pos] == '}' {
            // continue
        } else {
            return Err(ProfileError::JsonParseFail);
        }
    }
    if key_count < 1 || key_count > MAX_INTERFACE_SIZE {
        return Err(ProfileError::JsonParseFail);
    }

    // Filter to whitelisted keys and validate per‑entry array size
    let mut permission_map: std::collections::HashMap<String, std::collections::HashSet<String>> = std::collections::HashMap::new();
    for &name in WHITELIST {
        if let Some(proc_set) = new_map.remove(name) {
            let len = proc_set.len();
            if len == 0 {
                continue;
            }
            if len > MAX_INTERFACE_SIZE {
                // C++ SetPermissionMap skips oversized entries without failing Init
                continue;
            }
            permission_map.insert(name.to_string(), proc_set);
        }
    }

    let manager = crate::permission::PermissionManager::instance();
    let mut guard = manager.permission_map
        .lock()
        .map_err(|_| ProfileError::InternalError)?;
    *guard = permission_map;
    Ok(())
}
// END GENERATED BODY unit.rust.permission.init

// unit_id: unit.rust.permission.is_caller_trust
// description: 实现调用者信任检查，对应 Stage-A unit.perm.check。验证当前 IPC 调用者的 token 有效、token 类型为 native，且其进程名在 permission_map 中对应接口的允许集合内，或允许集合含有通配符 'all'。
// requirements_refs: requirements://core/files/src_permissionmanager_permission_manager_cpp
// BEGIN GENERATED BODY unit.rust.permission.is_caller_trust
unsafe extern "C" {
    fn GetCallingTokenID() -> u32;
    fn GetTokenTypeFlag(token_id: u32) -> i32;
    fn GetNativeTokenProcessName(
        token_id: u32,
        buf: *mut u8,
        buf_size: *mut usize,
    ) -> i32;
}

impl PermissionManager {
    pub fn is_caller_trust(&self, interface_name: &str) -> bool {
        const TOKEN_NATIVE: i32 = 1;
        unsafe {
            let token_id = GetCallingTokenID();
            if token_id == 0 {
                return false;
            }
            let token_type = GetTokenTypeFlag(token_id);
            if token_type != TOKEN_NATIVE {
                return false;
            }
            let mut buf_size: usize = 256;
            let mut buf: Vec<u8> = vec![0u8; buf_size];
            let ret = GetNativeTokenProcessName(token_id, buf.as_mut_ptr(), &mut buf_size);
            let proc_name = if ret == 0 {
                if let Some(null_pos) = buf[..buf_size].iter().position(|&b| b == 0) {
                    std::str::from_utf8(&buf[..null_pos]).unwrap_or("")
                } else {
                    std::str::from_utf8(&buf[..buf_size]).unwrap_or("")
                }
            } else {
                ""
            };
            let map = self.permission_map.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(set) = map.get(interface_name) {
                if set.contains(proc_name) || set.contains("all") {
                    return true;
                }
            }
            false
        }
    }
}
// END GENERATED BODY unit.rust.permission.is_caller_trust

// unit_id: unit.rust.permission.check_caller_sync_permission
// description: 验证同步操作所需的特殊权限令牌，对应 Stage-A unit.perm.sync。检查调用者是否持有 'ohos.permission.SYNC_PROFILE_DP' 权限，且 token 有效且为 native 类型。
// requirements_refs: requirements://core/files/src_permissionmanager_permission_manager_cpp
// BEGIN GENERATED BODY unit.rust.permission.check_caller_sync_permission
impl PermissionManager {
    pub fn check_caller_sync_permission(&self) -> bool {
        extern "C" {
            fn GetCallingTokenID() -> u32;
            fn GetTokenTypeFlag(token_id: u32) -> i32;
            fn VerifyAccessToken(token_id: u32, perm: *const std::os::raw::c_char) -> i32;
        }

        const INVALID_TOKEN_ID: u32 = 0;
        const TOKEN_NATIVE: i32 = 1;
        const PERMISSION_GRANTED: i32 = 0;

        let token_id = unsafe { GetCallingTokenID() };
        if token_id == INVALID_TOKEN_ID {
            return false;
        }

        let token_type = unsafe { GetTokenTypeFlag(token_id) };
        if token_type != TOKEN_NATIVE {
            return false;
        }

        let perm_name = std::ffi::CString::new("ohos.permission.SYNC_PROFILE_DP")
            .expect("CString::new failed");
        let result = unsafe { VerifyAccessToken(token_id, perm_name.as_ptr()) };
        result == PERMISSION_GRANTED
    }
}
// END GENERATED BODY unit.rust.permission.check_caller_sync_permission
