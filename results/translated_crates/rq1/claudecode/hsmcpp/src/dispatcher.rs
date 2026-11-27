// dispatcher.rs - 事件分发器（对应 IHsmEventDispatcher.hpp, HsmEventDispatcherBase.hpp/cpp, HsmEventDispatcherSTD.hpp/cpp）
// 提供事件分发器 trait 和基于标准库的实现
#![allow(dead_code, unused_variables, unused_assignments, unused_mut)]

use std::collections::{HashMap, LinkedList};
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use crate::types::*;

/// 默认事件队列大小
const DISPATCHER_DEFAULT_EVENTS_CACHE_SIZE: usize = 10;

// ============================================================================
// 回调类型
// ============================================================================

/// 事件处理器回调：返回 true 表示处理器有效，false 表示应被注销
pub type EventHandlerFunc = Box<dyn FnMut() -> bool + Send>;

/// 定时器事件处理器回调
pub type TimerHandlerFunc = Box<dyn FnMut(TimerID) -> bool + Send>;

/// 队列事件处理器回调
pub type EnqueuedEventHandlerFunc = Box<dyn FnMut(EventID) -> bool + Send>;

/// 动作处理器回调
pub type ActionHandlerFunc = Box<dyn FnOnce() + Send>;

// ============================================================================
// 内部类型
// ============================================================================

/// 定时器信息
#[derive(Clone)]
struct TimerInfo {
    handler_id: HandlerID,
    interval_ms: u32,
    is_single_shot: bool,
}

/// 队列事件信息
#[derive(Clone)]
struct EnqueuedEventInfo {
    handler_id: HandlerID,
    event_id: EventID,
}

/// 运行中定时器信息
struct RunningTimerInfo {
    started_at: Instant,
    elapse_after: Instant,
}

// ============================================================================
/// 事件分发器 trait — 对应 C++ IHsmEventDispatcher
pub trait EventDispatcher: Send + Sync {
    /// 启动事件分发
    fn start(&self) -> bool;

    /// 停止事件分发
    fn stop(&self);

    /// 注册事件处理器
    fn register_event_handler(&self, handler: EventHandlerFunc) -> HandlerID;

    /// 注销事件处理器
    fn unregister_event_handler(&self, handler_id: HandlerID);

    /// 注册队列事件处理器
    fn register_enqueued_event_handler(&self, handler: EnqueuedEventHandlerFunc) -> HandlerID;

    /// 注销队列事件处理器
    fn unregister_enqueued_event_handler(&self, handler_id: HandlerID);

    /// 发出事件（线程安全）
    fn emit_event(&self, handler_id: HandlerID);

    /// 将事件加入队列（中断安全）
    fn enqueue_event(&self, handler_id: HandlerID, event: EventID) -> bool;

    /// 将动作加入队列，在分发器线程上执行
    fn enqueue_action(&self, action: ActionHandlerFunc);

    /// 注册定时器处理器
    fn register_timer_handler(&self, handler: TimerHandlerFunc) -> HandlerID;

    /// 注销定时器处理器
    fn unregister_timer_handler(&self, handler_id: HandlerID);

    /// 启动定时器
    fn start_timer(
        &self,
        handler_id: HandlerID,
        timer_id: TimerID,
        interval_ms: u32,
        is_single_shot: bool,
    );

    /// 重启定时器
    fn restart_timer(&self, timer_id: TimerID);

    /// 停止定时器
    fn stop_timer(&self, timer_id: TimerID);

    /// 检查定时器是否正在运行
    fn is_timer_running(&self, timer_id: TimerID) -> bool;
}

// ============================================================================
/// 基于标准库的事件分发器实现 — 对应 HsmEventDispatcherSTD
///
/// 使用独立线程进行事件分发和定时器管理。
pub struct StdEventDispatcher {
    // 处理器管理（受 handlers_sync 保护）
    handlers_sync: Mutex<HandlersState>,
    // 事件发出同步（受 emit_sync 保护）
    emit_sync: Mutex<EmitState>,
    // 事件通知
    emit_event_cv: Condvar,
    // 定时器通知
    timer_event_cv: Condvar,
    notified_timers_thread: Mutex<bool>,
    // 队列事件同步
    enqueued_events_sync: Mutex<Vec<EnqueuedEventInfo>>,
    // 运行中定时器同步
    running_timers_sync: Mutex<HashMap<TimerID, RunningTimerInfo>>,
    // 下一个处理器 ID
    next_handler_id: AtomicI32,
    // 停止标志
    stop_dispatcher: AtomicBool,
    // 分发线程
    dispatcher_thread: Mutex<Option<thread::JoinHandle<()>>>,
    // 定时器线程
    timers_thread: Mutex<Option<thread::JoinHandle<()>>>,
    // 事件队列容量
    events_cache_size: usize,
}

