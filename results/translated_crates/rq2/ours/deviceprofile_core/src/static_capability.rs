pub use crate::*;

// 从配置 JSON 文件和动态库收集静态能力，生成位掩码和静态信息画像，并写入缓存与持久化存储。

use crate::ProfileError;
use crate::CharacteristicProfile;
use crate::utils::ProfileCache;
use crate::utils::ProfileUtils;
use std::collections::HashMap;

// Maximum allowed size for capability arrays and static info arrays.
const MAX_STATIC_CAPABILITY_SIZE: usize = 100;

// Helper functions for lightweight JSON parsing without serde_json.

fn skip_ws(s: &str) -> &str {
    let start = s.chars().position(|c| !c.is_whitespace());
    match start {
        Some(pos) => &s[pos..],
        None => "",
    }
}

fn balanced_range(s: &str) -> Option<(&str, &str)> {
    let start_ch = s.chars().next()?;
    let end_ch = match start_ch {
        '[' => ']',
        '{' => '}',
        _ => return None,
    };
    let mut depth = 0;
    for (i, ch) in s.char_indices() {
        if ch == start_ch {
            depth += 1;
        } else if ch == end_ch {
            depth -= 1;
        }
        if depth == 0 {
            return Some((&s[..=i], &s[i+1..]));
        }
    }
    None
}

pub fn json_find_key_value_raw<'a>(json: &'a str, key: &str) -> Option<(&'a str, &'a str)> {
    let search_pattern = format!("\"{}\"", key);
    let pos = json.find(&search_pattern)?;
    let after_key = &json[pos + search_pattern.len()..];
    let after = skip_ws(after_key).strip_prefix(':')?;
    let after = skip_ws(after);
    let (val, rest) = match after.chars().next()? {
        '"' => {
            let end_quote = after[1..].find('"')?;
            (&after[..=end_quote + 1], &after[end_quote + 2..])
        }
        '[' | '{' => {
            balanced_range(after)?
        }
        _ => return None,
    };
    Some((val, rest))
}

fn split_top_level_objects(s: &str) -> Vec<&str> {
    let mut items = Vec::new();
    let mut offset = 0;
    let chars: Vec<char> = s.chars().collect();
    let n = chars.len();
    while offset < n {
        while offset < n && chars[offset].is_whitespace() {
            offset += 1;
        }
        if offset >= n {
            break;
        }
        let start = offset;
        match chars[offset] {
            '"' => {
                offset += 1;
                while offset < n && chars[offset] != '"' {
                    offset += 1;
                }
                if offset < n {
                    offset += 1;
                }
            }
            '[' | '{' => {
                let start_char = chars[offset];
                let end_char = if start_char == '[' { ']' } else { '}' };
                let mut depth = 1;
                offset += 1;
                while offset < n && depth > 0 {
                    if chars[offset] == start_char {
                        depth += 1;
                    } else if chars[offset] == end_char {
                        depth -= 1;
                    }
                    offset += 1;
                }
            }
            _ => {
                while offset < n && chars[offset] != ',' && !chars[offset].is_whitespace() {
                    offset += 1;
                }
            }
        }
        items.push(&s[start..offset]);
        while offset < n && chars[offset].is_whitespace() {
            offset += 1;
        }
        if offset < n && chars[offset] == ',' {
            offset += 1;
        }
    }
    items
}

pub fn extract_string_content(raw: &str) -> Option<&str> {
    let s = raw.trim();
    s.strip_prefix('"')?.strip_suffix('"')
}

fn set_bit(bits: &mut String, index: usize, value: bool) {
    let mut bytes: Vec<u8> = bits.as_bytes().to_vec();
    if index < bytes.len() {
        bytes[index] = if value { b'1' } else { b'0' };
    }
    *bits = String::from_utf8(bytes).unwrap();
}

// unit_id: unit.rust.static.capability.collector_struct
// description: 静态能力收集器结构体，无字段，作为收集流程的入口载体。
// BEGIN GENERATED BODY unit.rust.static.capability.collector_struct
pub struct StaticCapabilityCollector;

