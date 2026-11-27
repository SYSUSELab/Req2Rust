// Definition of the Dispatcher trait and supporting types that abstract platform-specific event dispatching and timer services. Includes common logic optionally usable by implementors.

use crate::{HandlerID, TimerID, EventID, EventHandlerFunc, TimerHandlerFunc, Variant};
use std::sync::Arc;
use std::collections::HashMap;

#[cfg(feature = "freertos")]
mod sync_impl {
    use std::cell::UnsafeCell;
    use std::ops::{Deref, DerefMut};

    extern "C" {
        fn taskENTER_CRITICAL();
        fn taskEXIT_CRITICAL();
        fn taskENTER_CRITICAL_FROM_ISR();
        fn taskEXIT_CRITICAL_FROM_ISR();
        fn xPortIsInsideInterrupt() -> i32;
    }

    fn is_inside_interrupt() -> bool {
        unsafe { xPortIsInsideInterrupt() != 0 }
    }

    fn enter_critical_from_isr() {
        unsafe { taskENTER_CRITICAL_FROM_ISR(); }
    }

    fn enter_critical() {
        unsafe { taskENTER_CRITICAL(); }
    }

    fn exit_critical(mode: CriticalMode) {
        match mode {
            CriticalMode::Task => unsafe { taskEXIT_CRITICAL() },
            CriticalMode::ISR => unsafe { taskEXIT_CRITICAL_FROM_ISR() },
        }
    }

    enum CriticalMode {
        Task,
        ISR,
    }

    pub struct Lock<T> {
        data: UnsafeCell<T>,
    }

    unsafe impl<T: Send> Sync for Lock<T> {}

    impl<T> Lock<T> {
        pub fn new(data: T) -> Self {
            Lock { data: UnsafeCell::new(data) }
        }

        pub fn lock(&self) -> LockGuard<'_, T> {
            let is_isr = is_inside_interrupt();
            let mode = if is_isr {
                enter_critical_from_isr();
                CriticalMode::ISR
            } else {
                enter_critical();
                CriticalMode::Task
            };
            LockGuard { lock: self, mode }
        }
    }

    pub struct LockGuard<'a, T> {
        lock: &'a Lock<T>,
        mode: CriticalMode,
    }

    impl<'a, T> Deref for LockGuard<'a, T> {
        type Target = T;
        fn deref(&self) -> &T {
            unsafe { &*self.lock.data.get() }
        }
    }

    impl<'a, T> DerefMut for LockGuard<'a, T> {
        fn deref_mut(&mut self) -> &mut T {
            unsafe { &mut *self.lock.data.get() }
        }
    }

    impl<'a, T> Drop for LockGuard<'a, T> {
        fn drop(&mut self) {
            exit_critical(self.mode);
        }
    }
}

#[cfg(not(feature = "freertos"))]
mod sync_impl {
    pub struct Lock<T>(std::sync::Mutex<T>);
    impl<T> Lock<T> {
        pub fn new(data: T) -> Self {
            Lock(std::sync::Mutex::new(data))
        }
        pub fn lock(&self) -> std::sync::MutexGuard<'_, T> {
            self.0.lock().unwrap()
        }
    }
}
pub(crate) use sync_impl::Lock;


// unit_id: unit.rust.dispatcher.trait_def
// ... (keep the long comment)
// BEGIN GENERATED BODY unit.rust.dispatcher.trait_def
pub type EnqueuedEventHandlerFunc = Box<dyn Fn(EventID, &[Variant]) + Send + Sync>;

pub type ActionHandlerFunc = Box<dyn FnOnce() + Send>;

pub trait Dispatcher: Send + Sync {
    fn register_event_handler(&self, handler: EventHandlerFunc) -> HandlerID;
    fn unregister_event_handler(&self, id: HandlerID);
    fn register_timer_handler(&self, handler: TimerHandlerFunc) -> HandlerID;
    fn unregister_timer_handler(&self, id: HandlerID);
    fn start_timer(&self, handler_id: HandlerID, timer_id: TimerID, interval_ms: u32, is_single_shot: bool) -> bool;
    fn stop_timer(&self, timer_id: TimerID);
    fn restart_timer(&self, timer_id: TimerID);
    fn emit_event(&self, handler_id: HandlerID, event: EventID, args: &[Variant]);
    fn enqueue_event(&self, handler_id: HandlerID, event: EventID) -> bool;
    fn start(&self) -> bool;
    fn stop(&self);
    fn join(&self);
    fn register_enqueued_event_handler(&self, handler: EnqueuedEventHandlerFunc) -> HandlerID;
    fn unregister_enqueued_event_handler(&self, id: HandlerID);
    fn delete_safe(&self) -> bool { false }
    fn get_pending_events_snapshot(&self) -> Vec<(HandlerID, EventID, Vec<Variant>)> { vec![] }
    fn clear_pending_events(&self) {}
    fn find_active_timer(&self, timer_id: TimerID) -> Option<TimerInfo> { None }
}
// END GENERATED BODY unit.rust.dispatcher.trait_def

