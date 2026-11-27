// Copyright (c) 2024-2025 Huawei Device Co., Ltd.
// Translated from C++ to Rust for deviceprofile_core
//
// Module declaration for persistenceadapter/rdbadapter.
// Exports RdbAdapter, ProfileDataRdbAdapter, ServiceInfoRdbAdapter,
// LocalServiceInfoRdbAdapter, and IRdbAdapter trait.

pub mod irdb_adapter;
pub mod rdb_adapter;
pub mod profile_data_rdb_adapter;
pub mod service_info_rdb_adapter;
pub mod local_service_info_rdb_adapter;

pub use irdb_adapter::IRdbAdapter;
pub use rdb_adapter::RdbAdapter;
pub use profile_data_rdb_adapter::ProfileDataRdbAdapter;
pub use service_info_rdb_adapter::ServiceInfoRdbAdapter;
pub use local_service_info_rdb_adapter::LocalServiceInfoRdbAdapter;