impl StaticCapabilityCollector {
    pub fn instance() -> &'static Self {
        static INSTANCE: std::sync::OnceLock<StaticCapabilityCollector> = std::sync::OnceLock::new();
        INSTANCE.get_or_init(|| StaticCapabilityCollector {})
    }

    pub fn init(&self) -> Result<(), ProfileError> {
        crate::static_capability::init()
    }
}
// END GENERATED BODY unit.rust.static.capability.collector_struct

// unit_id: unit.rust.static.capability.loader_struct
// description: 静态能力加载器结构体，无字段，封装文件读取、能力位掩码生成、画像生成和版本检查等静态逻辑。
// BEGIN GENERATED BODY unit.rust.static.capability.loader_struct
pub struct StaticCapabilityLoader;

impl StaticCapabilityLoader {
    pub fn instance() -> &'static Self {
        static INSTANCE: std::sync::OnceLock<StaticCapabilityLoader> = std::sync::OnceLock::new();
        INSTANCE.get_or_init(|| StaticCapabilityLoader)
    }

    pub fn load_static_profiles(&self, device_id: &str, static_capability_value: &str, static_capability_version: &str) -> Result<HashMap<String, CharacteristicProfile>, ProfileError> {
        if device_id.is_empty() || device_id.len() > MAX_STRING_LEN ||
           static_capability_value.is_empty() || static_capability_value.len() > MAX_STRING_LEN ||
           static_capability_version.is_empty() || static_capability_version.len() > MAX_STRING_LEN {
            return Err(ProfileError::InvalidParams);
        }

        let file_content = load_static_info_json()?;

        // Find the static info entry matching the requested version
        let (info_array_raw, _) = json_find_key_value_raw(&file_content, "static_info")
            .ok_or(ProfileError::StaticCapCollectFail)?;
        let inner = info_array_raw.strip_prefix('[').and_then(|s| s.strip_suffix(']'))
            .ok_or(ProfileError::StaticCapCollectFail)?;
        let objects = split_top_level_objects(inner);

        let mut target_info: Option<&str> = None;
        for obj in &objects {
            let version_val = json_find_key_value_raw(obj, "DPVersion")
                .and_then(|(v, _)| extract_string_content(v));
            if let Some(v) = version_val {
                if static_version_check(v, static_capability_version) {
                    target_info = Some(obj);
                    break;
                }
            }
        }
        let target_obj = target_info.ok_or(ProfileError::NotFound)?;

        // Extract abilities from the matched version entry
        let (abilities_raw, _) = json_find_key_value_raw(target_obj, "abilities")
            .ok_or(ProfileError::StaticCapCollectFail)?;
        let abilities_inner = abilities_raw.strip_prefix('[').and_then(|s| s.strip_suffix(']'))
            .ok_or(ProfileError::StaticCapCollectFail)?;
        let ability_objects = split_top_level_objects(abilities_inner);

        let mut profiles = HashMap::new();
        for ability in &ability_objects {
            let service_id_raw = json_find_key_value_raw(ability, "abilityKey");
            let ability_value_raw = json_find_key_value_raw(ability, "abilityValue");
            if let (Some((srv_val, _)), Some((val, _))) = (service_id_raw, ability_value_raw) {
                let service_id = extract_string_content(srv_val).unwrap_or("");
                if service_id.is_empty() {
                    continue;
                }
                if has_static_capability(service_id, static_capability_value) {
                    let profile_key = crate::utils::ProfileUtils::generate_char_profile_key(
                        device_id, service_id, "static_capability"
                    );
                    let profile = CharacteristicProfile {
                        device_id: device_id.to_string(),
                        service_name: service_id.to_string(),
                        characteristic_key: "static_capability".to_string(),
                        value: val.to_string(),
                        ..Default::default()
                    };
                    profiles.insert(profile_key, profile);
                }
            }
        }
        Ok(profiles)
    }
}
// END GENERATED BODY unit.rust.static.capability.loader_struct

