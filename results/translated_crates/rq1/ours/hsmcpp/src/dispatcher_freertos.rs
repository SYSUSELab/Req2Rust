use crate::dispatcher::{DispatcherBase, TimerInfo, Dispatcher, EnqueuedEventHandlerFunc, Lock};
use crate::{HandlerID, TimerID, EventID, Variant};
use std::sync::Arc;
use std::collections::HashMap;
use std::ffi::c_void;

// FreeRTOS constants (used only when the feature is active)
#[cfg(feature = "freertos")]
const portTICK_PERIOD_MS: u32 = 1; // typical value; adjust if your FreeRTOS config differs
#[cfg(feature = "freertos")]
const pdPASS: i32 = 1;
#[cfg(feature = "freertos")]
const pdFALSE: i32 = 0;
#[cfg(feature = "freertos")]
const pdTRUE: u32 = 1;
#[cfg(feature = "freertos")]
const eSuspended: i32 = 3;

pub struct FreeRtosDispatcher {
    base: DispatcherBase,
    stack_depth: u32,
    priority: u32,
    #[cfg(feature = "freertos")]
    main_task: Lock<Option<*mut c_void>>,
    #[cfg(feature = "freertos")]
    dispatcher_task: Lock<Option<*mut c_void>>,
    #[cfg(feature = "freertos")]
    native_timers: Lock<HashMap<TimerID, *mut c_void>>,
}

#[cfg(feature = "freertos")]
unsafe impl Send for FreeRtosDispatcher {}
#[cfg(feature = "freertos")]
unsafe impl Sync for FreeRtosDispatcher {}

#[cfg(feature = "freertos")]
extern "C" {
    fn xTaskCreate(
        pvTaskCode: extern "C" fn(pvParameters: *mut c_void),
        pcName: *const u8,
        usStackDepth: u32,
        pvParameters: *mut c_void,
        uxPriority: u32,
        pxCreatedTask: *mut *mut c_void,
    ) -> i32;

    fn xTaskGetCurrentTaskHandle() -> *mut c_void;
    fn vTaskSuspend(pxTaskToSuspend: *mut c_void);
    fn vTaskResume(pxTaskToResume: *mut c_void);
    fn eTaskGetState(pxTask: *mut c_void) -> i32;
    fn vTaskDelete(pxTaskToDelete: *mut c_void);

    fn xTaskNotifyGive(pxTaskToNotify: *mut c_void);
    fn vTaskNotifyGiveFromISR(pxTaskToNotify: *mut c_void, pxHigherPriorityTaskWoken: *mut i32);
    fn ulTaskNotifyTake(xClearCountOnExit: i32, xTicksToWait: u32) -> u32;
    fn xPortIsInsideInterrupt() -> i32;

    fn xTimerCreate(
        pcTimerName: *const u8,
        xTimerPeriodInTicks: u32,
        uxAutoReload: u32,
        pvTimerID: *mut c_void,
        pxCallbackFunction: extern "C" fn(xTimer: *mut c_void),
    ) -> *mut c_void;
    fn xTimerStart(xTimer: *mut c_void, xTicksToWait: u32) -> i32;
    fn xTimerStop(xTimer: *mut c_void, xTicksToWait: u32) -> i32;
    fn xTimerDelete(xTimer: *mut c_void, xTicksToWait: u32) -> i32;
    fn xTimerChangePeriod(xTimer: *mut c_void, xNewPeriod: u32, xTicksToWait: u32) -> i32;
    fn xTimerGetPeriod(xTimer: *mut c_void) -> u32;
    fn pvTimerGetTimerID(xTimer: *mut c_void) -> *mut c_void;
    fn vTimerSetReloadMode(xTimer: *mut c_void, uxAutoReload: u32);
}

#[cfg(feature = "freertos")]
fn is_inside_interrupt() -> bool {
    unsafe { xPortIsInsideInterrupt() != 0 }
}

#[cfg(feature = "freertos")]
fn task_notify_give(task: *mut c_void) {
    unsafe { xTaskNotifyGive(task); }
}

#[cfg(feature = "freertos")]
fn task_notify_give_from_isr(task: *mut c_void) {
    unsafe { vTaskNotifyGiveFromISR(task, std::ptr::null_mut()); }
}

#[cfg(feature = "freertos")]
fn timer_delete(handle: *mut c_void) {
    unsafe { xTimerDelete(handle, 0); }
}

