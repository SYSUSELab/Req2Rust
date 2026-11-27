// Copyright (c) 2024-2025 Huawei Device Co., Ltd.
// Translated from: include/deviceprofilemanager/listener/kv_sync_completed_listener.h
//
// KvSyncCompletedListener — handles sync completion callbacks from the KV
// store. When a sync operation completes, this listener notifies all
// registered sync listeners (e.g., the callers of sync_device_profile).

use std::collections::HashMap;
use std::sync::Mutex;

use log::{debug, error, info, warn};

use crate::common::errors::DpResult;

// ---------------------------------------------------------------------------
// Constants
// ---------------------------------------------------------------------------

const TAG: &str = "KvSyncCompletedListener";

// ---------------------------------------------------------------------------
// SyncStatus and related types
// ---------------------------------------------------------------------------

/// Sync status returned by the KV store after a sync operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyncStatus {
    Success = 0,
    Failure = 1,
    Timeout = 2,
    Busy = 3,
    InvalidArgs = 4,
    NetworkError = 5,
    InternalError = 6,
}

/// Map from device ID to sync status.
pub type SyncResults = HashMap<String, SyncStatus>;

/// Map from device ID to KV store status code (integer).
pub type KvSyncResults = HashMap<String, i32>;

// ---------------------------------------------------------------------------
// SyncCompletedNotifier trait — callback interface for notifying
// higher layers when sync completes.
// ---------------------------------------------------------------------------

/// Callback for notifying that a sync operation has completed.
pub trait SyncCompletedNotifier: Send + Sync {
    /// Called when the KV store sync is finished for a set of devices.
    fn on_sync_completed(&self, results: &SyncResults);
}

// ---------------------------------------------------------------------------
// KvSyncCompletedListener
// ---------------------------------------------------------------------------

/// Receives `sync_completed()` callbacks from the KV store.
/// Translates KV-level status codes into `SyncStatus` enum values and
/// forwards the results to registered notifiers.
pub struct KvSyncCompletedListener {
    /// ID of the store whose sync we are monitoring.
    store_id: String,

    /// Registered notifiers that receive sync completion events.
    notifiers: Mutex<Vec<Box<dyn SyncCompletedNotifier>>>,

    /// Sync mutex — serialises sync completion handling (replaces C++ reInitMutex_).
    sync_mutex: Mutex<()>,
}

impl KvSyncCompletedListener {
    /// Create a new KvSyncCompletedListener for the given store.
    pub fn new(store_id: &str) -> Self {
        Self {
            store_id: store_id.to_string(),
            notifiers: Mutex::new(Vec::new()),
            sync_mutex: Mutex::new(()),
        }
    }

    /// Register a notifier to receive sync completion events.
    pub fn register_notifier(
        &self,
        notifier: Box<dyn SyncCompletedNotifier>,
    ) {
        if let Ok(mut guard) = self.notifiers.lock() {
            guard.push(notifier);
        }
    }

    // ------------------------------------------------------------------
    // SyncCompleted — main sync completion callback
    // Called by the KV store framework when a sync operation finishes.
    // Matches C++ KvSyncCompletedListener::SyncCompleted(results).
    // ------------------------------------------------------------------

    /// Called by the KV store when a sync operation completes.
    /// `results` maps device IDs to integer status codes.
    pub fn sync_completed(
        &self,
        results: &KvSyncResults,
    ) {
        info!(
            "{}: sync_completed called for storeId={} results_count={}",
            TAG,
            self.store_id,
            results.len()
        );

        let _lock = match self.sync_mutex.lock() {
            Ok(l) => l,
            Err(e) => {
                error!(
                    "{}: failed to lock sync_mutex: {:?}",
                    TAG, e
                );
                return;
            }
        };

        // Convert integer status codes to SyncStatus enum
        let sync_results = self.convert_results(results);

        // Notify all registered listeners
        self.notify_sync_completed(&sync_results);
    }

    // ------------------------------------------------------------------
    // Private helpers
    // ------------------------------------------------------------------

    /// Convert raw integer KV sync status codes to SyncStatus enum.
    fn convert_results(
        &self,
        results: &KvSyncResults,
    ) -> SyncResults {
        let mut converted = SyncResults::new();

        for (device_id, status_code) in results {
            let sync_status = match *status_code {
                0 => SyncStatus::Success,
                1 => SyncStatus::Failure,
                2 => SyncStatus::Timeout,
                3 => SyncStatus::Busy,
                -1 => SyncStatus::InvalidArgs,
                -2 => SyncStatus::NetworkError,
                _ => SyncStatus::InternalError,
            };

            converted.insert(device_id.clone(), sync_status);

            debug!(
                "{}: sync result deviceId={} status={:?}",
                TAG,
                device_id,
                sync_status
            );
        }

        converted
    }

    /// Notify all registered notifiers about the sync results.
    fn notify_sync_completed(
        &self,
        sync_results: &SyncResults,
    ) {
        if sync_results.is_empty() {
            warn!(
                "{}: sync_results empty, skip notification",
                TAG
            );
            return;
        }

        let notifiers = match self.notifiers.lock() {
            Ok(g) => g,
            Err(e) => {
                error!(
                    "{}: failed to lock notifiers: {:?}",
                    TAG, e
                );
                return;
            }
        };

        for notifier in notifiers.iter() {
            notifier.on_sync_completed(sync_results);
        }

        info!(
            "{}: notified {} listeners for storeId={}",
            TAG,
            notifiers.len(),
            self.store_id
        );
    }

    /// Get the store ID for this listener (for diagnostics).
    pub fn store_id(&self) -> &str {
        &self.store_id
    }
}
