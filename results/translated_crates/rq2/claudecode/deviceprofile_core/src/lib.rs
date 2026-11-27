// Copyright (c) 2024-2025 Huawei Device Co., Ltd.
// Translated from C++ to Rust for deviceprofile_core

pub mod common;
pub mod distributed_device_profile;
pub mod deviceprofilemanager;
pub mod trustprofilemanager;
pub mod profiledatamanager;
pub mod contentsensormanager;
pub mod subscribeprofilemanager;
pub mod sessionkeymanager;
pub mod localserviceinfomanager;
pub mod serviceinfoprofile_manager;
pub mod businesseventmanager;
pub mod multiusermanager;
pub mod permissionmanager;
pub mod dm_adapter;
pub mod datashare;
pub mod persistenceadapter;
pub mod utils;
pub mod dfx;
pub mod publishcommonevent;
pub mod staticcapabilitycollector;
pub mod staticcapabilityloader;

// Re-export key types
pub use distributed_device_profile::DistributedDeviceProfileService;
pub use common::dp_services_constants;
pub use common::errors::DpError;
