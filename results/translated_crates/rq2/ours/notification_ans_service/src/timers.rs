pub use crate::*;

use std::sync::Arc;

pub const INVALID_TIMER_ID: i32 = 0;

pub(crate) trait RawTimerService: Send + Sync {
    fn create_timer(&self, expiry: i64, callback: Box<dyn FnOnce()>) -> Result<i32, crate::ErrCode>;
    fn cancel_timer(&self, timer_id: i32);
}

pub(crate) trait TimerCallback: Send + Sync {
    fn on_trigger(&self, record: &crate::NotificationRecord, reason: i32);
    fn trigger_auto_delete(&self, id: i32, label: &str, reason: i32) {
        // default implementation, should be overridden
        let _ = (id, label, reason);
    }
}

pub trait EventReporter: Send + Sync {
    /// Called when a delete timer creation fails (scene, branch, error_code, reason, message)
    fn report_delete_failed_event(&self, scene: i32, branch: i32, error_code: ErrCode, reason: i32, message: &str);
    /// Called by the auto-delete callback when finish_status != -1
    fn report_finish_status(&self, record: &NotificationRecord, finish_status: i32);
}

pub struct NoopEventReporter;
impl EventReporter for NoopEventReporter {
    fn report_delete_failed_event(&self, _scene: i32, _branch: i32, _error_code: ErrCode, _reason: i32, _message: &str) {}
    fn report_finish_status(&self, _record: &NotificationRecord, _finish_status: i32) {}
}

pub struct TimerManager {
    timer_service: Box<dyn RawTimerService>,
    callback: std::sync::Arc<dyn TimerCallback>,
    event_reporter: std::sync::Arc<dyn EventReporter>,
}

impl TimerManager {
    pub fn new(
        timer_service: Box<dyn RawTimerService>,
        callback: Box<dyn TimerCallback>,
        event_reporter: Option<Box<dyn EventReporter>>,
    ) -> Self {
        let event_reporter: Box<dyn EventReporter> = if let Some(reporter) = event_reporter {
            reporter
        } else {
            Box::new(NoopEventReporter)
        };
        let event_reporter: Arc<dyn EventReporter> = event_reporter.into();
        TimerManager {
            timer_service,
            callback: std::sync::Arc::from(callback),
            event_reporter,
        }
    }

    // ---- finish 定时器 ----

    /// 创建 8 小时后触发的 finish 定时器，设置 deadline 和 timer_id
    pub fn set_finish_timer(&self, record: &mut NotificationRecord) -> Result<(), ErrCode> {
        // Cancel any existing finish timer before creating a new one.
        self.cancel_finish_timer(record);

        let expiry = Self::current_time_millis() + 28_800_000;
        let timer_id = match self.start_auto_delete(expiry, record, 21) {
            Ok(id) => id,
            Err(e) => {
                let message = "Start finish auto delete timer failed.";
                eprintln!("{}", message);
                self.event_reporter.report_delete_failed_event(7, 1, e, 21, message);
                return Err(e);
            }
        };
        record.request.finish_deadline = expiry;
        record.finish_timer_id = timer_id;
        Ok(())
    }

    /// 创建 finish 定时器，指定到期时间，设置 deadline 和 timer_id
    pub fn start_finish_timer(&self, record: &mut NotificationRecord, expiry: i64) -> Result<(), ErrCode> {
        let timer_id = match self.start_auto_delete(expiry, record, 21) {
            Ok(id) => id,
            Err(e) => {
                let message = "Start finish auto delete timer failed.";
                eprintln!("{}", message);
                self.event_reporter.report_delete_failed_event(7, 1, e, 21, message);
                return Err(e);
            }
        };
        record.request.finish_deadline = expiry;
        record.finish_timer_id = timer_id;
        Ok(())
    }

    pub fn cancel_finish_timer(&self, record: &mut NotificationRecord) {
        record.request.finish_deadline = 0;
        self.cancel_timer_inner(&mut record.finish_timer_id);
    }

    // ---- update 定时器 ----

    /// 创建 4 小时后触发的 update 定时器，设置 deadline 和 timer_id
    pub fn set_update_timer(&self, record: &mut NotificationRecord) -> Result<(), ErrCode> {
        // Cancel any existing update timer before creating a new one.
        self.cancel_update_timer(record);

        let expiry = Self::current_time_millis() + 14_400_000;
        let timer_id = match self.start_auto_delete(expiry, record, 22) {
            Ok(id) => id,
            Err(e) => {
                let message = "Start update auto delete timer failed.";
                eprintln!("{}", message);
                self.event_reporter.report_delete_failed_event(7, 2, e, 22, message);
                return Err(e);
            }
        };
        record.request.update_deadline = expiry;
        record.update_timer_id = timer_id;
        Ok(())
    }

