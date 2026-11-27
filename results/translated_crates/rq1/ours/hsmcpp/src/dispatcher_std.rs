pub(crate) use crate::*;

use crate::dispatcher::DispatcherBase;
use crate::dispatcher::{TimerInfo, EnqueuedEventHandlerFunc};
use crate::{HandlerID, TimerID, EventID, Variant, EventHandlerFunc, TimerHandlerFunc};
use std::sync::{Arc, Mutex, Condvar};
use std::thread::JoinHandle;
use std::collections::HashMap;
use std::time::{Instant, Duration};

pub struct StdDispatcher {
    base: Arc<DispatcherBase>,
    dispatch_handle: Mutex<Option<JoinHandle<()>>>,
    timer_handle: Mutex<Option<JoinHandle<()>>>,
    work_signal: Arc<WorkSignal>,
    timer_signal: Arc<TimerSignal>,
    timer_start_times: Arc<Mutex<HashMap<TimerID, Instant>>>,
}

struct WorkSignal {
    flag: Mutex<bool>,
    cv: Condvar,
}

struct TimerSignal {
    flag: Mutex<bool>,
    cv: Condvar,
}

impl StdDispatcher {
    pub fn create(events_cache_size: usize) -> Arc<StdDispatcher> {
        Arc::new(StdDispatcher {
            base: Arc::new(DispatcherBase::new(events_cache_size)),
            dispatch_handle: Mutex::new(None),
            timer_handle: Mutex::new(None),
            work_signal: Arc::new(WorkSignal {
                flag: Mutex::new(false),
                cv: Condvar::new(),
            }),
            timer_signal: Arc::new(TimerSignal {
                flag: Mutex::new(false),
                cv: Condvar::new(),
            }),
            timer_start_times: Arc::new(Mutex::new(HashMap::new())),
        })
    }
}

impl crate::dispatcher::Dispatcher for StdDispatcher {
    fn register_event_handler(&self, handler: EventHandlerFunc) -> HandlerID {
        self.base.register_event_handler_impl(handler)
    }
    fn unregister_event_handler(&self, id: HandlerID) {
        self.base.unregister_event_handler_impl(id);
    }
    fn register_timer_handler(&self, handler: TimerHandlerFunc) -> HandlerID {
        self.base.register_timer_handler_impl(handler)
    }
    fn unregister_timer_handler(&self, id: HandlerID) {
        self.base.unregister_timer_handler_impl(id, |_| {});
    }
    fn start_timer(
        &self,
        handler_id: HandlerID,
        timer_id: TimerID,
        interval_ms: u32,
        is_single_shot: bool,
    ) -> bool {
        if interval_ms == 0 {
            return false;
        }
        // Cancel any existing timer with same ID
        self.stop_timer(timer_id);
        // Record start time
        {
            let mut times = self.timer_start_times.lock().unwrap();
            times.insert(timer_id, Instant::now());
        }
        // Add to active timers
        let info = TimerInfo {
            timer_id,
            interval_ms,
            is_single_shot,
            handler_id,
        };
        self.base.add_active_timer(info);
        // Lazy start timer thread
        let mut handle_guard = self.timer_handle.lock().unwrap();
        if handle_guard.is_none() {
            let base = self.base.clone();
            let starts = self.timer_start_times.clone();
            let sig = self.timer_signal.clone();
            let handle = std::thread::spawn(move || {
                timer_loop(base, starts, sig);
            });
            *handle_guard = Some(handle);
        }
        true
    }
    fn stop_timer(&self, timer_id: TimerID) {
        self.base.remove_active_timer(timer_id);
        self.timer_start_times.lock().unwrap().remove(&timer_id);
    }
    fn restart_timer(&self, timer_id: TimerID) {
        if let Some(info) = self.base.get_active_timer_info(timer_id) {
            let handler_id = info.handler_id;
            let interval = info.interval_ms;
            let single = info.is_single_shot;
            self.start_timer(handler_id, timer_id, interval, single);
        }
    }
    fn emit_event(&self, handler_id: HandlerID, event: EventID, args: &[Variant]) {
        self.base.emit_event_impl(handler_id, event, args, || {
            let mut flag = self.work_signal.flag.lock().unwrap();
            *flag = true;
            self.work_signal.cv.notify_all();
        });
    }
    fn enqueue_event(&self, handler_id: HandlerID, event: EventID) -> bool {
        let result = self.base.enqueue_event_impl(handler_id, event);
        if result {
            let mut flag = self.work_signal.flag.lock().unwrap();
            *flag = true;
            self.work_signal.cv.notify_all();
        }
        result
    }
    fn start(&self) -> bool {
        let mut guard = self.dispatch_handle.lock().unwrap();
        if guard.is_none() {
            self.base.clear_stop_flag();
            let base = self.base.clone();
            let work_signal = self.work_signal.clone();
            let handle = std::thread::spawn(move || {
                dispatch_loop(base, work_signal);
            });
            *guard = Some(handle);
            true
        } else {
            true
        }
    }
    fn stop(&self) {
        self.base.set_stop_flag();
        // Wake dispatch thread
        {
            let mut flag = self.work_signal.flag.lock().unwrap();
            *flag = true;
            self.work_signal.cv.notify_all();
        }
        // Unregister all handlers (stops timers)
        self.base
            .unregister_all_event_handlers(|tid| {
                self.stop_timer(tid);
            });
        // Wake timer thread
        {
            let mut flag = self.timer_signal.flag.lock().unwrap();
            *flag = true;
            self.timer_signal.cv.notify_all();
        }
    }
    fn join(&self) {
        if let Some(handle) = self.dispatch_handle.lock().unwrap().take() {
            handle.join().ok();
        }
        if let Some(handle) = self.timer_handle.lock().unwrap().take() {
            handle.join().ok();
        }
    }
    fn register_enqueued_event_handler(
        &self,
        handler: crate::dispatcher::EnqueuedEventHandlerFunc,
    ) -> HandlerID {
        self.base.register_enqueued_event_handler_impl(handler)
    }
    fn unregister_enqueued_event_handler(&self, id: HandlerID) {
        self.base.unregister_enqueued_event_handler_impl(id);
    }
    fn delete_safe(&self) -> bool {
        true
    }
    fn get_pending_events_snapshot(
        &self,
    ) -> Vec<(HandlerID, EventID, Vec<Variant>)> {
        self.base.get_pending_events_snapshot_impl()
    }
    fn clear_pending_events(&self) {
        self.base.clear_pending_events_impl();
    }
    fn find_active_timer(&self, timer_id: TimerID) -> Option<TimerInfo> {
        self.base.find_active_timer(timer_id)
    }
}

