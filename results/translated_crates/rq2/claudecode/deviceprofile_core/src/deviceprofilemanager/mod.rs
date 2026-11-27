// Copyright (c) 2024-2025 Huawei Device Co., Ltd.
// Translated from C++ to Rust for deviceprofile_core
//
// Module declaration for deviceprofilemanager.
// Re-exports DeviceProfileManager, StaticProfileManager, SwitchProfileManager,
// and the listener submodule.

pub mod device_profile_manager;
pub mod static_profile_manager;
pub mod switch_profile_manager;
pub mod listener;

pub use device_profile_manager::{DeviceProfileManager, SyncCompletedCallback};
pub use static_profile_manager::StaticProfileManager;
pub use switch_profile_manager::SwitchProfileManager;