#[cfg(feature = "freertos")]
fn task_notify_take(clear: i32, wait: u32) -> u32 {
    unsafe { ulTaskNotifyTake(clear, wait) }
}

#[cfg(feature = "freertos")]
fn task_get_state(task: *mut c_void) -> i32 {
    unsafe { eTaskGetState(task) }
}

#[cfg(feature = "freertos")]
fn task_resume(task: *mut c_void) {
    unsafe { vTaskResume(task); }
}

#[cfg(feature = "freertos")]
fn task_delete(task: *mut c_void) {
    unsafe { vTaskDelete(task); }
}

#[cfg(feature = "freertos")]
fn timer_stop(handle: *mut c_void) {
    unsafe { xTimerStop(handle, 0); }
}

#[cfg(feature = "freertos")]
fn timer_get_period(handle: *mut c_void) -> u32 {
    unsafe { xTimerGetPeriod(handle) }
}

#[cfg(feature = "freertos")]
fn timer_change_period(handle: *mut c_void, period: u32) -> bool {
    unsafe { xTimerChangePeriod(handle, period, 0) == pdPASS }
}

#[cfg(feature = "freertos")]
fn timer_set_reload(handle: *mut c_void, reload: u32) {
    unsafe { vTimerSetReloadMode(handle, reload); }
}

#[cfg(feature = "freertos")]
fn timer_start(handle: *mut c_void) -> bool {
    unsafe { xTimerStart(handle, 0) == pdPASS }
}

#[cfg(feature = "freertos")]
fn timer_create(name: &[u8], period: u32, reload: u32, timer_id: *mut c_void, callback: extern "C" fn(*mut c_void)) -> Option<*mut c_void> {
    let name_ptr = name.as_ptr() as *const u8;
    let handle = unsafe { xTimerCreate(name_ptr, period, reload, timer_id, callback) };
    if handle.is_null() { None } else { Some(handle) }
}

#[cfg(feature = "freertos")]
fn get_current_task_handle() -> *mut c_void {
    unsafe { xTaskGetCurrentTaskHandle() }
}

#[cfg(feature = "freertos")]
fn task_create(name: &[u8], stack: u32, prio: u32, param: *mut c_void, entry: extern "C" fn(*mut c_void)) -> Option<*mut c_void> {
    let mut created: *mut c_void = std::ptr::null_mut();
    let result = unsafe { xTaskCreate(entry, name.as_ptr() as *const u8, stack, param, prio, &mut created) };
    if result == pdPASS { Some(created) } else { None }
}

#[cfg(feature = "freertos")]
fn task_suspend(task: *mut c_void) {
    unsafe { vTaskSuspend(task); }
}

#[cfg(feature = "freertos")]
fn get_dispatcher_from_timer(timer_handle: *mut c_void) -> Option<&'static FreeRtosDispatcher> {
    let id = unsafe { pvTimerGetTimerID(timer_handle) };
    let p_this = id as *mut FreeRtosDispatcher;
    if p_this.is_null() {
        return None;
    }
    p_this.as_ref()
}

impl FreeRtosDispatcher {
    pub fn create(stack_depth: u32, priority: u32, events_cache_size: usize) -> Arc<FreeRtosDispatcher> {
        Arc::new(FreeRtosDispatcher {
            base: DispatcherBase::new(events_cache_size),
            stack_depth,
            priority,
            #[cfg(feature = "freertos")]
            main_task: Lock::new(None),
            #[cfg(feature = "freertos")]
            dispatcher_task: Lock::new(None),
            #[cfg(feature = "freertos")]
            native_timers: Lock::new(HashMap::new()),
        })
    }

    #[cfg(feature = "freertos")]
    fn notify_dispatcher_about_event(&self) {
        let dt = self.dispatcher_task.lock();
        if let Some(task) = *dt {
            let is_isr = !is_inside_interrupt();
            if is_isr {
                task_notify_give(task);
            } else {
                task_notify_give_from_isr(task);
            }
        }
    }

    #[cfg(not(feature = "freertos"))]
    fn notify_dispatcher_about_event(&self) {
        // no-op
    }

    #[cfg(feature = "freertos")]
    fn delete_all_native_timers(&self) {
        let mut nt = self.native_timers.lock();
        for (_, handle) in nt.iter() {
            timer_delete(*handle);
        }
        nt.clear();
    }

    #[cfg(not(feature = "freertos"))]
    fn delete_all_native_timers(&self) {
        // no-op
    }

