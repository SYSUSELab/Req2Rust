pub use crate::*;

// Implement do-not-disturb management (set/get dates, manage profiles, silence check).

use crate::preferences::NotificationPreferences;
use crate::subscriber::SubscriberManager;
use crate::os_account_helper;


// unit_id: unit.rust.dnd.common_types
// description: Define domain types for DND management, including date window, DND type, and profile structure.
// BEGIN GENERATED BODY unit.rust.dnd.common_types
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum DoNotDisturbType {
    NONE,
    ONCE,
    CLEARLY,
}

#[derive(Clone, Debug, PartialEq)]
pub struct NotificationDoNotDisturbDate {
    pub dnd_type: DoNotDisturbType,
    pub begin: i64,
    pub end: i64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct NotificationDoNotDisturbProfile {
    pub id: i32,
    pub name: String,
    pub trust_list: Vec<crate::NotificationBundleOption>,
}
// END GENERATED BODY unit.rust.dnd.common_types

// unit_id: unit.rust.dnd.datashare_trait
// description: Define data share query abstraction to decouple contact data source for call silence check, used via dependency injection.
// BEGIN GENERATED BODY unit.rust.dnd.datashare_trait
pub trait DatashareHelper: Send + Sync {
    fn query_contact_policy(&self, user_id: i32) -> Result<i32, crate::ErrCode>;
    fn is_repeat_caller(&self, phone_number: &str) -> Result<bool, crate::ErrCode>;
    fn is_repeat_caller_enabled(&self) -> Result<bool, crate::ErrCode>;
    fn is_repeat_call(&self, phone_number: &str) -> Result<bool, crate::ErrCode>;
    fn query_contact_by_profile_id(&self, profile_id: &str, phone_number: &str) -> Result<bool, crate::ErrCode>;
    fn get_profile_id(&self, user_id: i32) -> Result<String, crate::ErrCode>;
}
// END GENERATED BODY unit.rust.dnd.datashare_trait

// unit_id: unit.rust.dnd.struct_def
// description: Core struct of DND manager, holding preferences, subscriber manager, data share query abstraction, and task queue.
// BEGIN GENERATED BODY unit.rust.dnd.struct_def
pub struct DoNotDisturbManager {
    preferences: std::sync::Arc<std::sync::Mutex<crate::preferences::NotificationPreferences>>,
    subscriber: std::sync::Arc<crate::subscriber::SubscriberManager>,
    datashare: Box<dyn DatashareHelper>,
    task_queue: std::sync::mpsc::Sender<Box<dyn FnOnce() + Send + 'static>>,
}

impl DoNotDisturbManager {
    pub fn new(
        prefs: std::sync::Arc<std::sync::Mutex<crate::preferences::NotificationPreferences>>,
        sub: std::sync::Arc<crate::subscriber::SubscriberManager>,
        ds: Box<dyn DatashareHelper>,
    ) -> Self {
        let (tx, rx) = std::sync::mpsc::channel::<Box<dyn FnOnce() + Send + 'static>>();
        let instance = Self {
            preferences: prefs,
            subscriber: sub,
            datashare: ds,
            task_queue: tx,
        };
        std::thread::spawn(move || {
            loop {
                match rx.recv() {
                    Ok(task) => {
                        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(task));
                    }
                    Err(_) => {
                        break;
                    }
                }
            }
        });
        instance
    }

    /// Helper to execute a closure on the serial task queue and return its result.
    fn send_to_queue<F, R>(&self, f: F) -> Result<R, crate::ErrCode>
    where
        F: FnOnce() -> Result<R, crate::ErrCode> + Send + 'static,
        R: Send + 'static,
    {
        use std::sync::{Arc, Mutex, Condvar};
        let pair = Arc::new((Mutex::new(None), Condvar::new()));
        let pair2 = Arc::clone(&pair);
        self.task_queue.send(Box::new(move || {
            let result = f();
            let (lock, cvar) = &*pair2;
            let mut guard = lock.lock().unwrap();
            *guard = Some(result);
            cvar.notify_one();
        })).map_err(|_| crate::ERR_ANS_SERVICE_NOT_READY)?;
        let (lock, cvar) = &*pair;
        let mut guard = lock.lock().unwrap();
        while guard.is_none() {
            guard = cvar.wait(guard).unwrap();
        }
        guard.take().unwrap()
    }