impl Drop for StdDispatcher {
    fn drop(&mut self) {
        self.stop();
        self.join();
    }
}

fn dispatch_loop(base: Arc<DispatcherBase>, work_signal: Arc<WorkSignal>) {
    loop {
        base.dispatch_pending_events();
        let mut flag = work_signal.flag.lock().unwrap();
        *flag = !base.pending_events_is_empty()
            || !base.enqueued_events_is_empty()
            || !base.pending_actions_is_empty();
        if base.timer_stop_flag() {
            break;
        }
        while !*flag {
            flag = work_signal.cv.wait(flag).unwrap();
            if base.timer_stop_flag() {
                return;
            }
        }
    }
}

fn timer_loop(
    base: Arc<DispatcherBase>,
    timer_start_times: Arc<Mutex<HashMap<TimerID, Instant>>>,
    timer_signal: Arc<TimerSignal>,
) {
    loop {
        if base.timer_stop_flag() {
            break;
        }
        let now = Instant::now();
        // Collect expired timers
        let expired: Vec<TimerID> = {
            let times_lock = timer_start_times.lock().unwrap();
            let active_map = base.get_active_timers_snapshot();
            let mut ids = Vec::new();
            for (&tid, info) in active_map.iter() {
                if let Some(start) = times_lock.get(&tid) {
                    if now.duration_since(*start) >= Duration::from_millis(info.interval_ms as u64) {
                        ids.push(tid);
                    }
                }
            }
            ids
        };
        for tid in expired {
            base.handle_timer_event(tid);
            // After handling, check if we should remove or reset
            let info = base.get_active_timer_info(tid);
            if let Some(info) = info {
                if info.is_single_shot {
                    base.remove_active_timer(tid);
                    {
                        let mut times = timer_start_times.lock().unwrap();
                        times.remove(&tid);
                    }
                } else {
                    // periodic: reset start time to now
                    let mut times = timer_start_times.lock().unwrap();
                    times.insert(tid, Instant::now());
                }
            }
        }
        // Sleep a short time; also react to stop signal
        let mut flag = timer_signal.flag.lock().unwrap();
        *flag = false;
        let _ = timer_signal.cv.wait_timeout(flag, Duration::from_millis(10)).unwrap();
    }
}