    #[cfg(feature = "freertos")]
    extern "C" fn dispatching_task(pvParameters: *mut c_void) {
        let p_this = pvParameters as *mut FreeRtosDispatcher;
        let dispatcher: &FreeRtosDispatcher = p_this.as_ref().expect("dispatching_task: pvParameters is null");

        while !dispatcher.base.timer_stop_flag() {
            dispatcher.base.dispatch_pending_events();
            if !dispatcher.base.timer_stop_flag() {
                if dispatcher.base.pending_events_is_empty() && dispatcher.base.enqueued_events_is_empty() {
                    task_notify_take(pdTRUE as i32, u32::MAX);
                }
            }
        }
        // Resume main task if it was suspended for join
        {
            let mt = dispatcher.main_task.lock();
            if let Some(main_task) = *mt {
                let state = task_get_state(main_task);
                if state == eSuspended {
                    task_resume(main_task);
                }
            }
        }
        {
            let mut dt = dispatcher.dispatcher_task.lock();
            *dt = None;
        }
        task_delete(std::ptr::null_mut());
    }

    #[cfg(feature = "freertos")]
    extern "C" fn timer_callback(timer_handle: *mut c_void) {
        if timer_handle.is_null() {
            return;
        }
        let dispatcher = if let Some(d) = get_dispatcher_from_timer(timer_handle) {
            d
        } else {
            return;
        };
        let timer_id = {
            let nt = dispatcher.native_timers.lock();
            let mut found = None;
            for (&tid, &handle) in nt.iter() {
                if handle == timer_handle {
                    found = Some(tid);
                    break;
                }
            }
            found
        };
        if let Some(tid) = timer_id {
            // handle_timer_event returns true if the timer should be restarted (periodic)
            let restart = dispatcher.base.handle_timer_event(tid);
            if !restart {
                let mut nt = dispatcher.native_timers.lock().unwrap();
                nt.remove(&tid);
            }
        }
    }
}

impl Dispatcher for FreeRtosDispatcher {
    fn register_event_handler(&self, handler: crate::EventHandlerFunc) -> HandlerID {
        self.base.register_event_handler_impl(handler)
    }

    fn unregister_event_handler(&self, id: HandlerID) {
        self.base.unregister_event_handler_impl(id);
    }

    fn register_timer_handler(&self, handler: crate::TimerHandlerFunc) -> HandlerID {
        self.base.register_timer_handler_impl(handler)
    }

    fn unregister_timer_handler(&self, id: HandlerID) {
        #[cfg(feature = "freertos")]
        let stop_platform_timer = |timer_id: TimerID| {
            let mut nt = self.native_timers.lock();
            if let Some(handle) = nt.remove(&timer_id) {
                timer_stop(handle);
                timer_delete(handle);
            }
        };
        #[cfg(not(feature = "freertos"))]
        let stop_platform_timer = |_timer_id: TimerID| {};
        self.base.unregister_timer_handler_impl(id, stop_platform_timer);
    }

    fn start_timer(&self, handler_id: HandlerID, timer_id: TimerID, interval_ms: u32, is_single_shot: bool) -> bool {
        if interval_ms == 0 {
            return false;
        }
        #[cfg(feature = "freertos")]
        {
            let reload_mode: u32 = if is_single_shot { 0 } else { pdTRUE };
            let mut ticks = interval_ms / portTICK_PERIOD_MS;
            if ticks == 0 {
                ticks = 1;
            }
            let mut nt = self.native_timers.lock();
            if let Some(&existing_handle) = nt.get(&timer_id) {
                // timer already exists; adjust period and reload mode
                let period_ticks = timer_get_period(existing_handle);
                if period_ticks * portTICK_PERIOD_MS != interval_ms {
                    if !timer_change_period(existing_handle, ticks) {
                        timer_delete(existing_handle);
                        nt.remove(&timer_id);
                        return false;
                    }
                }
                timer_set_reload(existing_handle, reload_mode);
                // start/restart the timer
                let started = timer_start(existing_handle);
                if !started {
                    timer_delete(existing_handle);
                    nt.remove(&timer_id);
                    return false;
                }
                self.base.add_active_timer(TimerInfo { timer_id, interval_ms, is_single_shot, handler_id });
                return true;
            } else {
                // create new timer
                let self_ptr = self as *const FreeRtosDispatcher as *mut c_void;
                let timer_handle = timer_create(b"hsmtimer\0", ticks, reload_mode, self_ptr, FreeRtosDispatcher::timer_callback);
                let timer_handle = match timer_handle {
                    Some(h) => h,
                    None => return false,
                };
                if !timer_start(timer_handle) {
                    timer_delete(timer_handle);
                    return false;
                }
                nt.insert(timer_id, timer_handle);
                self.base.add_active_timer(TimerInfo { timer_id, interval_ms, is_single_shot, handler_id });
                return true;
            }
        }
        #[cfg(not(feature = "freertos"))]
        {
            self.base.add_active_timer(TimerInfo { timer_id, interval_ms, is_single_shot, handler_id });
            true
        }
    }

