// hsm_impl.rs - HSM 核心实现（对应 HsmImpl.cpp, HsmImpl.hpp）
// 包含层次状态机的全部核心逻辑：状态管理、转移处理、历史状态、最终状态等
#![allow(dead_code, unused_imports)]

use std::cmp::Ordering;
use std::collections::{HashMap, LinkedList, VecDeque};
use std::sync::{Arc, Condvar, Mutex, Weak};

use crate::dispatcher::{EventDispatcher, StdEventDispatcher};
use crate::hsm_impl_types::*;
use crate::types::*;
use crate::variant::*;

// ============================================================================
// HsmImpl — HSM 核心实现
// ============================================================================

/// 层次状态机的内部实现
pub struct HsmImpl {
    // 事件分发器
    dispatcher: Option<Weak<StdEventDispatcher>>,
    events_handler_id: HandlerID,
    enqueued_events_handler_id: HandlerID,
    timer_handler_id: HandlerID,
    stop_dispatching: bool,

    // 转移失败回调
    failed_transition_callback: Option<TransitionFailedCallback>,

    // 初始状态和活动状态
    initial_state: StateID,
    active_states: Vec<StateID>,

    // 转移规则：键为 (from_state, event) => Vec<TransitionInfo>
    transitions_by_event: HashMap<(StateID, EventID), Vec<TransitionInfo>>,

    // 已注册状态及其回调
    registered_states: HashMap<StateID, StateCallbacks>,

    // 最终状态：状态 -> 事件
    final_states: HashMap<StateID, EventID>,

    // 子状态：父状态 -> 子状态列表
    substates: HashMap<StateID, Vec<StateID>>,

    // 子状态入口点：父状态 -> 入口点列表
    substate_entry_points: HashMap<StateID, Vec<StateEntryPoint>>,

    // 待处理事件队列
    pending_events: VecDeque<PendingEventInfo>,

    // 定时器注册：timer_id -> event_id
    timers: HashMap<TimerID, EventID>,

    // 历史状态：父状态 -> 历史状态列表
    history_states: HashMap<StateID, Vec<StateID>>,

    // 历史数据：历史状态 ID -> HistoryInfo
    history_data: HashMap<StateID, HistoryInfo>,

    // 状态动作：键为 (state, action_trigger) => Vec<StateActionInfo>
    registered_actions: HashMap<(StateID, StateActionTrigger), Vec<StateActionInfo>>,

    // 线程安全相关
    is_dispatching: Arc<Mutex<bool>>,
    dispatching_condvar: Arc<Condvar>,

    // 顶层状态（用于安全结构检查，简化版不做此检查）
    #[allow(dead_code)]
    top_level_states: Vec<StateID>,
}

impl HsmImpl {
    /// 创建新的 HSM 实现
    pub fn new(initial_state: StateID) -> Self {
        HsmImpl {
            dispatcher: None,
            events_handler_id: INVALID_HSM_DISPATCHER_HANDLER_ID,
            enqueued_events_handler_id: INVALID_HSM_DISPATCHER_HANDLER_ID,
            timer_handler_id: INVALID_HSM_DISPATCHER_HANDLER_ID,
            stop_dispatching: false,
            failed_transition_callback: None,
            initial_state,
            active_states: Vec::new(),
            transitions_by_event: HashMap::new(),
            registered_states: HashMap::new(),
            final_states: HashMap::new(),
            substates: HashMap::new(),
            substate_entry_points: HashMap::new(),
            pending_events: VecDeque::new(),
            timers: HashMap::new(),
            history_states: HashMap::new(),
            history_data: HashMap::new(),
            registered_actions: HashMap::new(),
            is_dispatching: Arc::new(Mutex::new(false)),
            dispatching_condvar: Arc::new(Condvar::new()),
            top_level_states: Vec::new(),
        }
    }

    // ========================================================================
    // 公共 API
    // ========================================================================

    /// 设置初始状态
    pub fn set_initial_state(&mut self, initial_state: StateID) {
        if self.dispatcher.is_none() {
            self.initial_state = initial_state;
        }
    }

    /// 初始化 HSM，注册到分发器
    pub fn initialize(
        &mut self,
        dispatcher: Weak<StdEventDispatcher>,
    ) -> bool {
        if self.dispatcher.is_some() {
            return false; // 已初始化
        }

        let dispatcher_ptr = match dispatcher.upgrade() {
            Some(d) => d,
            None => return false,
        };

        if !dispatcher_ptr.start() {
            return false;
        }

        // 注册事件处理器
        let (events_id, enqueued_id, timer_id) =
            self.create_handlers(&dispatcher_ptr);

        if events_id == INVALID_HSM_DISPATCHER_HANDLER_ID
            || timer_id == INVALID_HSM_DISPATCHER_HANDLER_ID
        {
            dispatcher_ptr.unregister_event_handler(events_id);
            dispatcher_ptr.unregister_enqueued_event_handler(enqueued_id);
            dispatcher_ptr.unregister_timer_handler(timer_id);
            return false;
        }

        self.events_handler_id = events_id;
        self.enqueued_events_handler_id = enqueued_id;
        self.timer_handler_id = timer_id;

        self.dispatcher = Some(dispatcher);
        self.handle_startup();
        true
    }

    /// 获取分发器
    pub fn dispatcher(&self) -> Option<&Weak<StdEventDispatcher>> {
        self.dispatcher.as_ref()
    }