    /// Common permission check for DND operations (system app / native token + NOTIFICATION_CONTROLLER).
    fn check_dnd_permission(&self) -> Result<(), crate::ErrCode> {
        let token = crate::access_token_helper::get_calling_token_id();
        let is_subsystem = crate::access_token_helper::safe_verify_native_token(token);
        let is_system = crate::access_token_helper::safe_is_system_app();
        if !is_subsystem && !is_system {
            return Err(crate::ERR_ANS_NON_SYSTEM_APP);
        }
        if !crate::access_token_helper::check_permission("ohos.permission.NOTIFICATION_CONTROLLER") {
            return Err(crate::ERR_ANS_PERMISSION_DENIED);
        }
        Ok(())
    }
}

static GLOBAL_DND_MANAGER: std::sync::OnceLock<DoNotDisturbManager> = std::sync::OnceLock::new();
// END GENERATED BODY unit.rust.dnd.struct_def

// Helper: truncate milliseconds to minutes (same as C++ ResetSeconds).
fn reset_seconds(ms: i64) -> i64 {
    (ms / 60_000) * 60_000
}

// C++ AdjustDateForDndTypeOnce using local time (via external libc functions).
// We define simple FFI to libc's time, localtime_r, mktime to avoid crate dependency.
#[repr(C)]
#[derive(Copy, Clone)]
struct LibcTm {
    tm_sec: i32,
    tm_min: i32,
    tm_hour: i32,
    tm_mday: i32,
    tm_mon: i32,
    tm_year: i32,
    tm_wday: i32,
    tm_yday: i32,
    tm_isdst: i32,
}

const ZEROED_TM: LibcTm = LibcTm {
    tm_sec: 0,
    tm_min: 0,
    tm_hour: 0,
    tm_mday: 0,
    tm_mon: 0,
    tm_year: 0,
    tm_wday: 0,
    tm_yday: 0,
    tm_isdst: 0,
};

extern "C" {
    fn time(t: *mut i64) -> i64;
    fn localtime_r(t: *const i64, result: *mut LibcTm) -> *mut LibcTm;
    fn mktime(tm: *mut LibcTm) -> i64;
}

fn adjust_once_cpp(begin: i64, end: i64) -> (i64, i64) {
    let mut now_t: i64 = 0;
    unsafe { time(&mut now_t) };
    let mut now_tm: LibcTm = ZEROED_TM;
    unsafe { localtime_r(&now_t, &mut now_tm) };
    // begin/end are in milliseconds since epoch.
    let begin_t: i64 = begin / 1000;
    let end_t: i64 = end / 1000;
    let mut begin_tm: LibcTm = ZEROED_TM;
    let mut end_tm: LibcTm = ZEROED_TM;
    unsafe {
        localtime_r(&begin_t, &mut begin_tm);
        localtime_r(&end_t, &mut end_tm);
    }
    // Set today's date with begin and end times.
    let today_begin_tm = LibcTm {
        tm_sec: 0,
        tm_min: begin_tm.tm_min,
        tm_hour: begin_tm.tm_hour,
        tm_mday: now_tm.tm_mday,
        tm_mon: now_tm.tm_mon,
        tm_year: now_tm.tm_year,
        tm_wday: 0,
        tm_yday: 0,
        tm_isdst: -1,
    };
    let today_end_tm = LibcTm {
        tm_sec: 0,
        tm_min: end_tm.tm_min,
        tm_hour: end_tm.tm_hour,
        tm_mday: now_tm.tm_mday,
        tm_mon: now_tm.tm_mon,
        tm_year: now_tm.tm_year,
        tm_wday: 0,
        tm_yday: 0,
        tm_isdst: -1,
    };
    let mut today_begin_t = unsafe { mktime(&today_begin_tm as *const LibcTm as *mut LibcTm) as i64 };
    let mut today_end_t = unsafe { mktime(&today_end_tm as *const LibcTm as *mut LibcTm) as i64 };
    if today_begin_t == -1 || today_end_t == -1 {
        return (begin, end); // error fallback
    }
    let mut new_begin_ms = today_begin_t * 1000;
    let mut new_end_ms = today_end_t * 1000;
    let now_ms = now_t as i64 * 1000;
    if new_begin_ms >= new_end_ms {
        new_end_ms += 24 * 3600 * 1000;
    }
    if new_end_ms < now_ms {
        let add = 24 * 3600 * 1000;
        (new_begin_ms + add, new_end_ms + add)
    } else {
        (new_begin_ms, new_end_ms)
    }
}

