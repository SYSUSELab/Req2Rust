// hsm.rs - 层次状态机公共 API（对应 hsm.hpp/hsm.cpp）
// 提供 HierarchicalStateMachine 的公共接口，封装 HsmImpl

use std::sync::{Arc, Mutex};

use crate::dispatcher::StdEventDispatcher;
use crate::hsm_impl::HsmImpl;
use crate::types::*;
use crate::variant::*;

/// 层次状态机 (HSM)，为事件驱动系统提供层次化状态管理。
pub struct HierarchicalStateMachine {
    inner: Arc<Mutex<HsmImpl>>,
}

impl HierarchicalStateMachine {
    /// 构造函数，设置 HSM 的初始状态
    pub fn new(initial_state: StateID) -> Self {
        HierarchicalStateMachine {
            inner: Arc::new(Mutex::new(HsmImpl::new(initial_state))),
        }
    }

    /// 设置 HSM 的初始状态（仅在 initialize() 之前有效）
    pub fn set_initial_state(&self, initial_state: StateID) {
        self.inner.lock().unwrap().set_initial_state(initial_state);
    }

    /// 初始化 HSM，注册到事件分发器并转移到初始状态
    pub fn initialize(&self, dispatcher: &Arc<StdEventDispatcher>) -> bool {
        let dispatcher_weak = Arc::downgrade(dispatcher);
        dispatcher.start_threads();
        self.inner.lock().unwrap().initialize(dispatcher_weak)
    }

    /// 检查 HSM 是否已初始化
    pub fn is_initialized(&self) -> bool {
        self.inner.lock().unwrap().is_initialized()
    }

    /// 释放分发器实例并释放所有内部分配的资源
    pub fn release(&self) {
        self.inner.lock().unwrap().release();
    }

    /// 注册转移失败回调
    pub fn register_failed_transition_callback(&self, callback: TransitionFailedCallback) {
        self.inner.lock().unwrap().register_failed_transition_callback(callback);
    }

    /// 注册新状态及可选的状态回调
    pub fn register_state(
        &self,
        state: StateID,
        on_state_changed: Option<StateChangedCallback>,
        on_entering: Option<StateEnterCallback>,
        on_exiting: Option<StateExitCallback>,
    ) {
        self.inner.lock().unwrap().register_state(state, on_state_changed, on_entering, on_exiting);
    }

    /// 注册最终状态
    pub fn register_final_state(
        &self,
        state: StateID,
        event: EventID,
        on_state_changed: Option<StateChangedCallback>,
        on_entering: Option<StateEnterCallback>,
        on_exiting: Option<StateExitCallback>,
    ) {
        self.inner.lock().unwrap().register_final_state(state, event, on_state_changed, on_entering, on_exiting);
    }

    /// 注册历史状态
    pub fn register_history(
        &self,
        parent: StateID,
        history_state: StateID,
        history_type: HistoryType,
        default_target: StateID,
        transition_callback: Option<TransitionCallback>,
    ) {
        self.inner.lock().unwrap().register_history(parent, history_state, history_type, default_target, transition_callback);
    }

    /// 注册子状态
    pub fn register_substate(&self, parent: StateID, substate: StateID) -> bool {
        self.inner.lock().unwrap().register_substate(parent, substate)
    }

    /// 注册子状态入口点
    pub fn register_substate_entry_point(
        &self,
        parent: StateID,
        substate: StateID,
        on_event: EventID,
        condition_callback: Option<TransitionConditionCallback>,
        expected_condition_value: bool,
    ) -> bool {
        self.inner.lock().unwrap().register_substate_entry_point(
            parent, substate, on_event, condition_callback, expected_condition_value,
        )
    }

    /// 注册定时器
    pub fn register_timer(&self, timer_id: TimerID, event: EventID) {
        self.inner.lock().unwrap().register_timer(timer_id, event);
    }

    /// 注册状态动作
    pub fn register_state_action(
        &self,
        state: StateID,
        action_trigger: StateActionTrigger,
        action: StateAction,
        args: &[Variant],
    ) -> bool {
        self.inner.lock().unwrap().register_state_action(state, action_trigger, action, args)
    }

    /// 注册从一个状态到另一个状态的转移
    pub fn register_transition(
        &self,
        from_state: StateID,
        to_state: StateID,
        on_event: EventID,
        transition_callback: Option<TransitionCallback>,
        condition_callback: Option<TransitionConditionCallback>,
        expected_condition_value: bool,
    ) {
        self.inner.lock().unwrap().register_transition(
            from_state, to_state, on_event, transition_callback, condition_callback, expected_condition_value,
        );
    }

    /// 注册自转移
    pub fn register_self_transition(
        &self,
        state: StateID,
        on_event: EventID,
        trans_type: TransitionType,
        transition_callback: Option<TransitionCallback>,
        condition_callback: Option<TransitionConditionCallback>,
        expected_condition_value: bool,
    ) {
        self.inner.lock().unwrap().register_self_transition(
            state, on_event, trans_type, transition_callback, condition_callback, expected_condition_value,
        );
    }

    /// 获取最后活动状态
    pub fn get_last_active_state(&self) -> StateID {
        self.inner.lock().unwrap().get_last_active_state()
    }

    /// 获取活动状态列表
    pub fn get_active_states(&self) -> Vec<StateID> {
        self.inner.lock().unwrap().get_active_states().clone()
    }

    /// 检查状态是否活动
    pub fn is_state_active(&self, state: StateID) -> bool {
        self.inner.lock().unwrap().is_state_active(state)
    }

    /// 触发转移（异步）
    pub fn transition(&self, event: EventID, args: Vec<Variant>) {
        self.inner.lock().unwrap().transition_with_args_array(event, args);
    }

    /// 触发转移（扩展版）
    pub fn transition_ex(
        &self, event: EventID, clear_queue: bool, _sync: bool, _timeout_ms: i32, args: Vec<Variant>,
    ) -> bool {
        self.inner.lock().unwrap().transition_ex_with_args_array(event, clear_queue, false, 0, args)
    }

    /// 中断安全转移
    pub fn transition_interrupt_safe(&self, event: EventID) -> bool {
        self.inner.lock().unwrap().transition_interrupt_safe(event)
    }

    /// 检查转移是否可能
    pub fn is_transition_possible(&self, event: EventID, args: &[Variant]) -> bool {
        self.inner.lock().unwrap().is_transition_possible(event, args)
    }

    /// 启动定时器
    pub fn start_timer(&self, timer_id: TimerID, interval_ms: u32, is_single_shot: bool) {
        self.inner.lock().unwrap().start_timer(timer_id, interval_ms, is_single_shot);
    }

    /// 重启定时器
    pub fn restart_timer(&self, timer_id: TimerID) {
        self.inner.lock().unwrap().restart_timer(timer_id);
    }

    /// 停止定时器
    pub fn stop_timer(&self, timer_id: TimerID) {
        self.inner.lock().unwrap().stop_timer(timer_id);
    }

    /// 检查定时器是否运行
    pub fn is_timer_running(&self, timer_id: TimerID) -> bool {
        self.inner.lock().unwrap().is_timer_running(timer_id)
    }

    /// 启用 HSM 调试
    pub fn enable_hsm_debugging(&self) -> bool {
        self.inner.lock().unwrap().enable_hsm_debugging()
    }

    /// 禁用 HSM 调试
    pub fn disable_hsm_debugging(&self) {
        self.inner.lock().unwrap().disable_hsm_debugging();
    }
}