struct HandlersState {
    event_handlers: HashMap<HandlerID, EventHandlerFunc>,
    enqueued_event_handlers: HashMap<HandlerID, EnqueuedEventHandlerFunc>,
    timer_handlers: HashMap<HandlerID, TimerHandlerFunc>,
    active_timers: HashMap<TimerID, TimerInfo>,
}

struct EmitState {
    pending_events: LinkedList<HandlerID>,
    pending_actions: LinkedList<ActionHandlerFunc>,
}

impl StdEventDispatcher {
    /// 创建新的 StdEventDispatcher 实例
    pub fn new(events_cache_size: Option<usize>) -> Arc<Self> {
        let cache_size = events_cache_size.unwrap_or(DISPATCHER_DEFAULT_EVENTS_CACHE_SIZE);
        Arc::new(StdEventDispatcher {
            handlers_sync: Mutex::new(HandlersState {
                event_handlers: HashMap::new(),
                enqueued_event_handlers: HashMap::new(),
                timer_handlers: HashMap::new(),
                active_timers: HashMap::new(),
            }),
            emit_sync: Mutex::new(EmitState {
                pending_events: LinkedList::new(),
                pending_actions: LinkedList::new(),
            }),
            emit_event_cv: Condvar::new(),
            timer_event_cv: Condvar::new(),
            notified_timers_thread: Mutex::new(false),
            enqueued_events_sync: Mutex::new(Vec::with_capacity(cache_size)),
            running_timers_sync: Mutex::new(HashMap::new()),
            next_handler_id: AtomicI32::new(1),
            stop_dispatcher: AtomicBool::new(false),
            dispatcher_thread: Mutex::new(None),
            timers_thread: Mutex::new(None),
            events_cache_size: cache_size,
        })
    }

    fn get_next_handler_id(&self) -> HandlerID {
        self.next_handler_id.fetch_add(1, Ordering::Relaxed)
    }

    /// 等待分发器停止
    pub fn join(&self) {
        if let Some(handle) = self.dispatcher_thread.lock().unwrap().take() {
            let _ = handle.join();
        }
        if let Some(handle) = self.timers_thread.lock().unwrap().take() {
            let _ = handle.join();
        }
    }

    /// 通知分发器有新事件
    fn notify_dispatcher_about_event(&self) {
        self.emit_event_cv.notify_one();
    }

    /// 通知定时器线程
    fn notify_timers_thread(&self) {
        *self.notified_timers_thread.lock().unwrap() = true;
        self.timer_event_cv.notify_one();
    }

    /// 分发排队的事件（由分发器线程调用）
    fn dispatch_enqueued_events(&self) {
        if self.stop_dispatcher.load(Ordering::Relaxed) {
            return;
        }

        let current_events = {
            let mut guard = self.enqueued_events_sync.lock().unwrap();
            if guard.is_empty() {
                return;
            }
            let events = guard.clone();
            guard.clear();
            events
        };

        let handlers = &mut self.handlers_sync.lock().unwrap().enqueued_event_handlers;

        // 反转顺序遍历（与 C++ 版一致）
        for event_info in current_events.iter().rev() {
            if self.stop_dispatcher.load(Ordering::Relaxed) {
                break;
            }
            if let Some(callback) = handlers.get_mut(&event_info.handler_id) {
                callback(event_info.event_id);
            }
        }
    }

    /// 分发待处理动作（由分发器线程调用）
    fn dispatch_pending_actions(&self) {
        let actions = {
            let mut guard = self.emit_sync.lock().unwrap();
            let mut actions = LinkedList::new();
            std::mem::swap(&mut actions, &mut guard.pending_actions);
            actions
        };

        for action in actions {
            action();
        }
    }