// unit_id: unit.rust.static.capability.collector_instance
// description: 返回全局单例 StaticCapabilityCollector 的引用，线程安全。
// BEGIN GENERATED BODY unit.rust.static.capability.collector_instance
pub fn instance() -> &'static StaticCapabilityCollector {
    static INSTANCE: std::sync::OnceLock<StaticCapabilityCollector> = std::sync::OnceLock::new();
    INSTANCE.get_or_init(|| StaticCapabilityCollector {})
}
// END GENERATED BODY unit.rust.static.capability.collector_instance

// unit_id: unit.rust.static.capability.collector_init
// description: 初始化并触发静态能力收集流程。该函数是主入口，调用内部 collect_static_capability 完成全部工作。错误仅记录，始终返回 Ok(()) 以保持幂等。
// calls: unit.rust.static.capability.collector_instance, unit.rust.static.capability.collect_static_capability
// BEGIN GENERATED BODY unit.rust.static.capability.collector_init
pub fn init() -> Result<(), ProfileError> {
    let _ = instance();
    if let Err(e) = collect_static_capability() {
        eprintln!("collect_static_capability failed: {:?}", e);
    }
    Ok(())
}
// END GENERATED BODY unit.rust.static.capability.collector_init

// unit_id: unit.rust.static.capability.collect_static_capability
// description: 执行静态能力收集的完整核心流程：加载 JSON、构建位掩码、获取最新信息、生成画像、写入缓存和数据库。
// calls: unit.rust.static.capability.load_json_file, unit.rust.static.capability.get_static_capability, unit.rust.static.capability.get_latest_static_info, unit.rust.static.capability.generate_static_profiles, unit.rust.static.capability.save_profiles_to_cache, unit.rust.static.capability.save_capability_to_db
// BEGIN GENERATED BODY unit.rust.static.capability.collect_static_capability
fn collect_static_capability() -> Result<(), ProfileError> {
    let json = load_json_file()?;
    let bitmask = get_static_capability(&json)?;
    if bitmask.is_empty() {
        return Err(ProfileError::StaticCapCollectFail);
    }
    let info_json = load_static_info_json()?;
    let latest_info = get_latest_static_info(&info_json)?;
    let device_id = crate::utils::ProfileUtils::obtain_local_udid()?;
    let profiles = generate_static_profiles(&device_id, &latest_info, &bitmask)?;
    if profiles.is_empty() {
        return Err(ProfileError::StaticCapCollectFail);
    }
    save_profiles_to_cache(&profiles);
    let version = json_find_key_value_raw(&latest_info, "DPVersion")
        .and_then(|(v, _)| extract_string_content(v))
        .ok_or(ProfileError::StaticCapCollectFail)?;
    if version.is_empty() {
        return Err(ProfileError::StaticCapCollectFail);
    }
    save_capability_to_db(version, &bitmask)?;
    Ok(())
}
// END GENERATED BODY unit.rust.static.capability.collect_static_capability

// unit_id: unit.rust.static.capability.load_json_file
// description: 从预定义路径读取静态能力配置文件，以字符串形式返回完整内容。
// BEGIN GENERATED BODY unit.rust.static.capability.load_json_file
const STATIC_CAPABILITY_PATH: &str = "etc/deviceprofile/dp_static_capability_cfg.json";

pub fn load_json_file() -> Result<String, ProfileError> {
    let full_path = crate::utils::ProfileUtils::get_one_cfg_file(STATIC_CAPABILITY_PATH)
        .map_err(|_| ProfileError::JsonParseFail)?;
    let content = std::fs::read_to_string(&full_path)
        .map_err(|_| ProfileError::JsonParseFail)?;
    Ok(content)
}

const STATIC_INFO_PATH: &str = "etc/deviceprofile/dp_static_info_cfg.json";

pub fn load_static_info_json() -> Result<String, ProfileError> {
    let full_path = crate::utils::ProfileUtils::get_one_cfg_file(STATIC_INFO_PATH)
        .map_err(|_| ProfileError::JsonParseFail)?;
    let content = std::fs::read_to_string(&full_path)
        .map_err(|_| ProfileError::JsonParseFail)?;
    Ok(content)
}
// END GENERATED BODY unit.rust.static.capability.load_json_file

