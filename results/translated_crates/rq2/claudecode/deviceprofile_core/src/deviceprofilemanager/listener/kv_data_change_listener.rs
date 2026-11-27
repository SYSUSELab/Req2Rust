// Copyright (c) 2024-2025 Huawei Device Co., Ltd.
// Translated from: include/deviceprofilemanager/listener/kv_data_change_listener.h
//
// KvDataChangeListener — observes KV store data changes and notifies
// profile change subscriptions when insert/update/delete events occur.

use std::collections::{HashMap, HashSet};
use std::sync::Mutex;

use log::{debug, error, info, warn};

use crate::common::errors::{DpError, DpResult};
use crate::distributed_device_profile::interfaces::*;

use super::super::device_profile_manager::KvEntry;

// ---------------------------------------------------------------------------
// Constants
// ---------------------------------------------------------------------------

const TAG: &str = "KvDataChangeListener";

// ---------------------------------------------------------------------------
// ProfileChangeNotifier trait — callback interface for notifying listeners
// when profile data changes. In C++ this ties into the subscribe system.
// ---------------------------------------------------------------------------

/// Trait for delivering profile change notifications to subscribers.
pub trait ProfileChangeNotifier: Send + Sync {
    /// Notify that a profile has changed (added / updated / deleted).
    fn notify_profile_change(
        &self,
        change_type: ChangeType,
        profile_type: ProfileType,
        entries: &[KvEntry],
    );

    /// Notify a switch status change for a given network device.
    fn notify_switch_change(
        &self,
        network_id: &str,
        switch_value: u32,
    );
}

// ---------------------------------------------------------------------------
// KvDataChangeListener
// ---------------------------------------------------------------------------

/// Listener that observes KV store data changes and translates them into
/// higher-level profile change notifications.
pub struct KvDataChangeListener {
    /// Identifier of the KV store this listener is attached to.
    store_id: String,

    /// Registered notifiers that receive profile change events.
    notifiers: Mutex<Vec<Box<dyn ProfileChangeNotifier>>>,
}

impl KvDataChangeListener {
    /// Create a new KvDataChangeListener for the given store.
    pub fn new(store_id: &str) -> Self {
        Self {
            store_id: store_id.to_string(),
            notifiers: Mutex::new(Vec::new()),
        }
    }

    /// Register a notifier to receive change events.
    pub fn register_notifier(&self, notifier: Box<dyn ProfileChangeNotifier>) {
        if let Ok(mut guard) = self.notifiers.lock() {
            guard.push(notifier);
        }
    }

    // ------------------------------------------------------------------
    // OnChange — main data change callback
    // Called by the KV store when entries are inserted/updated/deleted.
    // Matches C++ KvDataChangeListener::OnChange(ChangeNotification).
    // ------------------------------------------------------------------

    pub fn on_change(
        &self,
        insert_records: &[KvEntry],
        update_records: &[KvEntry],
        delete_records: &[KvEntry],
        _device_id: &str,
    ) {
        debug!(
            "{}: on_change storeId={} inserts={} updates={} deletes={}",
            TAG,
            self.store_id,
            insert_records.len(),
            update_records.len(),
            delete_records.len()
        );

        if !insert_records.is_empty() {
            self.handle_add_change(insert_records);
        }
        if !update_records.is_empty() {
            self.handle_update_change(update_records);
        }
        if !delete_records.is_empty() {
            self.handle_delete_change(delete_records);
        }
    }

    // ------------------------------------------------------------------
    // OnSwitchChange — KV store switch notification callback
    // ------------------------------------------------------------------

    pub fn on_switch_change(
        &self,
        network_id: &str,
        switch_value: u32,
    ) {
        info!(
            "{}: on_switch_change storeId={} netId={} switchVal={}",
            TAG,
            self.store_id,
            network_id,
            switch_value
        );

        self.handle_switch_update_change(network_id, switch_value);
    }

    // ------------------------------------------------------------------
    // Private handlers
    // ------------------------------------------------------------------

    fn handle_add_change(&self, insert_records: &[KvEntry]) {
        debug!(
            "{}: handle_add_change count={}",
            TAG,
            insert_records.len()
        );

        let mut entries_map: HashMap<String, String> = HashMap::new();
        self.filter_entries(insert_records, &mut entries_map, false);

        // Figure out which profile type is affected by each key prefix.
        let (device_entries, svc_entries, char_entries) =
            self.classify_entries(&entries_map);

        let notifiers = self.notifiers.lock().unwrap();
        for n in notifiers.iter() {
            if !device_entries.is_empty() {
                n.notify_profile_change(
                    ChangeType::Add,
                    ProfileType::DeviceProfile,
                    &device_entries,
                );
            }
            if !svc_entries.is_empty() {
                n.notify_profile_change(
                    ChangeType::Add,
                    ProfileType::ServiceProfile,
                    &svc_entries,
                );
            }
            if !char_entries.is_empty() {
                n.notify_profile_change(
                    ChangeType::Add,
                    ProfileType::CharProfile,
                    &char_entries,
                );
            }
        }
    }