// unit_id: unit.rust.dispatcher.base_utils
// ...
// BEGIN GENERATED BODY unit.rust.dispatcher.base_utils
#[derive(Clone, Copy)]
pub struct TimerInfo {
    pub timer_id: TimerID,
    pub interval_ms: u32,
    pub is_single_shot: bool,
    pub handler_id: HandlerID,
}

struct EnqueuedEventInfo {
    handler_id: HandlerID,
    event: EventID,
}

struct PendingEventInfo {
    handler_id: HandlerID,
    event: EventID,
    args: Vec<Variant>,
}

pub struct DispatcherBase {
    handler_id_counter: std::sync::atomic::AtomicU64,
    event_handlers: Lock<HashMap<HandlerID, EventHandlerFunc>>,
    timer_handlers: Lock<HashMap<HandlerID, TimerHandlerFunc>>,
    enqueued_event_handlers: Lock<HashMap<HandlerID, EnqueuedEventHandlerFunc>>,
    active_timers: Lock<HashMap<TimerID, TimerInfo>>,
    pending_events: Lock<Vec<PendingEventInfo>>,
    enqueued_events: Lock<Vec<EnqueuedEventInfo>>,
    pending_actions: Lock<Vec<ActionHandlerFunc>>,
    stop_flag: std::sync::atomic::AtomicBool,
}

impl DispatcherBase {
    pub fn new(cache_size: usize) -> Self {
        DispatcherBase {
            handler_id_counter: std::sync::atomic::AtomicU64::new(1),
            event_handlers: Lock::new(HashMap::new()),
            timer_handlers: Lock::new(HashMap::new()),
            enqueued_event_handlers: Lock::new(HashMap::new()),
            active_timers: Lock::new(HashMap::new()),
            pending_events: Lock::new(Vec::new()),
            enqueued_events: Lock::new(Vec::with_capacity(cache_size)),
            pending_actions: Lock::new(Vec::new()),
            stop_flag: std::sync::atomic::AtomicBool::new(false),
        }
    }

    pub fn get_next_handler_id(&self) -> HandlerID {
        self.handler_id_counter.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    }

    pub fn register_event_handler_impl(&self, handler: EventHandlerFunc) -> HandlerID {
        let id = self.get_next_handler_id();
        let mut handlers = self.event_handlers.lock();
        handlers.insert(id, handler);
        id
    }

    pub fn unregister_event_handler_impl(&self, id: HandlerID) {
        let mut handlers = self.event_handlers.lock();
        handlers.remove(&id);
    }

    pub fn register_timer_handler_impl(&self, handler: TimerHandlerFunc) -> HandlerID {
        let id = self.get_next_handler_id();
        let mut handlers = self.timer_handlers.lock();
        handlers.insert(id, handler);
        id
    }

    pub fn unregister_timer_handler_impl<F: Fn(TimerID)>(&self, id: HandlerID, stop_platform_timer: F) {
        let timer_ids: Vec<TimerID> = {
            let active_timers = self.active_timers.lock();
            active_timers.iter()
                .filter_map(|(&tid, info)| if info.handler_id == id { Some(tid) } else { None })
                .collect()
        };
        for tid in &timer_ids {
            stop_platform_timer(*tid);
        }
        {
            let mut active_timers = self.active_timers.lock();
            for tid in &timer_ids {
                active_timers.remove(tid);
            }
        }
        {
            let mut timer_handlers = self.timer_handlers.lock();
            timer_handlers.remove(&id);
        }
    }

    pub fn emit_event_impl<F: Fn()>(&self, handler_id: HandlerID, event: EventID, args: &[Variant], notify_dispatcher: F) {
        {
            let mut events = self.pending_events.lock();
            events.push(PendingEventInfo {
                handler_id,
                event,
                args: args.to_vec(),
            });
        }
        notify_dispatcher();
    }

    pub fn enqueue_event_impl(&self, handler_id: HandlerID, event: EventID) -> bool {
        let mut eq = self.enqueued_events.lock();
        if eq.len() < eq.capacity() {
            eq.push(EnqueuedEventInfo {
                handler_id,
                event,
            });
            true
        } else {
            false
        }
    }

    pub fn enqueue_action_impl(&self, action: ActionHandlerFunc) {
        let mut actions = self.pending_actions.lock();
        actions.push(action);
    }

    pub fn add_active_timer(&self, info: TimerInfo) {
        let mut active = self.active_timers.lock();
        active.insert(info.timer_id, info);
    }

    pub fn get_active_timer_info(&self, timer_id: TimerID) -> Option<TimerInfo> {
        let active = self.active_timers.lock();
        active.get(&timer_id).cloned()
    }

    pub fn remove_active_timer(&self, timer_id: TimerID) {
        let mut active = self.active_timers.lock();
        active.remove(&timer_id);
    }

