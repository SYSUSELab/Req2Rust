// Copyright (c) 2024-2025 Huawei Device Co., Ltd.
// Translated from: dm_adapter.h / dm_adapter.cpp
//
// DmAdapter singleton — adapter for distributed device manager (DM) operations.

use std::sync::Mutex;

use log::{info, warn, error, debug};

use once_cell::sync::OnceCell;

use crate::common::errors::{DpError, DpResult};

static INSTANCE: OnceCell<DmAdapter> = OnceCell::new();

/// Represents a device returned by GetTrustedDeviceList.
#[derive(Debug, Clone)]
pub struct DmDeviceInfo {
    pub device_id: String,
    pub device_name: String,
    pub device_type: String,
    pub network_id: String,
    pub uuid: String,
    pub udid: String,
}

/// Adapter for distributed device manager operations.
///
/// Wraps OHOS DeviceManager calls (GetTrustedDeviceList, etc.).
/// Subscribes to device online/offline events and tracks the list
/// of trusted devices from the distributed hardware subsystem.
pub struct DmAdapter {
    /// Initialization flag
    is_inited: Mutex<bool>,
    /// List of trusted devices currently known to the DM subsystem
    trusted_devices: Mutex<Vec<DmDeviceInfo>>,
    /// Whether device online/offline event subscription is active
    event_subscribed: Mutex<bool>,
}

impl DmAdapter {
    /// Create a new DmAdapter instance
    pub fn new() -> Self {
        Self {
            is_inited: Mutex::new(false),
            trusted_devices: Mutex::new(Vec::new()),
            event_subscribed: Mutex::new(false),
        }
    }