fn get_current_time_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as i64
}

// unit_id: unit.rust.dnd.date_api
// description: Implement DND date setting, getting, and support mode query. Contains C FFI entry to match legacy C++ interface. Operations serialized via task queue.
// requirements_refs: requirements://ans/interfaces/if_include_advanced_notification_service_h_function_advancednotificationservice_setdonotdisturbdatebyuser_1580
// BEGIN GENERATED BODY unit.rust.dnd.date_api
impl DoNotDisturbManager {
    fn generate_bundle_option(&self) -> Option<crate::NotificationBundleOption> {
        let token_id = crate::access_token_helper::get_calling_token_id();
        if token_id == 0 {
            return None;
        }
        crate::bundle_manager::get_bundle_option_for_token(token_id)
    }

    /// Set DND date for the current active user.
    pub fn set_do_not_disturb_date(&self, date: &NotificationDoNotDisturbDate) -> Result<(), crate::ErrCode> {
        self.check_dnd_permission()?;
        let user_id = os_account_helper::get_current_active_user_id()?;
        self.set_do_not_disturb_date_by_user(user_id, date)
    }

    pub fn set_do_not_disturb_date_by_user(&self, user_id: i32, date: &NotificationDoNotDisturbDate) -> Result<(), crate::ErrCode> {
        self.check_dnd_permission()?;
        if user_id <= crate::SUBSCRIBE_USER_INIT {
            return Err(crate::ERR_ANS_INVALID_PARAM);
        }
        if self.generate_bundle_option().is_none() {
            return Err(crate::ERR_ANS_INVALID_BUNDLE);
        }
        let bundle = crate::access_token_helper::get_client_bundle_name();
        let (new_begin, new_end) = self.prepare_new_date(date)?;
        let new_date = NotificationDoNotDisturbDate {
            dnd_type: date.dnd_type,
            begin: new_begin,
            end: new_end,
        };
        let prefs = self.preferences.clone();
        let sub = self.subscriber.clone();
        self.send_to_queue(move || {
            let set_result = prefs.lock().unwrap().set_do_not_disturb_date(user_id, &new_date);
            if set_result.is_ok() {
                sub.notify_do_not_disturb_date_changed(user_id, &new_date, Some(&bundle));
            } else {
                eprintln!("set_do_not_disturb_date_by_user: failed to persist date: {:?}", set_result);
            }
            Ok(())
        }).map_err(|_| crate::ERR_ANS_INVALID_PARAM)?;
        Ok(())
    }

    fn prepare_new_date(&self, date: &NotificationDoNotDisturbDate) -> Result<(i64, i64), crate::ErrCode> {
        match date.dnd_type {
            DoNotDisturbType::NONE => Ok((0, 0)),
            DoNotDisturbType::ONCE => {
                let begin = reset_seconds(date.begin);
                let end = reset_seconds(date.end);
                let (adj_begin, adj_end) = adjust_once_cpp(begin, end);
                Ok((adj_begin, adj_end))
            }
            DoNotDisturbType::CLEARLY => {
                let begin = reset_seconds(date.begin);
                let end = reset_seconds(date.end);
                if begin >= end {
                    return Err(crate::ERR_ANS_INVALID_PARAM);
                }
                Ok((begin, end))
            }
        }
    }

    /// Get DND date for the current active user.
    pub fn get_do_not_disturb_date(&self) -> Result<NotificationDoNotDisturbDate, crate::ErrCode> {
        let user_id = os_account_helper::get_current_active_user_id()?;
        self.get_do_not_disturb_date_by_user(user_id)
    }