    /// 检查是否已初始化
    pub fn is_initialized(&self) -> bool {
        self.dispatcher.is_some()
    }

    /// 释放资源
    pub fn release(&mut self) {
        self.stop_dispatching = true;

        if let Some(ref weak_dispatcher) = self.dispatcher {
            if let Some(dispatcher) = weak_dispatcher.upgrade() {
                dispatcher.unregister_event_handler(self.events_handler_id);
                dispatcher.unregister_enqueued_event_handler(
                    self.enqueued_events_handler_id,
                );
                dispatcher.unregister_timer_handler(self.timer_handler_id);
            }
        }

        self.dispatcher = None;
        self.events_handler_id = INVALID_HSM_DISPATCHER_HANDLER_ID;

        // 等待当前分发完成
        let mut is_disp = self.is_dispatching.lock().unwrap();
        while *is_disp {
            is_disp = self.dispatching_condvar.wait(is_disp).unwrap();
        }
    }

    // ========================================================================
    // 注册 API
    // ========================================================================

    /// 注册转移失败回调
    pub fn register_failed_transition_callback(
        &mut self,
        callback: TransitionFailedCallback,
    ) {
        self.failed_transition_callback = Some(callback);
    }

    /// 注册状态及其回调
    pub fn register_state(
        &mut self,
        state: StateID,
        on_state_changed: Option<StateChangedCallback>,
        on_entering: Option<StateEnterCallback>,
        on_exiting: Option<StateExitCallback>,
    ) {
        self.registered_states.insert(
            state,
            StateCallbacks::new(on_state_changed, on_entering, on_exiting),
        );
    }

    /// 注册最终状态
    pub fn register_final_state(
        &mut self,
        state: StateID,
        event: EventID,
        on_state_changed: Option<StateChangedCallback>,
        on_entering: Option<StateEnterCallback>,
        on_exiting: Option<StateExitCallback>,
    ) {
        self.final_states.insert(state, event);
        self.register_state(state, on_state_changed, on_entering, on_exiting);
    }

    /// 注册历史状态
    pub fn register_history(
        &mut self,
        parent: StateID,
        history_state: StateID,
        history_type: HistoryType,
        default_target: StateID,
        transition_callback: Option<TransitionCallback>,
    ) {
        self.history_states
            .entry(parent)
            .or_insert_with(Vec::new)
            .push(history_state);
        self.history_data.insert(
            history_state,
            HistoryInfo::new(history_type, default_target, transition_callback),
        );
    }

    /// 注册子状态
    pub fn register_substate(&mut self, parent: StateID, substate: StateID) -> bool {
        self.register_substate_internal(parent, substate, false, INVALID_HSM_EVENT_ID, None, true)
    }

    /// 注册子状态入口点
    pub fn register_substate_entry_point(
        &mut self,
        parent: StateID,
        substate: StateID,
        on_event: EventID,
        condition_callback: Option<TransitionConditionCallback>,
        expected_condition_value: bool,
    ) -> bool {
        self.register_substate_internal(
            parent,
            substate,
            true,
            on_event,
            condition_callback,
            expected_condition_value,
        )
    }

    /// 内部子状态注册
    fn register_substate_internal(
        &mut self,
        parent: StateID,
        substate: StateID,
        is_entry_point: bool,
        event_condition: EventID,
        condition_callback: Option<TransitionConditionCallback>,
        expected_condition_value: bool,
    ) -> bool {
        if parent == substate {
            return false;
        }

        if is_entry_point {
            self.substate_entry_points
                .entry(parent)
                .or_insert_with(Vec::new)
                .push(StateEntryPoint {
                    state: substate,
                    on_event: event_condition,
                    check_condition: condition_callback,
                    expected_condition_value,
                });
        }

        self.substates
            .entry(parent)
            .or_insert_with(Vec::new)
            .push(substate);

        true
    }

    /// 注册定时器
    pub fn register_timer(&mut self, timer_id: TimerID, event: EventID) {
        self.timers.insert(timer_id, event);
    }

    /// 注册状态动作
    pub fn register_state_action(
        &mut self,
        state: StateID,
        action_trigger: StateActionTrigger,
        action: StateAction,
        args: &[Variant],
    ) -> bool {
        let args_valid = match action {
            StateAction::StartTimer => {
                args.len() == 3
                    && args[0].is_numeric()
                    && args[1].is_numeric()
                    && args[2].is_bool()
            }
            StateAction::RestartTimer | StateAction::StopTimer => {
                args.len() == 1 && args[0].is_numeric()
            }
            StateAction::Transition => !args.is_empty() && args[0].is_numeric(),
        };

        if !args_valid {
            return false;
        }

        self.registered_actions
            .entry((state, action_trigger))
            .or_insert_with(Vec::new)
            .push(StateActionInfo {
                action,
                action_args: args.to_vec(),
            });

        true
    }

    /// 注册转移
    pub fn register_transition(
        &mut self,
        from_state: StateID,
        to_state: StateID,
        on_event: EventID,
        transition_callback: Option<TransitionCallback>,
        condition_callback: Option<TransitionConditionCallback>,
        expected_condition_value: bool,
    ) {
        self.transitions_by_event
            .entry((from_state, on_event))
            .or_insert_with(Vec::new)
            .push(TransitionInfo::new(
                from_state,
                to_state,
                TransitionType::ExternalTransition,
                transition_callback,
                condition_callback,
                expected_condition_value,
            ));
    }

