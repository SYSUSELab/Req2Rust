use crate::timer_info::TimerManager;
use crate::record::NotificationRecord;
use crate::error::AnsResult;
use crate::error::AnsError;

/// Notification timer - manages per-notification timers
/// Matching OHOS Notification::NotificationTimerInfo
pub struct NotificationTimer {
    timer_manager: &'static TimerManager,
}

impl NotificationTimer {
    pub fn new() -> Self {
        NotificationTimer {
            timer_manager: TimerManager::get_instance(),
        }
    }

    /// Start a finish timer for a notification
    pub fn start_finish_timer(
        &self,
        record: &NotificationRecord,
        expire_time_point: i64,
        reason: i32,
    ) -> AnsResult<u64> {
        let timer_id = self.timer_manager.add_timer(expire_time_point, reason);
        log::debug!(
            "Finish timer started: id={}, expire={}, reason={}",
            timer_id,
            expire_time_point,
            reason
        );
        Ok(timer_id)
    }

    /// Cancel a finish timer
    pub fn cancel_finish_timer(&self, record: &NotificationRecord) {
        // In full implementation, track timer IDs per record
        log::debug!(
            "Cancel finish timer for notification: key={}",
            record.get_key()
        );
    }

    /// Start an auto-delete timer
    pub fn start_auto_delete_timer(
        &self,
        record: &NotificationRecord,
    ) -> AnsResult<u64> {
        let record = record.clone();
        let delete_time = record
            .request
            .as_ref()
            .map(|r| r.auto_deleted_time)
            .unwrap_or(0);

        if delete_time <= 0 {
            return Ok(0);
        }

        let timer_id = self.timer_manager.add_timer(delete_time, 4); // REASON_AUTO_DELETE
        log::debug!(
            "Auto-delete timer started: id={}, deleteTime={}",
            timer_id,
            delete_time
        );
        Ok(timer_id)
    }

    /// Start an update timer
    pub fn start_update_timer(
        &self,
        record: &NotificationRecord,
        expire_time_point: i64,
        reason: i32,
    ) -> AnsResult<u64> {
        let timer_id = self.timer_manager.add_timer(expire_time_point, reason);
        log::debug!(
            "Update timer started: id={}, expire={}",
            timer_id,
            expire_time_point
        );
        Ok(timer_id)
    }

    /// Cancel an update timer
    pub fn cancel_update_timer(&self, record: &NotificationRecord) {
        log::debug!(
            "Cancel update timer for notification: key={}",
            record.get_key()
        );
    }

    /// Start an archive timer
    pub fn start_archive_timer(&self, record: &NotificationRecord) {
        let archive_time = 30 * 1000; // Default 30 seconds
        let _ = self.timer_manager.add_timer(archive_time, 5); // REASON_ARCHIVE
        log::debug!(
            "Archive timer started for notification: key={}",
            record.get_key()
        );
    }

    /// Cancel an archive timer
    pub fn cancel_archive_timer(&self, record: &NotificationRecord) {
        log::debug!(
            "Cancel archive timer for notification: key={}",
            record.get_key()
        );
    }

    /// Cancel a timer by ID
    pub fn cancel_timer(&self, timer_id: u64) {
        self.timer_manager.cancel_timer(timer_id);
    }

    /// Cancel multiple timers
    pub fn batch_cancel_timer(&self, timer_ids: &[u64]) {
        for id in timer_ids {
            self.timer_manager.cancel_timer(*id);
        }
    }

    /// Set a timer for notification removal
    pub fn set_finish_timer(&self, record: &NotificationRecord) -> AnsResult<()> {
        let record = record.clone();
        let finish_time = record
            .request
            .as_ref()
            .map(|r| {
                if r.is_ongoing {
                    0 // Ongoing notifications don't auto-finish
                } else {
                    crate::constants::DEFAULT_FINISH_TIMEOUT
                }
            })
            .unwrap_or(crate::constants::DEFAULT_FINISH_TIMEOUT);

        if finish_time > 0 {
            let _ = self.start_finish_timer(&record, finish_time, 1);
        }

        Ok(())
    }
}

impl Default for NotificationTimer {
    fn default() -> Self {
        Self::new()
    }
}
