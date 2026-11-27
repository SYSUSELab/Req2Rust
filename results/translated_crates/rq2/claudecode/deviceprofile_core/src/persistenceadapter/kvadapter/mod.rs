// Copyright (c) 2024-2025 Huawei Device Co., Ltd.
// Translated from C++ to Rust for deviceprofile_core
//
// Module declaration for persistenceadapter/kvadapter.
// Exports KvAdapter, SwitchAdapter, BusinessEventAdapter, and IKvAdapter trait.

pub mod ikv_adapter;
pub mod kv_adapter;
pub mod switch_adapter;
pub mod business_event_adapter;

pub use ikv_adapter::IKvAdapter;
pub use kv_adapter::KvAdapter;
pub use switch_adapter::SwitchAdapter;
pub use business_event_adapter::BusinessEventAdapter;
