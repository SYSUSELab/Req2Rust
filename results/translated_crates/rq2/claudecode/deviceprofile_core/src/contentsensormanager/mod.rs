// Copyright (c) 2024-2025 Huawei Device Co., Ltd.
// Translated from C++ content sensor manager module
//
// Module declaration. Exports ContentSensorManager, Collector,
// and all concrete collector implementations.

pub mod collector;
pub mod content_sensor_manager;
pub mod collaboration_info_collector;
pub mod dms_info_collector;
pub mod pasteboard_info_collector;
pub mod switch_status_collector;
pub mod syscap_info_collector;
pub mod system_info_collector;

pub use collector::{Collector, CollectorManager};
pub use content_sensor_manager::ContentSensorManager;
pub use collaboration_info_collector::CollaborationInfoCollector;
pub use dms_info_collector::DmsInfoCollector;
pub use pasteboard_info_collector::PasteboardInfoCollector;
pub use switch_status_collector::SwitchStatusCollector;
pub use syscap_info_collector::SyscapInfoCollector;
pub use system_info_collector::SystemInfoCollector;
