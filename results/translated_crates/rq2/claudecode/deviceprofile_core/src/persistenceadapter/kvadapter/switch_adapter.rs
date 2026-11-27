// Copyright (c) 2024-2025 Huawei Device Co., Ltd.
// Translated from: persistenceadapter/kvadapter/switch_adapter.h / switch_adapter.cpp
//
// SwitchAdapter singleton wrapping switch KV data operations.

use std::sync::{Arc, Mutex};

use log::{info, warn, error, debug};
use once_cell::sync::OnceCell;

use crate::common::errors::{DpError, DpResult};
use crate::common::dp_services_constants::*;
use crate::persistenceadapter::kvadapter::ikv_adapter::KvDataChangeListener;

/// Result type for switch operations returning (value, length).
pub type SwitchResult = (u32, u32);

/// Singleton SwitchAdapter wrapping switch KV data operations.
pub struct SwitchAdapter {
    observer: Mutex<Option<Box<dyn KvDataChangeListener>>>,
}

static INSTANCE: OnceCell<SwitchAdapter> = OnceCell::new();

impl SwitchAdapter {
    pub fn instance() -> &'static SwitchAdapter {
        INSTANCE.get_or_init(|| SwitchAdapter::new())
    }

    pub fn new() -> Self {
        debug!("SwitchAdapter constructed");
        SwitchAdapter {
            observer: Mutex::new(None),
        }
    }

    /// Initialize the switch adapter. Creates a default KvDataChangeListener if none exists.
    pub fn init(&self) -> DpResult<()> {
        info!("called");
        let mut observer_guard = self.observer.lock().unwrap();
        if observer_guard.is_none() {
            // In C++, creates KvDataChangeListener(EMPTY_STRING)
            *observer_guard = Some(Box::new(SwitchDataChangeListener::new()));
        }
        Ok(())
    }

    /// Uninitialize the switch adapter.
    pub fn uninit(&self) -> DpResult<()> {
        info!("called");
        Ok(())
    }

    /// Put switch data for an application.
    /// In OHOS: calls DistributedKvDataManager::PutSwitch with appId, value, and length.
    pub fn put_switch(&self, app_id: &str, value: u32, length: u16) -> DpResult<()> {
        debug!("called");
        if app_id.is_empty() {
            error!("params are invalid");
            return Err(DpError::InvalidParams);
        }
        // In OHOS: calls kvDataMgr_.PutSwitch(appID, switchData)
        // For Rust, this is a placeholder abstraction.
        // The actual implementation would call into the OHOS distributed KV data manager.
        info!("PutSwitch: appId={}, value={}, length={}", app_id, value, length);
        Ok(())
    }

    /// Get switch data for an application from a specific network device.
    /// In OHOS: calls DistributedKvDataManager::GetSwitch with appId and networkId.
    pub fn get_switch(&self, app_id: &str, network_id: &str) -> DpResult<SwitchResult> {
        debug!("called");
        if app_id.is_empty() || network_id.is_empty() {
            error!("params are invalid");
            return Err(DpError::InvalidParams);
        }
        // In OHOS: calls kvDataMgr_.GetSwitch(appID, networkId)
        // Returns a pair of (value, length).
        // For Rust, this is a placeholder abstraction returning defaults.
        info!("GetSwitch: appId={}, networkId={}", app_id, network_id);
        Ok((0, 0))
    }

    /// Subscribe to switch data changes for an application.
    /// In OHOS: calls DistributedKvDataManager::SubscribeSwitchData with appId and observer.
    pub fn subscribe_switch_data(&self, app_id: &str) -> DpResult<()> {
        info!("called");
        if app_id.is_empty() {
            error!("appid is empty");
            return Err(DpError::InvalidParams);
        }
        let observer_guard = self.observer.lock().unwrap();
        if observer_guard.is_none() {
            error!("observer_ is empty");
            return Err(DpError::InvalidParams);
        }
        // In OHOS: calls kvDataMgr_.SubscribeSwitchData(appID, observer_)
        info!("SubscribeSwitchData: appId={}", app_id);
        Ok(())
    }

    /// Unsubscribe from switch data changes for an application.
    /// In OHOS: calls DistributedKvDataManager::UnsubscribeSwitchData with appId and observer.
    pub fn unsubscribe_switch_data(&self, app_id: &str) -> DpResult<()> {
        info!("called");
        if app_id.is_empty() {
            error!("appid is empty");
            return Err(DpError::InvalidParams);
        }
        let observer_guard = self.observer.lock().unwrap();
        // In OHOS: calls kvDataMgr_.UnsubscribeSwitchData(appID, observer_)
        info!("UnsubscribeSwitchData: appId={}", app_id);
        Ok(())
    }
}

/// Default KvDataChangeListener for switch data changes.
struct SwitchDataChangeListener;

impl SwitchDataChangeListener {
    fn new() -> Self {
        SwitchDataChangeListener
    }
}

impl KvDataChangeListener for SwitchDataChangeListener {
    fn on_change(&self, entries: &[(String, String)]) {
        debug!("SwitchDataChangeListener::on_change called with {} entries", entries.len());
    }
}