    /// 分发待处理事件（由分发器线程调用）
    fn dispatch_pending_events_impl(&self, events: &LinkedList<HandlerID>) {
        self.dispatch_enqueued_events();

        if self.stop_dispatcher.load(Ordering::Relaxed) || events.is_empty() {
            return;
        }

        // 复制事件处理器以避免递归锁
        let handlers_copy = {
            let handlers_guard = self.handlers_sync.lock().unwrap();
            // 由于 HandlerFunc 是 FnMut，我们需要用不同的方式处理
            // 这里只复制 handler IDs，然后在循环中获取
            let handler_ids: Vec<HandlerID> =
                handlers_guard.event_handlers.keys().cloned().collect();
            handler_ids
        };

        for handler_id in events {
            if self.stop_dispatcher.load(Ordering::Relaxed) {
                break;
            }
            let mut handlers_guard = self.handlers_sync.lock().unwrap();
            if let Some(callback) = handlers_guard.event_handlers.get_mut(handler_id) {
                let is_valid = callback();
                if !is_valid {
                    handlers_guard.event_handlers.remove(handler_id);
                }
            }
            drop(handlers_guard);
        }
    }

    /// 主分发循环
    fn dispatch_pending_events(&self) {
        self.dispatch_pending_actions();

        let events = {
            let mut guard = self.emit_sync.lock().unwrap();
            let mut events = LinkedList::new();
            std::mem::swap(&mut events, &mut guard.pending_events);
            events
        };

        self.dispatch_pending_events_impl(&events);
    }

    /// 分发线程主循环
    fn do_dispatching(self: &Arc<Self>) {
        while !self.stop_dispatcher.load(Ordering::Relaxed) {
            self.dispatch_pending_events();

            if self.stop_dispatcher.load(Ordering::Relaxed) {
                break;
            }

            let mut emit_guard = self.emit_sync.lock().unwrap();
            if emit_guard.pending_events.is_empty() && emit_guard.pending_actions.is_empty() {
                // 等待事件
                let result = self
                    .emit_event_cv
                    .wait(emit_guard)
                    .unwrap();
                emit_guard = result;
            }
        }
    }

    /// 处理定时器事件（内部）
    fn handle_timer_event_internal(&self, timer_id: TimerID) -> u32 {
        if timer_id == INVALID_HSM_TIMER_ID {
            return 0;
        }

        let mut handlers_guard = self.handlers_sync.lock().unwrap();

        let next_interval_ms = if let Some(timer_info) = handlers_guard.active_timers.get(&timer_id) {
            let handler_id = timer_info.handler_id;
            let interval = if timer_info.is_single_shot { 0 } else { timer_info.interval_ms };

            if interval == 0 {
                handlers_guard.active_timers.remove(&timer_id);
            }

            if let Some(handler) = handlers_guard.timer_handlers.get_mut(&handler_id) {
                handler(timer_id);
            }

            interval
        } else {
            0
        };

        next_interval_ms
    }

    /// 定时器线程主循环
    fn handle_timers(self: &Arc<Self>, timer_event_sync: Arc<Mutex<()>>) {
        while !self.stop_dispatcher.load(Ordering::Relaxed) {
            let timer_sync_guard = timer_event_sync.lock().unwrap();

            let mut running_timers = self.running_timers_sync.lock().unwrap();

            if running_timers.is_empty() {
                drop(running_timers);
                drop(timer_sync_guard);

                // 等待定时器事件
                drop(timer_event_sync.lock().unwrap());
                drop(self.timer_event_cv.wait(timer_event_sync.lock().unwrap()));
                continue;
            }

            // 找到最近的过期时间
            let mut earliest_timer_id: Option<TimerID> = None;
            let mut earliest_elapse = Instant::now() + Duration::from_secs(3600);

            for (id, timer) in running_timers.iter() {
                if timer.elapse_after < earliest_elapse {
                    earliest_elapse = timer.elapse_after;
                    earliest_timer_id = Some(*id);
                }
            }

            let waiting_timer_id = earliest_timer_id.unwrap();
            let now = Instant::now();

            let wait_duration = if earliest_elapse > now {
                earliest_elapse.duration_since(now)
            } else {
                Duration::from_millis(0)
            };

            drop(running_timers);
            *self.notified_timers_thread.lock().unwrap() = false;

            let wait_result = if wait_duration.as_millis() > 0 {
                let wait_ms = wait_duration.as_millis() as u32;
                // 有限等待
                let (new_guard, result) = self
                    .timer_event_cv
                    .wait_timeout(timer_sync_guard, Duration::from_millis(wait_ms as u64))
                    .unwrap();
                let was_notified = *self.notified_timers_thread.lock().unwrap();
                (*self.notified_timers_thread.lock().unwrap()) = false;
                drop(new_guard);
                !result.timed_out() && was_notified
            } else {
                // 定时器已过期，立即触发
                false
            };

            if !wait_result {
                // 超时到期或定时器已过期
                let wakeup_time = Instant::now();
                let mut running_timers = self.running_timers_sync.lock().unwrap();

                if let Some(timer) = running_timers.get_mut(&waiting_timer_id) {
                    drop(running_timers);
                    let next_interval_ms =
                        self.handle_timer_event_internal(waiting_timer_id);

                    let mut running_timers = self.running_timers_sync.lock().unwrap();
                    if next_interval_ms > 0 {
                        if let Some(timer) = running_timers.get_mut(&waiting_timer_id) {
                            timer.started_at = wakeup_time;
                            timer.elapse_after =
                                timer.started_at + Duration::from_millis(next_interval_ms as u64);
                        }
                    } else {
                        running_timers.remove(&waiting_timer_id);
                    }
                }
            }
            // 如果被 start/stop 操作唤醒，什么都不做
        }
    }