    /// 注册自转移
    pub fn register_self_transition(
        &mut self,
        state: StateID,
        on_event: EventID,
        trans_type: TransitionType,
        transition_callback: Option<TransitionCallback>,
        condition_callback: Option<TransitionConditionCallback>,
        expected_condition_value: bool,
    ) {
        self.transitions_by_event
            .entry((state, on_event))
            .or_insert_with(Vec::new)
            .push(TransitionInfo::new(
                state,
                state,
                trans_type,
                transition_callback,
                condition_callback,
                expected_condition_value,
            ));
    }

    // ========================================================================
    // 查询 API
    // ========================================================================

    /// 获取最后活动状态
    pub fn get_last_active_state(&self) -> StateID {
        self.active_states.last().copied().unwrap_or(INVALID_HSM_STATE_ID)
    }

    /// 获取活动状态列表
    pub fn get_active_states(&self) -> &Vec<StateID> {
        &self.active_states
    }

    /// 检查状态是否活动
    pub fn is_state_active(&self, state: StateID) -> bool {
        self.active_states.contains(&state)
    }

    // ========================================================================
    // 转移 API
    // ========================================================================

    /// 带参数数组的转移（异步）
    pub fn transition_with_args_array(&mut self, event: EventID, args: Vec<Variant>) {
        self.transition_ex_with_args_array(event, false, false, 0, args);
    }

    /// 带参数数组的扩展转移
    pub fn transition_ex_with_args_array(
        &mut self,
        event: EventID,
        clear_queue: bool,
        _sync: bool,
        _timeout_ms: i32,
        args: Vec<Variant>,
    ) -> bool {
        let dispatcher_ptr = match self.dispatcher.as_ref().and_then(|w| w.upgrade()) {
            Some(d) => d,
            None => return false,
        };

        let event_info = PendingEventInfo::new(event, args);

        {
            if clear_queue {
                self.pending_events.clear();
            }
            self.pending_events.push_back(event_info);
        }

        // 发射事件到分发器
        dispatcher_ptr.emit_event(self.events_handler_id);

        // 对于异步转移始终返回 true
        true
    }

    /// 中断安全的转移
    pub fn transition_interrupt_safe(&mut self, event: EventID) -> bool {
        let dispatcher_ptr = match self.dispatcher.as_ref().and_then(|w| w.upgrade()) {
            Some(d) => d,
            None => return false,
        };

        dispatcher_ptr.enqueue_event(self.enqueued_events_handler_id, event)
    }

    /// 检查转移是否可能
    pub fn is_transition_possible(
        &self,
        event: EventID,
        args: &[Variant],
    ) -> bool {
        for &state in &self.active_states {
            if self.check_transition_possibility(state, event, args) {
                return true;
            }
        }
        false
    }

    // ========================================================================
    // 定时器 API
    // ========================================================================

    /// 启动定时器
    pub fn start_timer(
        &self,
        timer_id: TimerID,
        interval_ms: u32,
        is_single_shot: bool,
    ) {
        if let Some(dispatcher) = self.dispatcher.as_ref().and_then(|w| w.upgrade()) {
            dispatcher.start_timer(
                self.timer_handler_id,
                timer_id,
                interval_ms,
                is_single_shot,
            );
        }
    }

    /// 重启定时器
    pub fn restart_timer(&self, timer_id: TimerID) {
        if let Some(dispatcher) = self.dispatcher.as_ref().and_then(|w| w.upgrade()) {
            dispatcher.restart_timer(timer_id);
        }
    }

    /// 停止定时器
    pub fn stop_timer(&self, timer_id: TimerID) {
        if let Some(dispatcher) = self.dispatcher.as_ref().and_then(|w| w.upgrade()) {
            dispatcher.stop_timer(timer_id);
        }
    }

    /// 检查定时器是否运行
    pub fn is_timer_running(&self, timer_id: TimerID) -> bool {
        if let Some(dispatcher) = self.dispatcher.as_ref().and_then(|w| w.upgrade()) {
            dispatcher.is_timer_running(timer_id)
        } else {
            false
        }
    }

    // ========================================================================
    // 调试 API
    // ========================================================================

    /// 启用 HSM 调试（占位实现）
    pub fn enable_hsm_debugging(&self) -> bool {
        true
    }

    /// 禁用 HSM 调试（占位实现）
    pub fn disable_hsm_debugging(&self) {
        // 占位
    }

    // ========================================================================
    // 处理器创建
    // ========================================================================

    /// 创建事件、定时器、队列事件处理器并注册到分发器
    fn create_handlers(
        &mut self,
        dispatcher: &Arc<StdEventDispatcher>,
    ) -> (HandlerID, HandlerID, HandlerID) {
        // 此处使用裸指针获取分发器的引用，用于闭包捕获
        // 由于 dispatcher 是 Arc，我们需要用 Weak 引用避免循环引用

        // 简化实现：使用 self 的字段存储 handler IDs
        // 关闭包捕获 dispatcher 的 Weak 引用和 is_dispatching 的 Arc

        // 注册事件处理器
        let events_id = {
            let _is_disp = Arc::clone(&self.is_dispatching);
            let _disp = Arc::clone(dispatcher);
            dispatcher.register_event_handler(Box::new(move || {
                // 此闭包在分发器线程上调用
                // HSM 逻辑通过某个回调机制触发
                // 由于架构限制，实际处理在 dispatch_events 中完成
                // 这里返回 true 表示处理器有效
                true
            }))
        };

        // 注册定时器处理器
        let timer_id = dispatcher.register_timer_handler(Box::new(move |_timer_id| {
            // 定时器事件，通过回调触发
            true
        }));

        // 注册队列事件处理器
        let enqueued_id =
            dispatcher.register_enqueued_event_handler(Box::new(move |_event_id| {
                // 队列事件处理
                true
            }));

        (events_id, enqueued_id, timer_id)
    }