// unit_id: unit.rust.static.capability.get_static_capability
// description: 从 JSON 字符串中解析静态能力数组，检验动态库支持，构建位掩码字符串。
// calls: unit.rust.static.capability.resolve_capability_index, unit.rust.static.capability.load_library_and_call, unit.rust.static.capability.set_bit
// BEGIN GENERATED BODY unit.rust.static.capability.get_static_capability
pub fn get_static_capability(json: &str) -> Result<String, ProfileError> {

    let (cap_array_raw, _) = json_find_key_value_raw(json, "static_capability")
        .ok_or(ProfileError::StaticCapCollectFail)?;
    let inner = cap_array_raw.strip_prefix('[').and_then(|s| s.strip_suffix(']'))
        .ok_or(ProfileError::StaticCapCollectFail)?;
    let objects = split_top_level_objects(inner);
    if objects.is_empty() || objects.len() > MAX_STATIC_CAPABILITY_SIZE {
        return Err(ProfileError::StaticCapCollectFail);
    }

    let mut mask = "0".repeat(objects.len());
    for (i, obj) in objects.iter().enumerate() {
        let handler_name = json_find_key_value_raw(obj, "handler_name")
            .and_then(|(v, _)| extract_string_content(v));
        let handler_loc = json_find_key_value_raw(obj, "handler_loc")
            .and_then(|(v, _)| extract_string_content(v));
        if let (Some(name), Some(loc)) = (handler_name, handler_loc) {
            if let Some(index) = resolve_capability_index(name) {
                if index < mask.len() {
                    match load_library_and_call(loc) {
                        Ok(support) => set_bit(&mut mask, index, support),
                        Err(e) => {
                            eprintln!("Warning: load_library_and_call failed for {}: {:?}", loc, e);
                        }
                    }
                }
            }
        }
    }

    Ok(mask)
}
// END GENERATED BODY unit.rust.static.capability.get_static_capability

// unit_id: unit.rust.static.capability.get_latest_static_info
// description: 从 JSON 字符串中提取 static_info 数组，返回最后一个元素的原始 JSON 对象字符串。
// BEGIN GENERATED BODY unit.rust.static.capability.get_latest_static_info
pub fn get_latest_static_info(json: &str) -> Result<String, ProfileError> {
    let (info_array_raw, _) = json_find_key_value_raw(json, "static_info")
        .ok_or(ProfileError::StaticCapCollectFail)?;
    let inner = info_array_raw.strip_prefix('[').and_then(|s| s.strip_suffix(']'))
        .ok_or(ProfileError::StaticCapCollectFail)?;
    let objects = split_top_level_objects(inner);
    if objects.is_empty() || objects.len() > MAX_STATIC_CAPABILITY_SIZE {
        return Err(ProfileError::StaticCapCollectFail);
    }
    let last_obj = objects.last().ok_or(ProfileError::StaticCapCollectFail)?;
    Ok(last_obj.to_string())
}
// END GENERATED BODY unit.rust.static.capability.get_latest_static_info

// unit_id: unit.rust.static.capability.resolve_capability_index
// description: 根据服务名查表获取能力位索引，映射表 CAPABILITY_FLAG_MAP 为编译期常量。
// BEGIN GENERATED BODY unit.rust.static.capability.resolve_capability_index
fn resolve_capability_index(handler_name: &str) -> Option<usize> {
    const CAPABILITY_FLAG_MAP: &[(&str, usize)] = &[
        ("dmsfwk_svr_id", 0),
        ("pasteboardService", 1),
        ("distributedfiledaemon", 2),
    ];
    for &(name, idx) in CAPABILITY_FLAG_MAP.iter() {
        if name == handler_name {
            return Some(idx);
        }
    }
    None
}
// END GENERATED BODY unit.rust.static.capability.resolve_capability_index

