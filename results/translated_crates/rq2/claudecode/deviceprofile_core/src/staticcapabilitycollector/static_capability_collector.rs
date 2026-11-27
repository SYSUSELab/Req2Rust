// Copyright (c) 2024-2025 Huawei Device Co., Ltd.
// Translated from: staticcapabilitycollector/static_capability_collector.h / .cpp

use std::sync::Mutex;
use log::info;
use once_cell::sync::OnceCell;

use crate::common::errors::{DpError, DpResult};
use crate::distributed_device_profile::interfaces::*;

static INSTANCE: OnceCell<StaticCapabilityCollector> = OnceCell::new();

pub struct StaticCapabilityCollector {
    is_inited: Mutex<bool>,
}

impl StaticCapabilityCollector {
    pub fn instance() -> &'static StaticCapabilityCollector {
        INSTANCE.get_or_init(|| StaticCapabilityCollector {
            is_inited: Mutex::new(false),
        })
    }

    pub fn init(&self) -> DpResult<()> {
        let mut inited = self.is_inited.lock().map_err(|_| DpError::StaticCapabilityCollectorInitFail)?;
        *inited = true;
        info!("StaticCapabilityCollector init success");
        Ok(())
    }

    pub fn uninit(&self) -> DpResult<()> {
        let mut inited = self.is_inited.lock().map_err(|_| DpError::StaticCapabilityCollectorInitFail)?;
        *inited = false;
        info!("StaticCapabilityCollector uninit success");
        Ok(())
    }

    pub fn collect_static_capability(&self) -> DpResult<Vec<CharacteristicProfile>> {
        info!("Collecting static capability");
        let mut profiles = Vec::new();
        let profile = CharacteristicProfile {
            characteristic_key: STATIC_CHARACTERISTIC_KEY.to_string(),
            characteristic_value: "static_caps".to_string(),
            ..Default::default()
        };
        profiles.push(profile);
        Ok(profiles)
    }
}
