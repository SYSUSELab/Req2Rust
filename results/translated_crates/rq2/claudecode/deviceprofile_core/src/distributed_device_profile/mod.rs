// Copyright (c) 2024-2025 Huawei Device Co., Ltd.
// Translated from: distributed_device_profile_service_new.h / .cpp
//
// This module contains the main DistributedDeviceProfileService that acts as
// the SystemAbility entry point, delegating to various manager singletons.

pub mod service;
pub mod stub;
pub mod interfaces;

pub use service::DistributedDeviceProfileService;
pub use stub::DistributedDeviceProfileStub;
