/// Timer info for notification timing operations
/// Matching OHOS Notification timer info types

use std::time::{Duration, SystemTime};

/// Base timer info
#[derive(Debug, Clone)]
pub struct TimerInfo {
    pub timer_id: u64,
    pub created_at: SystemTime,
    pub expire_time: SystemTime,
    pub reason: i32,
    pub uid: i32,
    pub notification_id: i32,
    pub label: String,
}

impl TimerInfo {
    pub fn new(
        timer_id: u64,
        expire_time_point: i64,
        reason: i32,
    ) -> Self {
        let now = SystemTime::now();
        let expire = if expire_time_point > 0 {
            now + Duration::from_millis(expire_time_point as u64)
        } else {
            now
        };

        TimerInfo {
            timer_id,
            created_at: now,
            expire_time: expire,
            reason,
            uid: 0,
            notification_id: 0,
            label: String::new(),
        }
    }

    pub fn is_expired(&self) -> bool {
        SystemTime::now() >= self.expire_time
    }

    pub fn time_remaining(&self) -> Option<Duration> {
        self.expire_time.duration_since(SystemTime::now()).ok()
    }
}

/// Finish timer for notification cleanup
#[derive(Debug, Clone)]
pub struct FinishTimerInfo {
    pub base: TimerInfo,
}

/// Update timer for notification refresh
#[derive(Debug, Clone)]
pub struct UpdateTimerInfo {
    pub base: TimerInfo,
}

/// Archive timer for notification archiving
#[derive(Debug, Clone)]
pub struct ArchiveTimerInfo {
    pub base: TimerInfo,
}

/// Auto-delete timer
#[derive(Debug, Clone)]
pub struct AutoDeleteTimerInfo {
    pub base: TimerInfo,
}

/// Delay publish timer
#[derive(Debug, Clone)]
pub struct DelayPublishTimerInfo {
    pub base: TimerInfo,
    pub owner_uid: i32,
}

/// Global timer manager
pub struct TimerManager {
    pub timers: parking_lot::Mutex<Vec<TimerInfo>>,
    next_id: parking_lot::Mutex<u64>,
}

impl TimerManager {
    pub fn new() -> Self {
        TimerManager {
            timers: parking_lot::Mutex::new(Vec::new()),
            next_id: parking_lot::Mutex::new(1),
        }
    }

    pub fn get_instance() -> &'static TimerManager {
        use once_cell::sync::Lazy;
        static INSTANCE: Lazy<TimerManager> = Lazy::new(|| TimerManager::new());
        &INSTANCE
    }

    /// Add a timer and return its ID
    pub fn add_timer(&self, expire_time_point: i64, reason: i32) -> u64 {
        let mut id = self.next_id.lock();
        let timer_id = *id;
        *id += 1;

        let timer = TimerInfo::new(timer_id, expire_time_point, reason);
        let mut timers = self.timers.lock();
        timers.push(timer);

        timer_id
    }

    /// Cancel a timer by ID
    pub fn cancel_timer(&self, timer_id: u64) -> bool {
        let mut timers = self.timers.lock();
        if let Some(pos) = timers.iter().position(|t| t.timer_id == timer_id) {
            timers.remove(pos);
            true
        } else {
            false
        }
    }

    /// Cancel all timers for a specific UID
    pub fn cancel_timers_by_uid(&self, uid: i32) -> usize {
        let mut timers = self.timers.lock();
        let before = timers.len();
        timers.retain(|t| t.uid != uid);
        before - timers.len()
    }

    /// Check and process expired timers
    pub fn process_expired(&self) -> Vec<TimerInfo> {
        let mut timers = self.timers.lock();
        let expired: Vec<TimerInfo> = timers.iter().filter(|t| t.is_expired()).cloned().collect();
        timers.retain(|t| !t.is_expired());
        expired
    }

    /// Get timer count
    pub fn get_timer_count(&self) -> usize {
        self.timers.lock().len()
    }
}

impl Default for TimerManager {
    fn default() -> Self {
        Self::new()
    }
}