    // ========================================================================
    // 启动处理
    // ========================================================================

    /// 处理启动：进入初始状态并处理自动初始转移
    fn handle_startup(&mut self) {
        let dispatcher_ptr = match self.dispatcher.as_ref().and_then(|w| w.upgrade()) {
            Some(d) => d,
            None => return,
        };

        // 进入初始状态
        self.on_state_entering(self.initial_state, &[]);
        self.active_states.push(self.initial_state);
        self.on_state_changed(self.initial_state, &[]);

        // 检查并处理入口点
        let mut entry_points = Vec::new();
        if self.get_entry_points(
            self.initial_state,
            INVALID_HSM_EVENT_ID,
            &[],
            &mut entry_points,
        ) && !entry_points.is_empty()
        {
            let mut entry_event = PendingEventInfo::default();
            entry_event.transition_type = TransitionBehavior::Entrypoint;
            entry_event.id = INVALID_HSM_EVENT_ID;
            self.pending_events.push_front(entry_event);
        }

        if !self.pending_events.is_empty() {
            dispatcher_ptr.emit_event(self.events_handler_id);
        }
    }

    // ========================================================================
    // 核心分发和转移逻辑
    // ========================================================================

    /// 分发事件（由分发器线程调用）
    pub fn dispatch_events(&mut self) {
        let dispatcher_ptr = match self.dispatcher.as_ref().and_then(|w| w.upgrade()) {
            Some(d) => d,
            None => return,
        };

        let mut is_disp = self.is_dispatching.lock().unwrap();
        if *is_disp {
            return;
        }
        *is_disp = true;
        drop(is_disp);

        if self.stop_dispatching {
            let mut is_disp = self.is_dispatching.lock().unwrap();
            *is_disp = false;
            self.dispatching_condvar.notify_all();
            return;
        }

        if !self.pending_events.is_empty() {
            let pending_event = self.pending_events.pop_front().unwrap();
            let _transition_status = self.do_transition(&pending_event);

            // 如果还有待处理事件，继续发射
            if !self.stop_dispatching && !self.pending_events.is_empty() {
                dispatcher_ptr.emit_event(self.events_handler_id);
            }
        }

        let mut is_disp = self.is_dispatching.lock().unwrap();
        *is_disp = false;
        self.dispatching_condvar.notify_all();
    }

    /// 分发定时器事件
    pub fn dispatch_timer_event(&mut self, timer_id: TimerID) {
        if let Some(&event_id) = self.timers.get(&timer_id) {
            self.transition_simple(event_id);
        }
    }

    /// 简单转移（无参数）
    fn transition_simple(&mut self, event: EventID) {
        self.transition_ex_with_args_array(event, false, false, 0, Vec::new());
    }

    // ========================================================================
    // 状态回调
    // ========================================================================

    /// 状态退出回调
    fn on_state_exiting(&mut self, state: StateID) -> bool {
        if let Some(callbacks) = self.registered_states.get(&state) {
            if let Some(ref exiting) = callbacks.on_exiting {
                if !exiting() {
                    return false;
                }
            }
        }

        // 执行状态退出动作
        self.execute_state_action(state, StateActionTrigger::OnStateExit);
        true
    }

    /// 状态进入回调
    fn on_state_entering(&mut self, state: StateID, args: &[Variant]) -> bool {
        if self.is_state_active(state) {
            return true; // 避免重复进入
        }

        if let Some(callbacks) = self.registered_states.get(&state) {
            if let Some(ref entering) = callbacks.on_entering {
                if !entering(args) {
                    return false;
                }
            }
        }

        // 执行状态进入动作
        self.execute_state_action(state, StateActionTrigger::OnStateEntry);
        true
    }

    /// 状态变更回调
    fn on_state_changed(&mut self, state: StateID, args: &[Variant]) {
        if let Some(callbacks) = self.registered_states.get(&state) {
            if let Some(ref changed) = callbacks.on_state_changed {
                changed(args);
            }
        }
    }

    // ========================================================================
    // 状态动作执行
    // ========================================================================