    /// 平台特定的启动定时器实现
    fn start_timer_impl(&self, timer_id: TimerID, interval_ms: u32) {
        let mut running = self.running_timers_sync.lock().unwrap();
        let now = Instant::now();

        if let Some(timer) = running.get_mut(&timer_id) {
            // 重启定时器
            timer.started_at = now;
            timer.elapse_after = now + Duration::from_millis(interval_ms as u64);
        } else {
            // 新定时器
            running.insert(
                timer_id,
                RunningTimerInfo {
                    started_at: now,
                    elapse_after: now + Duration::from_millis(interval_ms as u64),
                },
            );
        }
    }

    /// 平台特定的停止定时器实现
    fn stop_timer_impl(&self, timer_id: TimerID) {
        let mut running = self.running_timers_sync.lock().unwrap();
        running.remove(&timer_id);
    }
}

impl Drop for StdEventDispatcher {
    fn drop(&mut self) {
        self.stop();
        // 不在此处 join，因为 Arc 可能在其他地方被引用
    }
}

impl EventDispatcher for StdEventDispatcher {
    fn start(&self) -> bool {
        // 始终返回 true — 实际线程启动由 start_threads() 处理
        self.stop_dispatcher.store(false, Ordering::Relaxed);
        true
    }

    fn stop(&self) {
        self.stop_dispatcher.store(true, Ordering::Relaxed);
        self.notify_dispatcher_about_event();
        self.notify_timers_thread();

        // 注销所有事件处理器
        let mut handlers = self.handlers_sync.lock().unwrap();
        handlers.event_handlers.clear();

        // 清空待处理事件
        let mut emit = self.emit_sync.lock().unwrap();
        emit.pending_events.clear();
    }

    fn register_event_handler(&self, mut handler: EventHandlerFunc) -> HandlerID {
        let id = self.get_next_handler_id();
        let mut guard = self.handlers_sync.lock().unwrap();
        guard.event_handlers.insert(id, handler);
        id
    }

    fn unregister_event_handler(&self, handler_id: HandlerID) {
        {
            let mut guard = self.emit_sync.lock().unwrap();
            // 从待处理列表中移除
            let mut new_list = LinkedList::new();
            std::mem::swap(&mut new_list, &mut guard.pending_events);
            guard.pending_events = new_list
                .into_iter()
                .filter(|id| *id != handler_id)
                .collect();
        }
        {
            let mut guard = self.handlers_sync.lock().unwrap();
            guard.event_handlers.remove(&handler_id);
        }
    }

    fn register_enqueued_event_handler(&self, mut handler: EnqueuedEventHandlerFunc) -> HandlerID {
        let id = self.get_next_handler_id();
        let mut guard = self.handlers_sync.lock().unwrap();
        guard.enqueued_event_handlers.insert(id, handler);
        id
    }

    fn unregister_enqueued_event_handler(&self, handler_id: HandlerID) {
        let mut guard = self.handlers_sync.lock().unwrap();
        guard.enqueued_event_handlers.remove(&handler_id);
    }

    fn emit_event(&self, handler_id: HandlerID) {
        {
            let mut guard = self.emit_sync.lock().unwrap();
            guard.pending_events.push_back(handler_id);
        }
        self.notify_dispatcher_about_event();
    }