    /// 创建 update 定时器，指定到期时间，设置 deadline 和 timer_id
    pub fn start_update_timer(&self, record: &mut NotificationRecord, expiry: i64) -> Result<(), ErrCode> {
        let timer_id = self.start_auto_delete(expiry, record, 22)?;
        record.request.update_deadline = expiry;
        record.update_timer_id = timer_id;
        Ok(())
    }

    pub fn cancel_update_timer(&self, record: &mut NotificationRecord) {
        record.request.update_deadline = 0;
        self.cancel_timer_inner(&mut record.update_timer_id);
    }

    // ---- archive 定时器 ----

    pub fn start_archive_timer(&self, record: &mut NotificationRecord) {
        // Cancel any existing archive timer before creating a new one.
        self.cancel_archive_timer(record);

        let auto_deleted_time = record.request.auto_deleted_time;
        if auto_deleted_time == 0 {
            self.callback.on_trigger(record, 26);
            return;
        }
        let delay_secs = if auto_deleted_time <= -1 { 3600 } else { auto_deleted_time };
        let expiry = Self::current_time_millis() + delay_secs * 1000;
        match self.start_auto_delete(expiry, record, 26) {
            Ok(timer_id) => {
                record.archive_timer_id = timer_id;
            }
            Err(_) => {
                eprintln!("Start archive auto delete timer failed.");
                record.archive_timer_id = 0;
            }
        }
    }

    pub fn cancel_archive_timer(&self, record: &mut NotificationRecord) {
        record.request.archive_deadline = 0;
        self.cancel_timer_inner(&mut record.archive_timer_id);
    }

    // ---- auto-delete 定时器 ----

    pub fn start_auto_deleted_timer(&self, record: &mut NotificationRecord) -> Result<(), ErrCode> {
        let expiry = record.request.auto_deleted_time;
        let timer_id = self.start_auto_delete(expiry, record, 27)?;
        if record.auto_delete_timer_id != INVALID_TIMER_ID {
            self.cancel_timer_inner(&mut record.auto_delete_timer_id);
        }
        record.auto_delete_timer_id = timer_id;
        Ok(())
    }

    pub fn start_auto_delete_timer(&self, record: &mut NotificationRecord, expiry: i64) -> Result<(), ErrCode> {
        let timer_id = self.start_auto_delete(expiry, record, 27)?;
        if record.auto_delete_timer_id != INVALID_TIMER_ID {
            self.cancel_timer_inner(&mut record.auto_delete_timer_id);
        }
        record.auto_delete_timer_id = timer_id;
        Ok(())
    }

    pub fn cancel_auto_deleted_timer(&self, record: &mut NotificationRecord) {
        record.request.auto_deleted_time = 0;
        self.cancel_timer_inner(&mut record.auto_delete_timer_id);
    }

    // ---- 公共取消方法 ----

    pub fn cancel_timer(&self, timer_id: i32) {
        if timer_id != INVALID_TIMER_ID {
            let _ = self.timer_service.cancel_timer(timer_id);
        }
    }

    pub fn batch_cancel_timer(&self, timer_ids: &[i32]) {
        for &id in timer_ids {
            self.cancel_timer(id);
        }
    }

    // ---- 内部辅助 ----

    fn start_auto_delete(&self, expiry: i64, record: &NotificationRecord, reason: i32) -> Result<i32, ErrCode> {
        let record_cloned = record.clone();
        let callback = self.callback.clone();
        let reporter = self.event_reporter.clone();
        let cb = Box::new(move || {
            callback.on_trigger(&record_cloned, reason);
            if record_cloned.finish_status.load(std::sync::atomic::Ordering::Relaxed) != -1 {
                reporter.report_finish_status(&record_cloned, record_cloned.finish_status.load(std::sync::atomic::Ordering::Relaxed));
            }
        });
        match self.timer_service.create_timer(expiry, cb) {
            Ok(id) if id != INVALID_TIMER_ID => Ok(id),
            _ => Err(crate::ERR_ANS_TASK_ERR),
        }
    }

    fn cancel_timer_inner(&self, timer_id: &mut i32) {
        if *timer_id == INVALID_TIMER_ID {
            return;
        }
        let _ = self.timer_service.cancel_timer(*timer_id);
        *timer_id = INVALID_TIMER_ID;
    }

    fn current_time_millis() -> i64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis() as i64
    }
}