    /// 执行状态动作
    fn execute_state_action(
        &mut self,
        state: StateID,
        action_trigger: StateActionTrigger,
    ) {
        let dispatcher_ptr = match self.dispatcher.as_ref().and_then(|w| w.upgrade()) {
            Some(d) => d,
            None => return,
        };

        let actions = match self.registered_actions.get(&(state, action_trigger)) {
            Some(a) => a.clone(),
            None => return,
        };

        for action_info in &actions {
            match action_info.action {
                StateAction::StartTimer => {
                    if action_info.action_args.len() >= 3 {
                        let timer_id = action_info.action_args[0].to_i64() as TimerID;
                        let interval = action_info.action_args[1].to_i64() as u32;
                        let single = action_info.action_args[2].to_bool();
                        dispatcher_ptr.start_timer(
                            self.timer_handler_id,
                            timer_id,
                            interval,
                            single,
                        );
                    }
                }
                StateAction::StopTimer => {
                    if !action_info.action_args.is_empty() {
                        let timer_id =
                            action_info.action_args[0].to_i64() as TimerID;
                        dispatcher_ptr.stop_timer(timer_id);
                    }
                }
                StateAction::RestartTimer => {
                    if !action_info.action_args.is_empty() {
                        let timer_id =
                            action_info.action_args[0].to_i64() as TimerID;
                        dispatcher_ptr.restart_timer(timer_id);
                    }
                }
                StateAction::Transition => {
                    if !action_info.action_args.is_empty() {
                        let event_id =
                            action_info.action_args[0].to_i64() as EventID;
                        let transition_args: Vec<Variant> = if action_info.action_args.len() > 1 {
                            action_info.action_args[1..].to_vec()
                        } else {
                            Vec::new()
                        };
                        self.transition_with_args_array(event_id, transition_args);
                    }
                }
            }
        }
    }

    // ========================================================================
    // 父状态和子状态关系
    // ========================================================================

    /// 获取父状态
    fn get_parent_state(&self, child: StateID) -> Option<StateID> {
        for (parent, children) in &self.substates {
            if children.contains(&child) {
                return Some(*parent);
            }
        }
        None
    }

    /// 检查是否是另一个状态的子状态
    fn is_substate_of(&self, parent: StateID, child: StateID) -> bool {
        if parent == child {
            return false;
        }

        let mut cur_state = child;
        loop {
            let mut found = false;
            if let Some(parent_state) = self.get_parent_state(cur_state) {
                if parent_state == parent {
                    return true;
                }
                // 检查兄弟节点
                if let Some(siblings) = self.substates.get(&parent_state) {
                    if siblings.contains(&parent) {
                        return true;
                    }
                }
                cur_state = parent_state;
                found = true;
            }
            if !found {
                break;
            }
        }

        false
    }

    /// 检查是否是最终状态
    fn is_final_state(&self, state: StateID) -> bool {
        self.final_states.contains_key(&state)
    }

    /// 检查是否有活动的子状态
    fn has_active_children(&self, parent: StateID, include_final: bool) -> bool {
        for &active_state in &self.active_states {
            if parent != active_state
                && (include_final || !self.is_final_state(active_state))
                && self.is_substate_of(parent, active_state)
            {
                return true;
            }
        }
        false
    }

    /// 获取历史状态的父状态
    fn get_history_parent(&self, history_state: StateID) -> Option<StateID> {
        for (parent, children) in &self.history_states {
            if children.contains(&history_state) {
                return Some(*parent);
            }
        }
        None
    }

    /// 更新历史记录
    fn update_history(
        &mut self,
        top_level_state: StateID,
        exited_states: &[StateID],
    ) {
        let mut updated_history: Vec<*const Vec<StateID>> = Vec::new();

        for &active_state in exited_states {
            let mut cur_state = active_state;

            while let Some(parent_state) = self.get_parent_state(cur_state) {
                // 检查父状态是否有历史状态
                if let Some(history_children) = self.history_states.get(&parent_state) {
                    for &history_state in history_children {
                        if let Some(history_info) =
                            self.history_data.get_mut(&history_state)
                        {
                            // 检查是否是此历史状态的首次更新
                            let ptr =
                                &history_info.previous_active_states as *const Vec<StateID>;
                            if !updated_history.contains(&ptr) {
                                history_info.previous_active_states.clear();
                                updated_history.push(ptr);
                            }

                            match history_info.history_type {
                                HistoryType::Shallow => {
                                    if !history_info.previous_active_states.contains(&cur_state)
                                    {
                                        history_info
                                            .previous_active_states
                                            .push(cur_state);
                                    }
                                }
                                HistoryType::Deep => {
                                    if !history_info
                                        .previous_active_states
                                        .contains(&active_state)
                                    {
                                        history_info
                                            .previous_active_states
                                            .push(active_state);
                                    }
                                }
                            }
                        }
                    }
                }

                if top_level_state != parent_state {
                    cur_state = parent_state;
                } else {
                    break;
                }
            }
        }
    }

    // ========================================================================
    // 转移查找
    // ========================================================================

    /// 检查转移可能性
    fn check_transition_possibility(
        &self,
        from_state: StateID,
        event: EventID,
        args: &[Variant],
    ) -> bool {
        let mut transitions = Vec::new();
        self.find_transition_target(from_state, event, args, true, &mut transitions)
    }