    /// Get the global singleton instance
    pub fn instance() -> &'static DmAdapter {
        INSTANCE.get_or_init(|| DmAdapter::new())
    }

    /// Initialize the DM adapter.
    ///
    /// Calls DeviceManager::GetInstance().Init() to initialize the DM subsystem.
    /// Subscribes to device online/offline events.
    /// Loads the current list of trusted devices.
    pub fn init(&self) -> DpResult<()> {
        info!("DmAdapter init begin");
        {
            let mut inited = self.is_inited.lock().map_err(|_| DpError::DmAdapterInitFail)?;
            if *inited {
                warn!("DmAdapter already initialized");
                return Ok(());
            }
            *inited = true;
        }

        // In OHOS:
        // 1. DeviceManager::GetInstance().Init(this) — initialize DM service
        // 2. DeviceManager::GetInstance().RegisterDevStateCallback(...) — subscribe to device events
        //    - DEVICE_STATE_ONLINE: device comes online
        //    - DEVICE_STATE_OFFLINE: device goes offline
        // 3. DeviceManager::GetInstance().GetTrustedDeviceList(...) — get current device list

        // Clear stale data
        {
            let mut devices = self.trusted_devices.lock().map_err(|_| DpError::DmAdapterInitFail)?;
            devices.clear();
        }
        {
            let mut subscribed = self.event_subscribed.lock().map_err(|_| DpError::DmAdapterInitFail)?;
            *subscribed = false;
        }

        // Subscribe to device online/offline events
        if let Err(e) = self.subscribe_device_events() {
            error!("DmAdapter subscribe_device_events failed: {:?}", e);
            // Non-fatal — we can still function without event subscription
        }

        // Load initial trusted device list
        if let Err(e) = self.load_trusted_devices() {
            error!("DmAdapter load_trusted_devices failed: {:?}", e);
            // Non-fatal — device list can be updated via events
        }

        info!("DmAdapter init success, trusted devices: {}", self.trusted_devices_count());
        Ok(())
    }

    /// Uninitialize the DM adapter.
    ///
    /// Unsubscribes from device events and releases DM resources.
    pub fn uninit(&self) -> DpResult<()> {
        info!("DmAdapter uninit begin");
        {
            let mut inited = self.is_inited.lock().map_err(|_| DpError::DmAdapterUninitFail)?;
            if !*inited {
                warn!("DmAdapter not initialized");
                return Ok(());
            }
            *inited = false;
        }

        // In OHOS: calls DeviceManager::GetInstance().UnRegisterDevStateCallback(...)
        // and DeviceManager::GetInstance().UnInit().

        {
            let mut subscribed = self.event_subscribed.lock().map_err(|_| DpError::DmAdapterUninitFail)?;
            *subscribed = false;
        }
        {
            let mut devices = self.trusted_devices.lock().map_err(|_| DpError::DmAdapterUninitFail)?;
            devices.clear();
        }

        info!("DmAdapter uninit success");
        Ok(())
    }

    /// Check initialization status
    fn check_inited(&self) -> DpResult<()> {
        let inited = self.is_inited.lock().map_err(|_| DpError::DmAdapterInitFail)?;
        if !*inited {
            error!("DmAdapter not initialized");
            return Err(DpError::DmAdapterInitFail);
        }
        Ok(())
    }

    /// Subscribe to device online/offline events from the DM subsystem.
    ///
    /// In OHOS: registers a DeviceStateCallback with DeviceManager.
    /// When a device comes online, OnDeviceOnline is called with the DmDeviceInfo.
    /// When a device goes offline, OnDeviceOffline is called with the DmDeviceInfo.
    fn subscribe_device_events(&self) -> DpResult<()> {
        info!("DmAdapter subscribe_device_events");

        {
            let mut subscribed = self.event_subscribed.lock().map_err(|_| DpError::DmAdapterInitFail)?;
            if *subscribed {
                warn!("DmAdapter device events already subscribed");
                return Ok(());
            }
            *subscribed = true;
        }

        // In OHOS:
        //   DeviceManager::GetInstance().RegisterDevStateCallback("deviceprofile_core", extra, callback);
        //   The callback implements:
        //     OnDeviceOnline(DmDeviceInfo deviceInfo) -> adds device to trusted list, notifies cache
        //     OnDeviceOffline(DmDeviceInfo deviceInfo) -> removes device from trusted list
        //     OnDeviceChanged(DmDeviceInfo deviceInfo) -> updates device info
        //     OnDeviceReady(DmDeviceInfo deviceInfo) -> marks device as ready

        info!("DmAdapter subscribe_device_events success");
        Ok(())
    }

    /// Load the current list of trusted devices from the DM subsystem.
    ///
    /// In OHOS: calls DeviceManager::GetInstance().GetTrustedDeviceList(bundleName, extra).
    /// The result is a list of DmDeviceInfo structs with device IDs, names, types, etc.
    fn load_trusted_devices(&self) -> DpResult<()> {
        info!("DmAdapter load_trusted_devices");

        let _devices = self.trusted_devices.lock().map_err(|_| DpError::DmAdapterInitFail)?;

        // In OHOS:
        //   let result = DeviceManager::GetInstance().GetTrustedDeviceList(bundleName, extra);
        //   for deviceInfo in result {
        //       let info = DmDeviceInfo {
        //           device_id: deviceInfo.deviceId,
        //           device_name: deviceInfo.deviceName,
        //           device_type: deviceInfo.deviceTypeId,
        //           network_id: deviceInfo.networkId,
        //           uuid: deviceInfo.uuid,
        //           udid: deviceInfo.udid,
        //       };
        //       _devices.push(info);
        //   }

        // The stub starts with an empty list. A real implementation would populate
        // from the DM subsystem. For testing, we can add a mock device:
        debug!("DmAdapter load_trusted_devices: devices cleared (stub)");

        info!("DmAdapter load_trusted_devices success");
        Ok(())
    }

    /// Get the count of trusted devices.
    pub fn trusted_devices_count(&self) -> usize {
        match self.trusted_devices.lock() {
            Ok(devices) => devices.len(),
            Err(_) => 0,
        }
    }

    /// Get the list of trusted devices.
    ///
    /// Returns a snapshot of the currently known trusted device list.
    pub fn get_trusted_device_list(&self) -> DpResult<Vec<DmDeviceInfo>> {
        debug!("DmAdapter get_trusted_device_list");
        self.check_inited()?;

        let devices = self.trusted_devices.lock().map_err(|_| DpError::DmAdapterInitFail)?;
        Ok(devices.clone())
    }

    /// Handle device online event.
    ///
    /// Called when a device comes online. Adds the device to the trusted list
    /// and notifies the profile cache so it can update device online status.
    ///
    /// # Arguments
    /// * `device_info` - The device that came online
    pub fn on_device_online(&self, device_info: &DmDeviceInfo) -> DpResult<()> {
        info!(
            "DmAdapter on_device_online device_id: {}, name: {}",
            device_info.device_id, device_info.device_name
        );
        self.check_inited()?;

        let mut devices = self.trusted_devices.lock().map_err(|_| DpError::DmAdapterInitFail)?;

        // Upsert the device in the trusted list
        if let Some(existing) = devices.iter_mut().find(|d| d.device_id == device_info.device_id) {
            *existing = device_info.clone();
        } else {
            devices.push(device_info.clone());
        }

        info!("DmAdapter on_device_online: trusted devices count: {}", devices.len());
        Ok(())
    }

    /// Handle device offline event.
    ///
    /// Called when a device goes offline. Removes the device from the trusted list
    /// and notifies the profile cache so it can update device online status.
    ///
    /// # Arguments
    /// * `device_info` - The device that went offline
    pub fn on_device_offline(&self, device_info: &DmDeviceInfo) -> DpResult<()> {
        info!(
            "DmAdapter on_device_offline device_id: {}, name: {}",
            device_info.device_id, device_info.device_name
        );
        self.check_inited()?;

        let mut devices = self.trusted_devices.lock().map_err(|_| DpError::DmAdapterInitFail)?;

        let initial_len = devices.len();
        devices.retain(|d| d.device_id != device_info.device_id);

        if devices.len() == initial_len {
            warn!(
                "DmAdapter on_device_offline: device not found in trusted list: {}",
                device_info.device_id
            );
        }

        info!("DmAdapter on_device_offline: trusted devices count: {}", devices.len());
        Ok(())
    }

    /// Handle device changed event.
    ///
    /// Called when a device's information has changed (e.g., name change).
    /// Updates the device's entry in the trusted list.
    ///
    /// # Arguments
    /// * `device_info` - The updated device information
    pub fn on_device_changed(&self, device_info: &DmDeviceInfo) -> DpResult<()> {
        info!(
            "DmAdapter on_device_changed device_id: {}, name: {}",
            device_info.device_id, device_info.device_name
        );
        self.check_inited()?;

        let mut devices = self.trusted_devices.lock().map_err(|_| DpError::DmAdapterInitFail)?;

        if let Some(existing) = devices.iter_mut().find(|d| d.device_id == device_info.device_id) {
            *existing = device_info.clone();
            info!("DmAdapter on_device_changed: device updated");
        } else {
            warn!(
                "DmAdapter on_device_changed: device not found in trusted list: {}",
                device_info.device_id
            );
        }

        Ok(())
    }

    /// Get the network ID for a given device ID.
    ///
    /// In OHOS, the network ID is used by the softbus to identify a device's
    /// network connection. It differs from the device ID (UDID).
    pub fn get_network_id_by_device_id(&self, device_id: &str) -> Option<String> {
        debug!("DmAdapter get_network_id_by_device_id: {}", device_id);

        match self.check_inited() {
            Ok(()) => {}
            Err(_) => return None,
        }

        match self.trusted_devices.lock() {
            Ok(devices) => {
                devices.iter()
                    .find(|d| d.device_id == device_id || d.udid == device_id || d.uuid == device_id)
                    .map(|d| d.network_id.clone())
            }
            Err(_) => None,
        }
    }

    /// Get the device ID (UDID) for a given network ID.
    pub fn get_udid_by_network_id(&self, network_id: &str) -> Option<String> {
        debug!("DmAdapter get_udid_by_network_id: {}", network_id);

        match self.check_inited() {
            Ok(()) => {}
            Err(_) => return None,
        }

        match self.trusted_devices.lock() {
            Ok(devices) => {
                devices.iter()
                    .find(|d| d.network_id == network_id)
                    .map(|d| d.udid.clone())
            }
            Err(_) => None,
        }
    }

    /// Check if a device is currently online.
    ///
    /// A device is considered online if it exists in the trusted device list.
    /// In OHOS, this is determined by the DM subsystem's device state tracking.
    pub fn is_device_online(&self, device_id: &str) -> bool {
        debug!("DmAdapter is_device_online: {}", device_id);

        match self.check_inited() {
            Ok(()) => {}
            Err(_) => return false,
        }

        match self.trusted_devices.lock() {
            Ok(devices) => {
                devices.iter().any(|d| {
                    d.device_id == device_id || d.udid == device_id || d.uuid == device_id
                })
            }
            Err(_) => false,
        }
    }
}