    pub fn pending_events_is_empty(&self) -> bool {
        self.pending_events.lock().is_empty()
    }

    pub fn enqueued_events_is_empty(&self) -> bool {
        self.enqueued_events.lock().is_empty()
    }

    pub fn pending_actions_is_empty(&self) -> bool {
        self.pending_actions.lock().is_empty()
    }

    pub fn timer_stop_flag(&self) -> bool {
        self.stop_flag.load(std::sync::atomic::Ordering::Relaxed)
    }

    pub fn clear_stop_flag(&self) {
        self.stop_flag.store(false, std::sync::atomic::Ordering::Relaxed);
    }

    pub fn set_stop_flag(&self) {
        self.stop_flag.store(true, std::sync::atomic::Ordering::Relaxed);
    }

    pub fn find_active_timer(&self, timer_id: TimerID) -> Option<TimerInfo> {
        self.get_active_timer_info(timer_id)
    }

    pub fn get_active_timers_snapshot(&self) -> HashMap<TimerID, TimerInfo> {
        self.active_timers.lock().clone()
    }

    pub fn handle_timer_event(&self, timer_id: TimerID) -> bool {
        let (handler_id, is_single_shot) = {
            let active = self.active_timers.lock();
            active.get(&timer_id).map(|info| (info.handler_id, info.is_single_shot)).unwrap_or((0, true))
        };
        if handler_id != 0 {
            let handlers = self.timer_handlers.lock();
            if let Some(handler) = handlers.get(&handler_id) {
                (handler)(timer_id);
            }
        }
        if is_single_shot {
            self.remove_active_timer(timer_id);
            false
        } else {
            true
        }
    }

    pub fn call_timer_handler(&self, timer_id: TimerID) {
        let handler_id = {
            let active = self.active_timers.lock();
            active.get(&timer_id).map(|info| info.handler_id)
        };
        if let Some(hid) = handler_id {
            let handlers = self.timer_handlers.lock();
            if let Some(handler) = handlers.get(&hid) {
                handler(timer_id);
            }
        }
    }

    pub fn register_enqueued_event_handler_impl(&self, handler: EnqueuedEventHandlerFunc) -> HandlerID {
        let id = self.get_next_handler_id();
        let mut handlers = self.enqueued_event_handlers.lock();
        handlers.insert(id, handler);
        id
    }

    pub fn unregister_enqueued_event_handler_impl(&self, id: HandlerID) {
        let mut handlers = self.enqueued_event_handlers.lock();
        handlers.remove(&id);
    }

    pub fn get_pending_events_snapshot_impl(&self) -> Vec<(HandlerID, EventID, Vec<Variant>)> {
        self.pending_events.lock()
            .iter().map(|e| (e.handler_id, e.event, e.args.clone())).collect()
    }

    pub fn clear_pending_events_impl(&self) {
        self.pending_events.lock().clear();
    }

    pub fn unregister_all_event_handlers<F: Fn(TimerID)>(&self, stop_platform_timer: F) {
        let timer_ids: Vec<TimerID> = {
            let active_timers = self.active_timers.lock();
            active_timers.keys().cloned().collect()
        };
        for tid in &timer_ids {
            stop_platform_timer(*tid);
        }
        {
            let mut active_timers = self.active_timers.lock();
            for tid in &timer_ids {
                active_timers.remove(tid);
            }
        }
        self.event_handlers.lock().clear();
        self.enqueued_event_handlers.lock().clear();
        self.timer_handlers.lock().clear();
    }

    pub fn dispatch_pending_actions(&self) {
        let actions = {
            let mut guard = self.pending_actions.lock();
            std::mem::take(&mut *guard)
        };
        for action in actions {
            action();
        }
    }

    pub fn dispatch_enqueued_events(&self) {
        if self.timer_stop_flag() {
            return;
        }
        let enqueued_events = {
            let mut guard = self.enqueued_events.lock();
            std::mem::take(&mut *guard)
        };
        let handlers = self.enqueued_event_handlers.lock();
        for evt in enqueued_events {
            if self.timer_stop_flag() {
                return;
            }
            if let Some(handler) = handlers.get(&evt.handler_id) {
                handler(evt.event, &[]);
            }
        }
    }

    pub fn dispatch_pending_events(&self) {
        self.dispatch_pending_actions();
        self.dispatch_enqueued_events();
        if self.timer_stop_flag() {
            return;
        }
        let pending_events = {
            let mut guard = self.pending_events.lock();
            std::mem::take(&mut *guard)
        };
        let handlers = self.event_handlers.lock();
        for evt in pending_events {
            if self.timer_stop_flag() {
                return;
            }
            if let Some(handler) = handlers.get(&evt.handler_id) {
                handler(evt.event, &evt.args[..]);
            }
        }
    }
}
// END GENERATED BODY unit.rust.dispatcher.base_utils