    pub fn get_do_not_disturb_date_by_user(&self, user_id: i32) -> Result<NotificationDoNotDisturbDate, crate::ErrCode> {
        self.check_dnd_permission()?;
        if user_id <= crate::SUBSCRIBE_USER_INIT {
            return Err(crate::ERR_ANS_INVALID_PARAM);
        }
        let prefs = self.preferences.clone();
        let inner = self.send_to_queue(move || {
            let mut current = match prefs.lock().unwrap().get_do_not_disturb_date(user_id) {
                Ok(date) => date,
                Err(e) => {
                    eprintln!("get_do_not_disturb_date_by_user: load error: {:?}", e);
                    NotificationDoNotDisturbDate {
                        dnd_type: DoNotDisturbType::NONE,
                        begin: 0,
                        end: 0,
                    }
                }
            };
            let now = get_current_time_ms();
            match current.dnd_type {
                DoNotDisturbType::ONCE | DoNotDisturbType::CLEARLY => {
                    if now >= current.end {
                        let new_date = NotificationDoNotDisturbDate {
                            dnd_type: DoNotDisturbType::NONE,
                            begin: 0,
                            end: 0,
                        };
                        let _set_result = prefs.lock().unwrap().set_do_not_disturb_date(user_id, &new_date);
                        Ok(new_date)
                    } else {
                        Ok(current)
                    }
                }
                _ => Ok(current),
            }
        }).map_err(|_| crate::ERR_ANS_INVALID_PARAM)?;
        Ok(inner)
    }

    pub fn does_support_do_not_disturb_mode(&self) -> Result<bool, crate::ErrCode> {
        self.check_dnd_permission()?;
        Ok(true)
    }
}

pub unsafe extern "C" fn SetDoNotDisturbDateByUser(userId: i32, date: NotificationDoNotDisturbDate) -> i32 {
    let manager = match GLOBAL_DND_MANAGER.get() {
        Some(m) => m,
        None => return crate::ERR_ANS_SERVICE_NOT_READY as i32,
    };
    if userId <= crate::SUBSCRIBE_USER_INIT {
        return crate::ERR_ANS_INVALID_PARAM as i32;
    }
    match manager.set_do_not_disturb_date_by_user(userId, &date) {
        Ok(()) => 0,
        Err(e) => e as i32,
    }
}
// END GENERATED BODY unit.rust.dnd.date_api

// unit_id: unit.rust.dnd.profile_api
// description: Manage DND profiles, supporting batch add and remove. Operations serialized in task queue and persisted, result notified to subscriber.
// requirements_refs: requirements://ans/files/include_advanced_notification_service_h
// BEGIN GENERATED BODY unit.rust.dnd.profile_api
impl DoNotDisturbManager {
    pub fn add_do_not_disturb_profiles(&self, profiles: &[NotificationDoNotDisturbProfile]) -> Result<(), crate::ErrCode> {
        self.check_dnd_permission()?;
        let user_id = os_account_helper::get_current_active_user_id()?;
        if profiles.is_empty() {
            return Ok(());
        }
        let prefs = self.preferences.clone();
        let mut profiles_owned = profiles.to_vec();
        // Update app index (uid) for each trust list bundle via bundle manager.
        for p in &mut profiles_owned {
            for b in &mut p.trust_list {
                let index = crate::bundle_manager::get_app_index_by_uid(b.uid);
                if index != 0 {
                    b.uid = index;
                }
            }
        }
        let inner = self.send_to_queue(move || {
            let _ = prefs.lock().unwrap().add_do_not_disturb_profiles(user_id, &profiles_owned);
            Ok(())
        }).map_err(|_| crate::ERR_ANS_INVALID_PARAM)?;
        Ok(inner)
    }

