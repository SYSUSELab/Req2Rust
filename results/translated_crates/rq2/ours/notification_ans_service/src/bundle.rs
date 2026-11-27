pub use crate::*;

pub fn get_bundle_name_by_uid(uid: i32) -> Option<String> {
    // TODO: real implementation
    None
}

pub fn validate_agent_bundle_option(agent: &crate::NotificationBundleOption) -> Result<(), crate::ErrCode> {
    if agent.bundle_name.is_empty() || agent.uid < 0 {
        return Err(crate::ERR_ANS_INVALID_PARAM);
    }
    Ok(())
}

pub fn get_additional_config_from_bundle(_key: &str) -> String {
    String::new()
}

pub fn check_api_compatibility_fallback(bundle: &crate::NotificationBundleOption) -> bool {
    crate::bundle_manager::check_api_compatibility(bundle)
}