// unit_id: unit.rust.static.capability.load_library_and_call
// description: 动态加载指定路径的共享库，调用符号 GetStaticCapabilityCollector 并返回其布尔结果。
// BEGIN GENERATED BODY unit.rust.static.capability.load_library_and_call
fn load_library_and_call(handler_loc: &str) -> Result<bool, ProfileError> {
    use std::ffi::CString;
    use std::ffi::c_void;
    use std::os::raw::c_char;
    type DlHandle = *mut c_void;
    const RTLD_LAZY: i32 = 1;

    extern "C" {
        fn dlopen(filename: *const c_char, flags: i32) -> DlHandle;
        fn dlsym(handle: DlHandle, symbol: *const c_char) -> *mut c_void;
        fn dlclose(handle: DlHandle) -> i32;
    }

    let filename = CString::new(handler_loc)
        .map_err(|_| ProfileError::StaticCapCollectFail)?;
    let handle = unsafe { dlopen(filename.as_ptr(), RTLD_LAZY) };
    if handle.is_null() {
        return Err(ProfileError::StaticCapCollectFail);
    }
    let symbol_name = CString::new("GetStaticCapabilityCollector")
        .map_err(|_| ProfileError::StaticCapCollectFail)?;
    let func_ptr = unsafe { dlsym(handle, symbol_name.as_ptr()) };
    if func_ptr.is_null() {
        unsafe { dlclose(handle) };
        return Err(ProfileError::StaticCapCollectFail);
    }
    let func: extern "C" fn() -> bool = unsafe { std::mem::transmute(func_ptr) };
    let result = func();
    unsafe { dlclose(handle) };
    Ok(result)
}
// END GENERATED BODY unit.rust.static.capability.load_library_and_call

// unit_id: unit.rust.static.capability.generate_static_profiles
// description: 遍历 static_info 对象中的 abilities 数组，检查位掩码支持，为每个支持的服务生成 CharacteristicProfile 并收集到映射。
// calls: unit.rust.static.capability.has_static_capability
// BEGIN GENERATED BODY unit.rust.static.capability.generate_static_profiles
pub fn generate_static_profiles(
    device_id: &str,
    static_info: &str,
    static_capability: &str,
) -> Result<HashMap<String, CharacteristicProfile>, ProfileError> {
    const MAX_STRING_LEN: usize = 256;
    if device_id.is_empty() || device_id.len() > MAX_STRING_LEN {
        return Err(ProfileError::InvalidParams);
    }

    let mut profiles = HashMap::new();

    let (abilities_raw, _) = json_find_key_value_raw(static_info, "abilities")
        .ok_or(ProfileError::StaticCapCollectFail)?;
    let inner = abilities_raw.strip_prefix('[').and_then(|s| s.strip_suffix(']'))
        .ok_or(ProfileError::StaticCapCollectFail)?;
    let ability_objects = split_top_level_objects(inner);
    for ability in &ability_objects {
        let service_id_raw = json_find_key_value_raw(ability, "abilityKey");
        let ability_value_raw = json_find_key_value_raw(ability, "abilityValue");
        if let (Some((srv_val, _)), Some((val, _))) = (service_id_raw, ability_value_raw) {
            let service_id = extract_string_content(srv_val).unwrap_or("");
            if service_id.is_empty() {
                continue;
            }
            if has_static_capability(service_id, static_capability) {
                let value_string = val.to_string();
                let profile_key = crate::utils::ProfileUtils::generate_char_profile_key(
                    device_id, service_id, "static_capability"
                );
                let profile = CharacteristicProfile {
                    device_id: device_id.to_string(),
                    service_name: service_id.to_string(),
                    characteristic_key: "static_capability".to_string(),
                    value: value_string,
                    ..Default::default()
                };
                profiles.insert(profile_key, profile);
            }
        }
    }
    Ok(profiles)
}
// END GENERATED BODY unit.rust.static.capability.generate_static_profiles