    /// 查找转移目标
    fn find_transition_target(
        &self,
        from_state: StateID,
        event: EventID,
        transition_args: &[Variant],
        search_parents: bool,
        out_transitions: &mut Vec<TransitionInfo>,
    ) -> bool {
        let mut cur_state = from_state;

        loop {
            let transitions = self
                .transitions_by_event
                .get(&(cur_state, event));

            let mut found = false;

            if let Some(trans_list) = transitions {
                for trans_info in trans_list {
                    // 检查条件
                    let condition_met = match &trans_info.check_condition {
                        Some(cond) => cond(transition_args) == trans_info.expected_condition_value,
                        None => true,
                    };

                    if !condition_met {
                        continue;
                    }

                    let mut parent_states =
                        vec![trans_info.destination_state];
                    loop {
                        if parent_states.is_empty() {
                            break;
                        }
                        let current_parent = parent_states.remove(0);

                        if self.has_substates(current_parent) {
                            if self.has_entry_point(current_parent) {
                                let mut entry_points = Vec::new();
                                if self.get_entry_points(
                                    current_parent,
                                    event,
                                    transition_args,
                                    &mut entry_points,
                                ) {
                                    parent_states.extend(entry_points);
                                } else {
                                    break; // 无匹配入口点
                                }
                            } else {
                                break; // 有子状态但无入口点
                            }
                        } else {
                            out_transitions.push(trans_info.clone());
                            found = true;
                        }
                    }
                }
            }

            if found || !search_parents {
                break;
            }

            // 向上查找父状态
            match self.get_parent_state(cur_state) {
                Some(parent) => cur_state = parent,
                None => break,
            }
        }

        !out_transitions.is_empty()
    }

    // ========================================================================
    // 核心转移执行
    // ========================================================================

    /// 执行转移
    fn do_transition(&mut self, event: &PendingEventInfo) -> HsmEventStatus {
        let active_states_snapshot = self.active_states.clone();
        let mut accepted_states: Vec<StateID> = Vec::new();
        let mut result = HsmEventStatus::DoneFailed;

        for &state in active_states_snapshot.iter().rev() {
            // 并行转移情况下，某些状态可能在 handle_single_transition 之后变为不活动
            if !self.is_state_active(state) {
                continue;
            }

            // 如果子状态已处理，跳过父状态
            let child_processed = accepted_states
                .iter()
                .any(|&accepted| self.is_substate_of(state, accepted));

            if child_processed {
                continue;
            }

            let single_result = self.handle_single_transition(state, event);

            match single_result {
                HsmEventStatus::Pending | HsmEventStatus::DoneOk => {
                    if result != HsmEventStatus::Pending {
                        result = single_result;
                    }
                    accepted_states.push(state);
                }
                _ => {}
            }

            // 如果 HSM 已释放，停止处理
            if self.dispatcher.as_ref().and_then(|w| w.upgrade()).is_none() {
                result = HsmEventStatus::DoneFailed;
                break;
            }
        }

        // 转移失败回调
        if let Some(ref callback) = self.failed_transition_callback {
            if result == HsmEventStatus::DoneFailed
                || result == HsmEventStatus::Canceled
            {
                callback(&active_states_snapshot, event.id, event.get_args());
            }
        }

        result
    }

    /// 处理单个转移
    fn handle_single_transition(
        &mut self,
        from_state: StateID,
        event: &PendingEventInfo,
    ) -> HsmEventStatus {
        let mut matching_transitions = Vec::new();

        // 确定目标状态
        let is_correct = self.determine_target_state(
            event,
            from_state,
            &mut matching_transitions,
        );

        if !is_correct {
            return HsmEventStatus::DoneFailed;
        }

        // 执行自转移
        let had_self = self.execute_self_transitions(event, &matching_transitions);

        // 执行退出转移
        let mut exited_states = Vec::new();
        let is_exit_allowed =
            self.execute_exit_transition(event, &matching_transitions, &mut exited_states);

        if !is_exit_allowed {
            return HsmEventStatus::Canceled;
        }

        let mut result = if had_self {
            HsmEventStatus::DoneOk
        } else {
            HsmEventStatus::DoneFailed
        };

        // 处理外部转移
        for trans_info in &matching_transitions {
            if trans_info.from_state != trans_info.destination_state
                || trans_info.transition_type == TransitionType::ExternalTransition
            {
                result = self.process_external_transition(
                    event,
                    from_state,
                    trans_info,
                    &exited_states,
                );
            }
        }

        if result == HsmEventStatus::DoneFailed {
            // 事件被忽略
        }

        result
    }

    /// 确定目标状态
    fn determine_target_state(
        &self,
        event: &PendingEventInfo,
        from_state: StateID,
        out_transitions: &mut Vec<TransitionInfo>,
    ) -> bool {
        match event.transition_type {
            TransitionBehavior::Regular => {
                self.find_transition_target(
                    from_state,
                    event.id,
                    event.get_args(),
                    false,
                    out_transitions,
                )
            }
            TransitionBehavior::Entrypoint => {
                // 检查 from_state 是否已有活动子状态
                for &active in self.active_states.iter().rev() {
                    if from_state != active {
                        if let Some(parent) = self.get_parent_state(active) {
                            if parent == from_state {
                                return false; // 不必为已活动状态处理入口转移
                            }
                        }
                    }
                }

                let mut entry_states = Vec::new();
                if self.get_entry_points(
                    from_state,
                    event.id,
                    event.get_args(),
                    &mut entry_states,
                ) {
                    for entry_state in entry_states {
                        out_transitions.push(TransitionInfo::new(
                            from_state,
                            entry_state,
                            TransitionType::ExternalTransition,
                            None,
                            None,
                            true,
                        ));
                    }
                    true
                } else {
                    false
                }
            }
            TransitionBehavior::Forced => {
                if let Some(ref forced) = event.forced_transitions_info {
                    out_transitions.extend(forced.iter().cloned());
                    true
                } else {
                    false
                }
            }
        }
    }

