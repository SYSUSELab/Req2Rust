// Copyright (c) 2024 Huawei Device Co., Ltd.
// Licensed under the Apache License, Version 2.0 (the "License");
//
// OHOS Advanced Notification Service - Rust Implementation
// This crate replaces the C/C++ implementation of the ANS module
// under base/notification/distributed_notification_service/services/ans

pub mod types;
pub mod error;
pub mod constants;
pub mod status;
pub mod record;
pub mod filter;
pub mod permission_filter;
pub mod slot_filter;
pub mod publish_process;
pub mod publish_service;
pub mod flow_control;
pub mod service;
pub mod service_ability;
pub mod subscriber_manager;
pub mod local_live_view_subscriber_manager;
pub mod preferences;
pub mod preferences_database;
pub mod preferences_info;
pub mod rdb_data_mgr;
pub mod dialog;
pub mod dialog_manager;
pub mod event_report;
pub mod system_event;
pub mod bundle_helper;
pub mod access_token_helper;
pub mod os_account_helper;
pub mod datashare_helper;
pub mod datashare_helper_ext;
pub mod datashare_observer;
pub mod distributed_device_status;
pub mod notification_extension_wrapper;
pub mod telephony_extension_wrapper;
pub mod liveview_extension_wrapper;
pub mod timer_info;
pub mod config_parse;
pub mod analytics_util;
pub mod aes_gcm_helper;
pub mod file_utils;
pub mod string_utils;
pub mod notification_timer;

// Optional modules
#[cfg(feature = "distributed_notification_supported")]
pub mod distributed_manager;
#[cfg(feature = "notification_smart_reminder_supported")]
pub mod smart_reminder;
#[cfg(feature = "notification_smart_reminder_supported")]
pub mod reminder_swing_decision;
#[cfg(feature = "all_scenario_collaboration")]
pub mod notification_extension;
#[cfg(feature = "all_scenario_collaboration")]
pub mod collaboration;

pub mod clone_manager;
pub mod clone_bundle_service;
pub mod clone_disturb_service;
pub mod clone_util;
pub mod clone_bundle_info;
pub mod dh_clone_bundle_service;

pub mod badge_manager;
pub mod enable_manager;
pub mod silent_reminder_manager;
pub mod disturb_manager;
pub mod system_live_view;

pub mod inline_service;
pub mod event_service;
pub mod live_view_service;
pub mod subscriber_service;
pub mod slot_service;
pub mod reminder_service;

// Sub-modules
pub mod publish;
pub mod utils;

use log::info;

/// Initialize the ANS service module
pub fn init() -> Result<(), error::AnsError> {
    info!("ANS Rust service initializing");
    Ok(())
}