    fn stop_timer(&self, timer_id: TimerID) {
        #[cfg(feature = "freertos")]
        {
            let nt = self.native_timers.lock();
            if let Some(&handle) = nt.get(&timer_id) {
                timer_stop(handle);
            }
        }
        self.base.remove_active_timer(timer_id);
    }

    fn restart_timer(&self, timer_id: TimerID) {
        if let Some(info) = self.base.get_active_timer_info(timer_id) {
            self.stop_timer(timer_id);
            self.start_timer(info.handler_id, info.timer_id, info.interval_ms, info.is_single_shot);
        }
    }

    fn emit_event(&self, handler_id: HandlerID, event: EventID, args: &[Variant]) {
        let notify = || self.notify_dispatcher_about_event();
        self.base.emit_event_impl(handler_id, event, args, notify);
    }

    fn enqueue_event(&self, handler_id: HandlerID, event: EventID) -> bool {
        let result = self.base.enqueue_event_impl(handler_id, event);
        if result {
            self.notify_dispatcher_about_event();
        }
        result
    }

    fn start(&self) -> bool {
        #[cfg(feature = "freertos")]
        {
            let mut dt = self.dispatcher_task.lock();
            if dt.is_none() {
                let current_task = get_current_task_handle();
                if current_task.is_null() {
                    return false;
                }
                let mut mt = self.main_task.lock();
                *mt = Some(current_task);

                let self_ptr = self as *const FreeRtosDispatcher as *mut c_void;
                if let Some(created_task) = task_create(b"HsmEvtFreeRTOS\0", self.stack_depth, self.priority, self_ptr, FreeRtosDispatcher::dispatching_task) {
                    *dt = Some(created_task);
                    self.base.clear_stop_flag();
                    return true;
                } else {
                    *mt = None;
                    return false;
                }
            } else {
                // task already exists; return true if not stopped
                return !self.base.timer_stop_flag();
            }
        }
        #[cfg(not(feature = "freertos"))]
        true
    }

    fn stop(&self) {
        #[cfg(feature = "freertos")]
        {
            self.base.set_stop_flag();
            // Unregister all event handlers (this will clear handler maps) but we delay timer deletion
            self.base.unregister_all_event_handlers(|_| {});

            if let Some(task) = *self.dispatcher_task.lock() {
                self.notify_dispatcher_about_event();
            }

            // Delete all FreeRTOS timers
            {
                let mut nt = self.native_timers.lock();
                for (_, handle) in nt.iter() {
                    timer_delete(*handle);
                }
                nt.clear();
            }
        }
        #[cfg(not(feature = "freertos"))]
        {
            self.base.set_stop_flag();
        }
    }

    fn join(&self) {
        #[cfg(feature = "freertos")]
        {
            if self.dispatcher_task.lock().is_some() {
                task_suspend(std::ptr::null_mut());
            }
        }
        #[cfg(not(feature = "freertos"))]
        {}
    }

    fn register_enqueued_event_handler(&self, handler: EnqueuedEventHandlerFunc) -> HandlerID {
        self.base.register_enqueued_event_handler_impl(handler)
    }

    fn unregister_enqueued_event_handler(&self, id: HandlerID) {
        self.base.unregister_enqueued_event_handler_impl(id);
    }

    fn delete_safe(&self) -> bool { true }

    fn get_pending_events_snapshot(&self) -> Vec<(HandlerID, EventID, Vec<Variant>)> {
        self.base.get_pending_events_snapshot_impl()
    }

    fn clear_pending_events(&self) {
        self.base.clear_pending_events_impl();
    }

    fn find_active_timer(&self, timer_id: TimerID) -> Option<TimerInfo> {
        self.base.find_active_timer(timer_id)
    }
}