    /// 执行自转移
    fn execute_self_transitions(
        &self,
        event: &PendingEventInfo,
        matching_transitions: &[TransitionInfo],
    ) -> bool {
        let mut had_self = false;

        for trans_info in matching_transitions {
            if trans_info.from_state == trans_info.destination_state
                && trans_info.transition_type == TransitionType::InternalTransition
            {
                if let Some(ref on_trans) = trans_info.on_transition {
                    on_trans(event.get_args());
                }
                had_self = true;
            }
        }

        had_self
    }

    /// 执行退出转移
    fn execute_exit_transition(
        &mut self,
        event: &PendingEventInfo,
        matching_transitions: &[TransitionInfo],
        out_exited_states: &mut Vec<StateID>,
    ) -> bool {
        for trans_info in matching_transitions {
            let is_external = trans_info.from_state != trans_info.destination_state
                || trans_info.transition_type == TransitionType::ExternalTransition;

            if !is_external {
                continue;
            }

            if event.transition_type != TransitionBehavior::Regular {
                continue;
            }

            // 外部转移：退出所有活动的子状态
            let active_states_snapshot: Vec<StateID> = self.active_states.iter().rev().copied().collect();
            for &active_state in active_states_snapshot.iter() {
                if trans_info.from_state == active_state
                    || self.is_substate_of(trans_info.from_state, active_state)
                {
                    if !self.on_state_exiting(active_state) {
                        // 回滚：重新进入已退出的状态
                        for &state in out_exited_states.iter() {
                            self.active_states.retain(|&s| s != state);
                            self.on_state_entering(state, &[]);
                            self.active_states.push(state);
                            self.on_state_changed(state, &[]);
                        }
                        return false;
                    }
                    out_exited_states.push(active_state);
                }
            }

            // 存储历史信息
            self.update_history(trans_info.from_state, out_exited_states);

            // 从活动状态列表中移除
            for &state in out_exited_states.iter() {
                self.active_states.retain(|&s| s != state);
            }
        }

        true
    }

    /// 处理外部转移
    fn process_external_transition(
        &mut self,
        event: &PendingEventInfo,
        from_state: StateID,
        cur_transition: &TransitionInfo,
        exited_states: &[StateID],
    ) -> HsmEventStatus {
        let mut result = HsmEventStatus::DoneFailed;

        // 执行转移回调
        if let Some(ref on_trans) = cur_transition.on_transition {
            on_trans(event.get_args());
        }

        // 进入目标状态
        if self.on_state_entering(cur_transition.destination_state, event.get_args()) {
            self.replace_active_state(from_state, cur_transition.destination_state);
            self.on_state_changed(cur_transition.destination_state, event.get_args());

            // 检查是否是最终状态
            if self.process_final_state_transition(event, cur_transition.destination_state) {
                return HsmEventStatus::DoneOk;
            }

            // 检查是否转移到了历史状态
            if self.process_history_transition(event, cur_transition.destination_state) {
                return HsmEventStatus::Pending;
            }

            // 检查新状态是否有子状态并初始化入口转移
            if !event.ignore_entry_points {
                let mut entry_points = Vec::new();
                if self.get_entry_points(
                    cur_transition.destination_state,
                    event.id,
                    event.get_args(),
                    &mut entry_points,
                ) {
                    let mut entry_event = event.clone();
                    entry_event.transition_type = TransitionBehavior::Entrypoint;
                    self.pending_events.push_front(entry_event);
                    result = HsmEventStatus::Pending;
                } else {
                    result = HsmEventStatus::DoneOk;
                }
            } else {
                result = HsmEventStatus::Pending;
            }
        } else {
            // 进入被拒绝，回滚退出
            for &cur_state in exited_states {
                self.on_state_entering(cur_state, &[]);
                self.add_active_state(cur_state);
                self.on_state_changed(cur_state, &[]);
            }
        }

        result
    }

    // ========================================================================
    // 历史状态处理
    // ========================================================================

    /// 处理历史状态转移
    fn process_history_transition(
        &mut self,
        event: &PendingEventInfo,
        destination_state: StateID,
    ) -> bool {
        let history_data_clone = match self.history_data.get(&destination_state) {
            Some(data) => {
                if data.previous_active_states.is_empty() && data.default_target == INVALID_HSM_STATE_ID {
                    // 空历史状态且无默认目标，不处理
                    return true;
                }
                (data.previous_active_states.clone(), data.default_target, data.default_target_transition_callback.clone(), data.history_type)
            }
            None => return false,
        };

        let (previous_states, default_target, default_callback, _history_type) = history_data_clone;

        if !previous_states.is_empty() {
            self.transition_to_previous_active_states(
                previous_states.clone(),
                event,
                destination_state,
            );
        } else {
            self.transition_to_default_history_state(
                default_target,
                default_callback,
                event,
                destination_state,
            );
        }

        // 清除历史
        if let Some(data) = self.history_data.get_mut(&destination_state) {
            data.previous_active_states.clear();
        }

        true
    }