    fn handle_update_change(&self, update_records: &[KvEntry]) {
        debug!(
            "{}: handle_update_change count={}",
            TAG,
            update_records.len()
        );

        let mut entries_map: HashMap<String, String> = HashMap::new();
        self.filter_entries(update_records, &mut entries_map, false);

        let (device_entries, svc_entries, char_entries) =
            self.classify_entries(&entries_map);

        let notifiers = self.notifiers.lock().unwrap();
        for n in notifiers.iter() {
            if !device_entries.is_empty() {
                n.notify_profile_change(
                    ChangeType::Update,
                    ProfileType::DeviceProfile,
                    &device_entries,
                );
            }
            if !svc_entries.is_empty() {
                n.notify_profile_change(
                    ChangeType::Update,
                    ProfileType::ServiceProfile,
                    &svc_entries,
                );
            }
            if !char_entries.is_empty() {
                n.notify_profile_change(
                    ChangeType::Update,
                    ProfileType::CharProfile,
                    &char_entries,
                );
            }
        }
    }

    fn handle_delete_change(&self, delete_records: &[KvEntry]) {
        debug!(
            "{}: handle_delete_change count={}",
            TAG,
            delete_records.len()
        );

        let mut entries_map: HashMap<String, String> = HashMap::new();
        self.filter_entries(delete_records, &mut entries_map, true);

        let (device_entries, svc_entries, char_entries) =
            self.classify_entries(&entries_map);

        let notifiers = self.notifiers.lock().unwrap();
        for n in notifiers.iter() {
            if !device_entries.is_empty() {
                n.notify_profile_change(
                    ChangeType::Delete,
                    ProfileType::DeviceProfile,
                    &device_entries,
                );
            }
            if !svc_entries.is_empty() {
                n.notify_profile_change(
                    ChangeType::Delete,
                    ProfileType::ServiceProfile,
                    &svc_entries,
                );
            }
            if !char_entries.is_empty() {
                n.notify_profile_change(
                    ChangeType::Delete,
                    ProfileType::CharProfile,
                    &char_entries,
                );
            }
        }
    }

    fn handle_switch_update_change(
        &self,
        network_id: &str,
        switch_value: u32,
    ) {
        debug!(
            "{}: handle_switch_update_change netId={} val={}",
            TAG,
            network_id,
            switch_value
        );

        let notifiers = self.notifiers.lock().unwrap();
        for n in notifiers.iter() {
            n.notify_switch_change(network_id, switch_value);
        }
    }

    /// Convert cloud change keys to entries (used for cloud sync data changes).
    pub fn convert_cloud_change_data_to_entries(
        &self,
        _keys: &[String],
    ) -> Vec<KvEntry> {
        // Stub: in C++ this reads the actual values from the DB.
        Vec::new()
    }

    /// Generate a switch notify event (called by C++ GenerateSwitchNotify).
    pub fn generate_switch_notify(
        &self,
        udid: &str,
        service_name: &str,
        characteristic_key: &str,
        characteristic_value: &str,
        change_type: ChangeType,
    ) -> DpResult<()> {
        info!(
            "{}: generate_switch_notify udid={} svc={} key={} type={:?}",
            TAG,
            udid,
            service_name,
            characteristic_key,
            change_type
        );

        let notifiers = self.notifiers.lock().unwrap();
        for n in notifiers.iter() {
            let entries = vec![KvEntry {
                key: format!(
                    "CHAR_#{}#{}#{}",
                    udid, service_name, characteristic_key
                ),
                value: characteristic_value.to_string(),
            }];
            n.notify_profile_change(
                change_type,
                ProfileType::CharProfile,
                &entries,
            );
        }

        Ok(())
    }

    // ------------------------------------------------------------------
    // Internal helpers
    // ------------------------------------------------------------------

    /// Filter entries, optionally marking them for deletion.
    fn filter_entries(
        &self,
        records: &[KvEntry],
        entries_map: &mut HashMap<String, String>,
        is_delete: bool,
    ) {
        for entry in records {
            if is_delete {
                // For deletes, we only need the key — no value required.
                entries_map.insert(entry.key.clone(), String::new());
            } else {
                entries_map
                    .insert(entry.key.clone(), entry.value.clone());
            }
        }
    }

    /// Classify KV entries by prefix into device, service, and characteristic
    /// buckets, returning three Vec<KvEntry>.
    fn classify_entries(
        &self,
        entries_map: &HashMap<String, String>,
    ) -> (Vec<KvEntry>, Vec<KvEntry>, Vec<KvEntry>) {
        let mut device_entries = Vec::new();
        let mut svc_entries = Vec::new();
        let mut char_entries = Vec::new();

        for (key, value) in entries_map {
            if key.starts_with("DEV_") || key.starts_with("DEV#") {
                device_entries.push(KvEntry {
                    key: key.clone(),
                    value: value.clone(),
                });
            } else if key.starts_with("SVR_") || key.starts_with("SVR#") {
                svc_entries.push(KvEntry {
                    key: key.clone(),
                    value: value.clone(),
                });
            } else if key.starts_with("CHAR_") || key.starts_with("CHAR#") {
                char_entries.push(KvEntry {
                    key: key.clone(),
                    value: value.clone(),
                });
            }
        }

        (device_entries, svc_entries, char_entries)
    }
}