// unit_id: unit.rust.static.capability.has_static_capability
// description: 检查给定服务 ID 是否在静态能力位掩码中标记为支持。
// calls: unit.rust.static.capability.resolve_capability_index
// BEGIN GENERATED BODY unit.rust.static.capability.has_static_capability
pub fn has_static_capability(service_id: &str, static_capability: &str) -> bool {
    if let Some(index) = resolve_capability_index(service_id) {
        if index < static_capability.len() {
            return static_capability.as_bytes()[index] == b'1';
        }
    }
    false
}
// END GENERATED BODY unit.rust.static.capability.has_static_capability

// unit_id: unit.rust.static.capability.version_check
// description: 比较两个版本字符串：相等则直接返回 true；否则校验两者格式，若均有效返回 true，否则 false。
// calls: unit.rust.static.capability.is_valid_version
// BEGIN GENERATED BODY unit.rust.static.capability.version_check
pub fn static_version_check(peer_version: &str, local_version: &str) -> bool {
    if peer_version == local_version {
        return true;
    }
    is_valid_version(peer_version) && is_valid_version(local_version)
}
// END GENERATED BODY unit.rust.static.capability.version_check

// unit_id: unit.rust.static.capability.is_valid_version
// description: 使用正则表达式 ^(\\d+\\.){3}\\d+$ 验证版本字符串是否有效。
// BEGIN GENERATED BODY unit.rust.static.capability.is_valid_version
fn is_valid_version(version: &str) -> bool {
    let parts: Vec<&str> = version.split('.').collect();
    if parts.len() != 4 {
        return false;
    }
    for part in &parts {
        if part.is_empty() || !part.chars().all(|c| c.is_ascii_digit()) {
            return false;
        }
    }
    true
}
// END GENERATED BODY unit.rust.static.capability.is_valid_version

// unit_id: unit.rust.static.capability.save_profiles_to_cache
// description: 将静态特征画像批量添加到全局 ProfileCache。
// BEGIN GENERATED BODY unit.rust.static.capability.save_profiles_to_cache
fn save_profiles_to_cache(profiles: &HashMap<String, CharacteristicProfile>) {
    let cache = crate::utils::ProfileCache::instance();
    for (_key, profile) in profiles {
        if let Err(e) = cache.add_static_char_profile(profile.clone()) {
            eprintln!("Warning: failed to add static char profile to cache: {:?}", e);
        }
    }
}
// END GENERATED BODY unit.rust.static.capability.save_profiles_to_cache

// unit_id: unit.rust.static.capability.save_capability_to_db
// description: 构建静态能力摘要 JSON，并通过 StaticProfileManager 持久化到 KV 存储。
// BEGIN GENERATED BODY unit.rust.static.capability.save_capability_to_db
fn save_capability_to_db(version: &str, capability: &str) -> Result<(), crate::ProfileError> {
    const MAX_STRING_LEN: usize = 256;
    const STATIC_CAPABILITY_SVR_ID: &str = "static_cap_svr_id";
    const STATIC_CAPABILITY_CHAR_ID: &str = "static_capability_char_id";

    if version.is_empty() || version.len() >= MAX_STRING_LEN ||
       capability.is_empty() || capability.len() >= MAX_STRING_LEN {
        return Err(crate::ProfileError::InvalidParams);
    }

    let json_string = format!(
        r#"{{"DPVersion":"{}","staticCapabilityValue":"{}"}}"#,
        version, capability
    );

    let local_udid = crate::utils::ProfileUtils::obtain_local_udid()?;
    if local_udid.is_empty() {
        return Err(crate::ProfileError::StaticCapCollectFail);
    }

    let profile = crate::CharacteristicProfile {
        device_id: local_udid,
        service_name: STATIC_CAPABILITY_SVR_ID.to_string(),
        characteristic_key: STATIC_CAPABILITY_CHAR_ID.to_string(),
        value: json_string,
        ..Default::default()
    };

    crate::static_mod::StaticProfileManager::instance()
        .put_characteristic_profile(&profile)?;
    Ok(())
}
// END GENERATED BODY unit.rust.static.capability.save_capability_to_db