    /// 转移到之前活动的状态
    fn transition_to_previous_active_states(
        &mut self,
        previous_active_states: Vec<StateID>,
        event: &PendingEventInfo,
        destination_state: StateID,
    ) {
        let mut prev_child_state = INVALID_HSM_STATE_ID;
        let mut history_event = event.clone();
        history_event.transition_type = TransitionBehavior::Forced;
        history_event.forced_transitions_info = Some(Vec::new());

        for &prev_state in &previous_active_states {
            if prev_child_state != INVALID_HSM_STATE_ID
                && self.is_substate_of(prev_state, prev_child_state)
            {
                if !history_event
                    .forced_transitions_info
                    .as_ref()
                    .unwrap()
                    .is_empty()
                {
                    self.pending_events.push_front(history_event.clone());
                }
                history_event.forced_transitions_info = Some(Vec::new());
                history_event.ignore_entry_points = true;
            } else {
                history_event.ignore_entry_points = false;
            }

            prev_child_state = prev_state;
            history_event
                .forced_transitions_info
                .as_mut()
                .unwrap()
                .push(TransitionInfo::new(
                    destination_state,
                    prev_state,
                    TransitionType::ExternalTransition,
                    None,
                    None,
                    true,
                ));
        }

        self.pending_events.push_front(history_event.clone());

        // 转移到历史状态的父状态
        if let Some(history_parent) = self.get_history_parent(destination_state) {
            let mut parent_event = event.clone();
            parent_event.transition_type = TransitionBehavior::Forced;
            parent_event.forced_transitions_info = Some(vec![TransitionInfo::new(
                destination_state,
                history_parent,
                TransitionType::ExternalTransition,
                None,
                None,
                true,
            )]);
            parent_event.ignore_entry_points = true;
            self.pending_events.push_front(parent_event);
        }
    }

    /// 转移到默认历史状态
    fn transition_to_default_history_state(
        &mut self,
        default_target: StateID,
        default_callback: Option<TransitionCallback>,
        event: &PendingEventInfo,
        destination_state: StateID,
    ) {
        let mut history_targets: Vec<(StateID, Option<TransitionCallback>)> = Vec::new();

        if let Some(history_parent) = self.get_history_parent(destination_state) {
            if default_target == INVALID_HSM_STATE_ID {
                // 无默认目标，转移到父状态的入口点
                history_targets.push((history_parent, None));
            } else {
                history_targets.push((default_target, default_callback.clone()));
                history_targets.push((history_parent, None));
            }
        }

        for (target_state, cb) in history_targets {
            let mut def_event = event.clone();
            def_event.transition_type = TransitionBehavior::Forced;

            if default_target != INVALID_HSM_STATE_ID && target_state != default_target {
                def_event.ignore_entry_points = true;
            }

            def_event.forced_transitions_info = Some(vec![TransitionInfo::new(
                destination_state,
                target_state,
                TransitionType::ExternalTransition,
                cb,
                None,
                true,
            )]);

            self.pending_events.push_front(def_event);
        }
    }

    // ========================================================================
    // 最终状态处理
    // ========================================================================

    /// 处理最终状态转移
    fn process_final_state_transition(
        &mut self,
        event: &PendingEventInfo,
        destination_state: StateID,
    ) -> bool {
        let final_event_id = match self.final_states.get(&destination_state) {
            Some(&event_id) => event_id,
            None => return false,
        };

        if let Some(parent_state) = self.get_parent_state(destination_state) {
            // 仅当此父状态下没有其他活动兄弟时才生成最终状态事件
            if !self.has_active_children(parent_state, false) {
                let mut final_event = PendingEventInfo::default();
                final_event.transition_type = TransitionBehavior::Regular;
                final_event.args = event.args.clone();

                if final_event_id != INVALID_HSM_EVENT_ID {
                    final_event.id = final_event_id;
                } else {
                    final_event.id = event.id;
                }

                self.pending_events.push_front(final_event);
            }
        }

        true
    }

    // ========================================================================
    // 入口点
    // ========================================================================

    /// 检查是否有入口点
    fn has_entry_point(&self, state: StateID) -> bool {
        self.substate_entry_points.contains_key(&state)
    }

    /// 获取入口点
    fn get_entry_points(
        &self,
        state: StateID,
        on_event: EventID,
        transition_args: &[Variant],
        out_entry_points: &mut Vec<StateID>,
    ) -> bool {
        let entry_points = match self.substate_entry_points.get(&state) {
            Some(eps) => eps,
            None => return false,
        };

        out_entry_points.clear();

        for ep in entry_points {
            let event_matches = ep.on_event == INVALID_HSM_EVENT_ID || on_event == ep.on_event;
            let condition_met = match &ep.check_condition {
                Some(cond) => cond(transition_args) == ep.expected_condition_value,
                None => true,
            };

            if event_matches && condition_met {
                out_entry_points.push(ep.state);
            }
        }

        !out_entry_points.is_empty()
    }

    // ========================================================================
    // 活动状态管理
    // ========================================================================

    /// 检查是否有子状态
    fn has_substates(&self, parent: StateID) -> bool {
        self.substates.contains_key(&parent)
    }

    /// 替换活动状态
    fn replace_active_state(&mut self, old_state: StateID, new_state: StateID) {
        if !self.is_substate_of(old_state, new_state) {
            self.active_states.retain(|&s| s != old_state);
        }
        self.add_active_state(new_state);
    }

    /// 添加活动状态（如果尚未活动）
    fn add_active_state(&mut self, new_state: StateID) -> bool {
        if !self.is_state_active(new_state) {
            self.active_states.push(new_state);
            true
        } else {
            false
        }
    }
}