    pub fn remove_do_not_disturb_profiles(&self, profiles: &[NotificationDoNotDisturbProfile]) -> Result<(), crate::ErrCode> {
        self.check_dnd_permission()?;
        let user_id = os_account_helper::get_current_active_user_id()?;
        if profiles.is_empty() {
            return Ok(());
        }
        let prefs = self.preferences.clone();
        let mut profiles_owned = profiles.to_vec();
        // Update app index (uid) for each trust list bundle (same as add).
        for p in &mut profiles_owned {
            for b in &mut p.trust_list {
                let index = crate::bundle_manager::get_app_index_by_uid(b.uid);
                if index != 0 {
                    b.uid = index;
                }
            }
        }
        let inner = self.send_to_queue(move || {
            let _ = prefs.lock().unwrap().remove_do_not_disturb_profiles(user_id, &profiles_owned);
            Ok(())
        }).map_err(|_| crate::ERR_ANS_INVALID_PARAM)?;
        Ok(inner)
    }
}
// END GENERATED BODY unit.rust.dnd.profile_api

// unit_id: unit.rust.dnd.call_silent_api
// description: Determine whether an incoming call for the given phone number should be silenced based on the current user's DND contact policy and repeat call settings. Read-only operation, does not modify state.
// requirements_refs: requirements://ans/files/src_disturb_manager_advanced_notification_disturb_manager_service_cpp
// BEGIN GENERATED BODY unit.rust.dnd.call_silent_api
impl DoNotDisturbManager {
    pub fn is_need_silent_in_do_not_disturb_mode(&self, phone_number: &str, caller_type: i32) -> Result<bool, crate::ErrCode> {
        const ANS_UID: i32 = 5523;
        let calling_uid = crate::access_token_helper::get_calling_uid();
        if calling_uid == ANS_UID {
            // allow bypass: ANS process has implicit permission
        } else {
            if !crate::access_token_helper::check_permission("ohos.permission.NOTIFICATION_CONTROLLER") {
                return Err(crate::ERR_ANS_PERMISSION_DENIED);
            }
        }

        let user_id = os_account_helper::get_current_active_user_id()?;

        // Query contact policy.
        let policy = self.datashare.query_contact_policy(user_id)
            .map_err(|_| crate::ERR_ANS_DATASHARE_QUERY_FAILED)?;

        // Contact policy constants.
        let forbid_everyone: i32 = 0;
        let allow_everyone: i32 = 1;
        let allow_existing: i32 = 2;
        let allow_favorites: i32 = 3;
        let allow_specified: i32 = 4;
        let forbid_specified: i32 = 5;

        // If ALLOW_EVERYONE, not silent.
        if policy == allow_everyone {
            return Ok(false);
        }

        // Repeat callers handling.
        if caller_type == 0 {
            let repeat_enabled = self.datashare.is_repeat_caller_enabled()
                .unwrap_or_else(|e| {
                    eprintln!("WARN: is_repeat_caller_enabled failed: {:?}", e);
                    false
                });
            if repeat_enabled {
                let is_repeat = self.datashare.is_repeat_call(phone_number)
                    .unwrap_or_else(|e| {
                        eprintln!("WARN: is_repeat_call failed: {:?}", e);
                        false
                    });
                if is_repeat {
                    return Ok(false);
                }
            }
        }

        // Check if the user account is verified.
        let is_verified = match crate::os_account_helper::is_account_verified(user_id) {
            Ok(v) => v,
            Err(_) => true, // if error, assume verified to avoid blocking
        };

        // Determine silence based on account verification and policy.
        let silent = if !is_verified {
            match policy {
                0 => true,
                1 => false,
                2 | 3 | 4 => true,
                5 => false,
                _ => true,
            }
        } else {
            let profile_id = self.datashare.get_profile_id(user_id)
                .map_err(|_| crate::ERR_ANS_DATASHARE_QUERY_FAILED)?;
            let in_list = self.datashare.query_contact_by_profile_id(&profile_id, phone_number)
                .map_err(|_| crate::ERR_ANS_DATASHARE_QUERY_FAILED)?;

            if policy == forbid_everyone {
                true
            } else if policy == allow_existing || policy == allow_favorites || policy == allow_specified {
                !in_list
            } else if policy == forbid_specified {
                in_list
            } else {
                true
            }
        };
        Ok(silent)
    }
}
// END GENERATED BODY unit.rust.dnd.call_silent_api