// Copyright (c) 2024-2025 Huawei Device Co., Ltd.
// Translated from: include/deviceprofilemanager/listener/sync_subscriber_death_recipient.h
//
// SyncSubscriberDeathRecipient — handles death of sync subscribers.
// When a sync subscriber process dies, this recipient cleans up the
// associated listeners and resources.

use std::sync::Mutex;

use log::{debug, error, info, warn};

use crate::common::errors::DpResult;

// ---------------------------------------------------------------------------
// Constants
// ---------------------------------------------------------------------------

const TAG: &str = "SyncSubscriberDeathRecipient";

// ---------------------------------------------------------------------------
// SyncSubscriberDeathCallback trait
// ---------------------------------------------------------------------------

/// Called when a sync subscriber's remote object dies.
pub trait SyncSubscriberDeathCallback: Send + Sync {
    /// Handle the death of a sync subscriber identified by `subscriber_id`.
    fn on_subscriber_died(&self, subscriber_id: &str);
}

// ---------------------------------------------------------------------------
// SyncSubscriberDeathRecipient
// ---------------------------------------------------------------------------

/// Receives `on_remote_died()` when a sync subscriber process terminates.
/// Cleans up the subscriber's sync listeners and associated resources.
pub struct SyncSubscriberDeathRecipient {
    /// Callback to invoke when a subscriber dies.
    death_callback: Mutex<Option<Box<dyn SyncSubscriberDeathCallback>>>,

    /// Mutex serialising death handling.
    death_mutex: Mutex<()>,
}

impl SyncSubscriberDeathRecipient {
    /// Create a new SyncSubscriberDeathRecipient.
    pub fn new() -> Self {
        Self {
            death_callback: Mutex::new(None),
            death_mutex: Mutex::new(()),
        }
    }

    /// Set the callback to invoke when a subscriber dies.
    pub fn set_death_callback(
        &self,
        callback: Box<dyn SyncSubscriberDeathCallback>,
    ) {
        let mut guard = self.death_callback.lock().unwrap();
        *guard = Some(callback);
    }

    // ------------------------------------------------------------------
    // OnRemoteDied — called when a sync subscriber process dies
    // ------------------------------------------------------------------

    /// Called when the remote object representing a sync subscriber dies.
    /// The `subscriber_id` identifies the subscriber that died.
    pub fn on_remote_died(&self, subscriber_id: &str) {
        warn!(
            "{}: on_remote_died called for subscriberId={}",
            TAG,
            subscriber_id
        );

        let _lock = match self.death_mutex.lock() {
            Ok(l) => l,
            Err(e) => {
                error!(
                    "{}: failed to lock death_mutex: {:?}",
                    TAG, e
                );
                return;
            }
        };

        let callback_guard = match self.death_callback.lock() {
            Ok(g) => g,
            Err(e) => {
                error!(
                    "{}: failed to lock death_callback: {:?}",
                    TAG, e
                );
                return;
            }
        };

        match *callback_guard {
            Some(ref callback) => {
                info!(
                    "{}: invoking death callback for subscriberId={}",
                    TAG,
                    subscriber_id
                );
                callback.on_subscriber_died(subscriber_id);
            }
            None => {
                warn!(
                    "{}: no death_callback set for subscriberId={}",
                    TAG,
                    subscriber_id
                );
            }
        }
    }

    /// Remove all sync listeners associated with a dead subscriber.
    /// In C++ this calls ProfileCache::GetInstance().RemoveSyncListener().
    pub fn cleanup_subscriber(
        &self,
        subscriber_id: &str,
    ) -> DpResult<()> {
        info!(
            "{}: cleanup_subscriber subscriberId={}",
            TAG,
            subscriber_id
        );

        let _lock = self.death_mutex.lock().map_err(|e| {
            error!(
                "{}: failed to lock death_mutex: {:?}",
                TAG, e
            );
            crate::common::errors::DpError::SyncFail
        })?;

        // In the C++ implementation, the profile cache removes all
        // sync listeners associated with the dead subscriber.
        // Here we notify the callback which handles the removal.
        let callback_guard = self.death_callback.lock().map_err(|e| {
            error!(
                "{}: failed to lock death_callback: {:?}",
                TAG, e
            );
            crate::common::errors::DpError::SyncFail
        })?;

        if let Some(ref callback) = *callback_guard {
            callback.on_subscriber_died(subscriber_id);
        }

        debug!(
            "{}: cleanup_subscriber complete for subscriberId={}",
            TAG,
            subscriber_id
        );
        Ok(())
    }
}

impl Default for SyncSubscriberDeathRecipient {
    fn default() -> Self {
        Self::new()
    }
}