    fn enqueue_event(&self, handler_id: HandlerID, event: EventID) -> bool {
        let mut guard = self.enqueued_events_sync.lock().unwrap();
        if guard.len() < self.events_cache_size {
            guard.push(EnqueuedEventInfo {
                handler_id,
                event_id: event,
            });
            drop(guard);
            self.notify_dispatcher_about_event();
            true
        } else {
            false
        }
    }

    fn enqueue_action(&self, action: ActionHandlerFunc) {
        {
            let mut guard = self.emit_sync.lock().unwrap();
            guard.pending_actions.push_back(action);
        }
        self.notify_dispatcher_about_event();
    }

    fn register_timer_handler(&self, mut handler: TimerHandlerFunc) -> HandlerID {
        let id = self.get_next_handler_id();
        let mut guard = self.handlers_sync.lock().unwrap();
        guard.timer_handlers.insert(id, handler);
        id
    }

    fn unregister_timer_handler(&self, handler_id: HandlerID) {
        let mut guard = self.handlers_sync.lock().unwrap();
        if let Some(_handler) = guard.timer_handlers.remove(&handler_id) {
            // 停止所有与此处理器关联的定时器
            let timer_ids: Vec<TimerID> = guard
                .active_timers
                .iter()
                .filter(|(_, info)| info.handler_id == handler_id)
                .map(|(id, _)| *id)
                .collect();

            for timer_id in timer_ids {
                self.stop_timer_impl(timer_id);
                guard.active_timers.remove(&timer_id);
            }
        }
    }

    fn start_timer(
        &self,
        handler_id: HandlerID,
        timer_id: TimerID,
        interval_ms: u32,
        is_single_shot: bool,
    ) {
        if interval_ms == 0 {
            return;
        }

        let mut guard = self.handlers_sync.lock().unwrap();
        if guard.timer_handlers.contains_key(&handler_id) {
            if let Some(timer) = guard.active_timers.get_mut(&timer_id) {
                // 重启定时器
                timer.handler_id = handler_id;
                timer.interval_ms = interval_ms;
                timer.is_single_shot = is_single_shot;
                self.stop_timer_impl(timer_id);
                self.start_timer_impl(timer_id, interval_ms);
            } else {
                // 新定时器
                guard.active_timers.insert(
                    timer_id,
                    TimerInfo {
                        handler_id,
                        interval_ms,
                        is_single_shot,
                    },
                );
                self.start_timer_impl(timer_id, interval_ms);
            }
        }

        // 唤醒定时器线程
        self.notify_timers_thread();
    }

    fn restart_timer(&self, timer_id: TimerID) {
        let guard = self.handlers_sync.lock().unwrap();
        if let Some(timer) = guard.active_timers.get(&timer_id) {
            let interval = timer.interval_ms;
            let is_single = timer.is_single_shot;
            drop(guard);
            self.stop_timer_impl(timer_id);
            self.start_timer_impl(timer_id, interval);
            self.notify_timers_thread();
        }
    }

    fn stop_timer(&self, timer_id: TimerID) {
        let mut guard = self.handlers_sync.lock().unwrap();
        if guard.active_timers.contains_key(&timer_id) {
            self.stop_timer_impl(timer_id);
            guard.active_timers.remove(&timer_id);
        }
    }

    fn is_timer_running(&self, timer_id: TimerID) -> bool {
        let guard = self.handlers_sync.lock().unwrap();
        guard.active_timers.contains_key(&timer_id)
    }
}

// ============================================================================
/// 启动调度器线程的扩展函数（需要在 Arc<StdEventDispatcher> 上调用）
impl StdEventDispatcher {
    /// 启动分发线程（必须通过 Arc 调用）
    pub fn start_threads(self: &Arc<Self>) -> bool {
        if self.dispatcher_thread.lock().unwrap().is_some() {
            return true;
        }

        self.stop_dispatcher.store(false, Ordering::Relaxed);

        // 启动分发器线程
        let dispatcher_arc = Arc::clone(self);
        let handle = thread::spawn(move || {
            dispatcher_arc.do_dispatching();
        });
        *self.dispatcher_thread.lock().unwrap() = Some(handle);

        // 启动定时器线程
        let timer_arc = Arc::clone(self);
        let timer_sync = Arc::new(Mutex::new(()));
        let timer_sync_clone = Arc::clone(&timer_sync);
        let timer_handle = thread::spawn(move || {
            timer_arc.handle_timers(timer_sync_clone);
        });
        *self.timers_thread.lock().unwrap() = Some(timer_handle);

        true
    }
}
