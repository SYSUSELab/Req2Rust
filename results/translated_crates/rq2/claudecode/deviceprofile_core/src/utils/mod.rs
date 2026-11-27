// Copyright (c) 2024-2025 Huawei Device Co., Ltd.
// Translated from C++ to Rust for deviceprofile_core
//
// Module declaration for utils.
// Exports event_handler_factory, profile_cache, and profile_control_utils.

pub mod event_handler_factory;
pub mod profile_cache;
pub mod profile_control_utils;

pub use event_handler_factory::{EventHandlerFactory, EventHandlerTrait};
pub use profile_cache::ProfileCache;
pub use profile_control_utils::ProfileControlUtils;
