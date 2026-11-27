use crate::dispatcher::{Dispatcher, TimerInfo, EnqueuedEventHandlerFunc};
use crate::{
    StateID, EventID, TimerID, HandlerID, TransitionType, HistoryType, HsmEventStatus,
    StateActionType, StateActionTrigger, StateAction, HistoryInfo,
    StateChangedCallback, TransitionConditionCallback, TransitionCallback,
    EventHandlerFunc, TimerHandlerFunc, FailedTransitionCallback, Variant,
    INVALID_STATE_ID, INVALID_EVENT_ID, INVALID_HANDLER_ID, INVALID_TIMER_ID,
};
use crate::debug::DebugManager;
use std::collections::HashMap;
use std::collections::HashSet;
use std::sync::{Arc, Mutex, Weak};
use std::sync::mpsc::{sync_channel, SyncSender, RecvTimeoutError};
use std::time::Duration;

#[derive(Clone)]
pub struct Hsm {
    inner: Arc<Mutex<HsmInner>>,
}

struct HsmInner {
    dispatcher: Option<Weak<dyn Dispatcher + Send + Sync>>,
    event_handler_id: HandlerID,
    enqueued_event_handler_id: HandlerID,
    timer_handler_id: HandlerID,
    initial_state: StateID,
    released: bool,
    stop_dispatching: bool,
    states: HashMap<StateID, StateCallbacks>,
    final_states: HashMap<StateID, Option<EventID>>,
    transitions: HashMap<(StateID, EventID), Vec<TransitionInfo>>,
    parent_map: HashMap<StateID, StateID>,
    children_map: HashMap<StateID, Vec<StateID>>,
    history_states: HashMap<StateID, HistoryInfo>,
    history_data: HashMap<StateID, HistoryData>,
    active_states: Vec<StateID>,
    timers: HashMap<TimerID, EventID>,
    state_actions: HashMap<(StateID, StateActionTrigger), Vec<StateAction>>,
    failed_transition_cb: Option<FailedTransitionCallback>,
    #[cfg(feature = "hsmbuild_debugging")]
    debug_mgr: Option<Mutex<DebugManager>>,
    state_name_fn: Option<Arc<dyn Fn(StateID) -> String + Send + Sync>>,
    event_name_fn: Option<Arc<dyn Fn(EventID) -> String + Send + Sync>>,
    sync_waiter: Option<SyncSender<bool>>,
    ignore_entry_points: HashSet<StateID>,
}

struct StateCallbacks {
    on_state_changed: Option<StateChangedCallback>,
    on_entering: Option<TransitionConditionCallback>,
    on_exiting: Option<TransitionConditionCallback>,
}

struct TransitionInfo {
    to: StateID,
    trans_type: TransitionType,
    condition: Option<TransitionConditionCallback>,
    expected_condition_value: bool,
    on_transition: Option<TransitionCallback>,
}

struct HistoryData {
    previous_active_states: Vec<StateID>,
}

impl Hsm {
    pub fn new(initial_state: StateID) -> Self {
        Hsm { inner: Arc::new(Mutex::new(HsmInner::new(initial_state))) }
    }

    pub fn set_initial_state(&mut self, state_id: StateID) {
        let mut inner = self.inner.lock().unwrap();
        if inner.dispatcher.is_none() && !inner.released { inner.initial_state = state_id; }
    }

    pub fn initialize(&mut self, dispatcher: Arc<dyn Dispatcher + Send + Sync>) -> bool {
        let mut inner = self.inner.lock().unwrap();
        if inner.dispatcher.is_some() || inner.released { return false; }
        let weak = Arc::downgrade(&dispatcher);
        if !dispatcher.start() { return false; }
        let hsm = self.clone();
        let evt: EventHandlerFunc = Box::new(move |e, a| { hsm.inner.lock().unwrap().process_event(e, a); });
        let ehid = dispatcher.register_event_handler(evt);
        let hsm2 = self.clone();
        let enq: EnqueuedEventHandlerFunc = Box::new(move |e, _| { hsm2.inner.lock().unwrap().process_event(e, &[]); });
        let enqhid = dispatcher.register_enqueued_event_handler(enq);
        let hsm3 = self.clone();
        let tmr: TimerHandlerFunc = Box::new(move |t| { hsm3.inner.lock().unwrap().handle_timer_expired(t); });
        let thid = dispatcher.register_timer_handler(tmr);
        inner.dispatcher = Some(weak);
        inner.event_handler_id = ehid;
        inner.enqueued_event_handler_id = enqhid;
        inner.timer_handler_id = thid;
        inner.handle_startup();
        true
    }

    pub fn release(&mut self) {
        let mut inner = self.inner.lock().unwrap();
        inner.stop_dispatching = true;
        if let Some(ref weak) = inner.dispatcher {
            if let Some(disp) = weak.upgrade() {
                disp.unregister_event_handler(inner.event_handler_id);
                disp.unregister_enqueued_event_handler(inner.enqueued_event_handler_id);
                disp.unregister_timer_handler(inner.timer_handler_id);
            }
        }
        inner.dispatcher = None;
        inner.released = true;
        inner.active_states.clear();
    }

    pub fn is_initialized(&self) -> bool {
        self.inner.lock().unwrap().dispatcher.is_some()
    }

    pub fn register_state(&mut self, state_id: StateID,
        on_state_changed: Option<StateChangedCallback>,
        on_entering: Option<TransitionConditionCallback>,
        on_exiting: Option<TransitionConditionCallback>) {
        let mut inner = self.inner.lock().unwrap();
        inner.states.insert(state_id, StateCallbacks { on_state_changed, on_entering, on_exiting });
    }

    pub fn register_final_state(&mut self, final_id: StateID, auto_event: Option<EventID>) {
        self.inner.lock().unwrap().final_states.insert(final_id, auto_event);
    }

    pub fn register_substate(&mut self, parent: StateID, substate: StateID) -> bool {
        let mut inner = self.inner.lock().unwrap();
        if parent == substate { return false; }
        #[cfg(feature = "safe_structure")]
        if inner.parent_map.contains_key(&substate) || inner.is_ancestor(substate, parent) { return false; }
        inner.parent_map.insert(substate, parent);
        inner.children_map.entry(parent).or_default().push(substate);
        true
    }

    pub fn register_history(&mut self, history_id: StateID, mode: HistoryType,
        default_target: Option<StateID>, on_transition: Option<TransitionCallback>) {
        let mut inner = self.inner.lock().unwrap();
        inner.history_states.insert(history_id, HistoryInfo { mode, default_target, on_transition });
        inner.history_data.entry(history_id).or_insert(HistoryData { previous_active_states: vec![] });
    }

    pub fn register_transition(&mut self, from: StateID, on_event: EventID, to: StateID,
        trans_type: TransitionType, condition: Option<TransitionConditionCallback>,
        expected_condition_value: bool, on_transition: Option<TransitionCallback>) {
        let mut inner = self.inner.lock().unwrap();
        inner.transitions.entry((from, on_event)).or_default().push(TransitionInfo {
            to, trans_type, condition, expected_condition_value, on_transition
        });
    }

    pub fn register_self_transition(&mut self, state: StateID, on_event: EventID,
        trans_type: TransitionType, condition: Option<TransitionConditionCallback>,
        expected_condition_value: bool, on_transition: Option<TransitionCallback>) {
        self.register_transition(state, on_event, state, trans_type, condition, expected_condition_value, on_transition);
    }

    pub fn transition(&self, event: EventID, args: Vec<Variant>) {
        let inner = self.inner.lock().unwrap();
        if let Some(ref weak) = inner.dispatcher {
            if let Some(disp) = weak.upgrade() { disp.emit_event(inner.event_handler_id, event, &args); }
        }
    }

    pub fn transition_sync(&self, event: EventID, args: Vec<Variant>, timeout: Option<Duration>) -> bool {
        let recv = {
            let mut inner = self.inner.lock().unwrap();
            if inner.dispatcher.is_none() || inner.released { return false; }
            let (sender, recv) = sync_channel(1);
            inner.sync_waiter = Some(sender);
            if let Some(ref weak) = inner.dispatcher {
                if let Some(disp) = weak.upgrade() {
                    disp.emit_event(inner.event_handler_id, event, &args);
                }
            }
            recv
        };
        match timeout {
            Some(t) => match recv.recv_timeout(t) {
                Ok(res) => res,
                Err(RecvTimeoutError::Timeout) => false,
                Err(_) => false,
            },
            None => recv.recv().unwrap_or(false),
        }
    }

    pub fn transition_with_queue_clear(&self, event: EventID, args: Vec<Variant>) {
        let inner = self.inner.lock().unwrap();
        if let Some(ref weak) = inner.dispatcher {
            if let Some(disp) = weak.upgrade() {
                disp.clear_pending_events();
                disp.emit_event(inner.event_handler_id, event, &args);
            }
        }
    }

    pub fn transition_interrupt_safe(&self, event: EventID) -> bool {
        let inner = self.inner.lock().unwrap();
        if let Some(ref weak) = inner.dispatcher {
            if let Some(disp) = weak.upgrade() {
                return disp.enqueue_event(inner.enqueued_event_handler_id, event);
            }
        }
        false
    }

    pub fn register_timer(&mut self, timer_id: TimerID, event_id: EventID) {
        self.inner.lock().unwrap().timers.insert(timer_id, event_id);
    }

    pub fn start_timer(&mut self, timer_id: TimerID, interval_ms: u32, is_single_shot: bool) -> bool {
        if interval_ms == 0 {
            return false;
        }
        let inner = self.inner.lock().unwrap();
        if let Some(ref weak) = inner.dispatcher {
            if let Some(disp) = weak.upgrade() {
                return disp.start_timer(inner.timer_handler_id, timer_id, interval_ms, is_single_shot);
            }
        }
        false
    }

    pub fn stop_timer(&mut self, timer_id: TimerID) {
        let inner = self.inner.lock().unwrap();
        if let Some(ref weak) = inner.dispatcher {
            if let Some(disp) = weak.upgrade() { disp.stop_timer(timer_id); }
        }
    }

    pub fn restart_timer(&mut self, timer_id: TimerID) {
        let inner = self.inner.lock().unwrap();
        if let Some(ref weak) = inner.dispatcher {
            if let Some(disp) = weak.upgrade() {
                if disp.find_active_timer(timer_id).is_some() { disp.restart_timer(timer_id); }
            }
        }
    }

    pub fn is_timer_running(&self, timer_id: TimerID) -> bool {
        let inner = self.inner.lock().unwrap();
        if let Some(ref weak) = inner.dispatcher {
            if let Some(disp) = weak.upgrade() { return disp.find_active_timer(timer_id).is_some(); }
        }
        false
    }

    pub fn handle_timer_expired(&mut self, timer_id: TimerID) {
        let mut inner = self.inner.lock().unwrap();
        inner.handle_timer_expired(timer_id);
    }

    pub fn register_state_action(&mut self, state_id: StateID, trigger: StateActionTrigger, action: StateAction) -> bool {
        let valid = match action.action_type {
            StateActionType::StartTimer => {
                action.args.len() == 3
                    && action.args[0].is_numeric()
                    && action.args[1].is_numeric()
                    && action.args[2].is_bool()
            }
            StateActionType::StopTimer | StateActionType::RestartTimer => {
                action.args.len() == 1 && action.args[0].is_numeric()
            }
            StateActionType::TriggerTransition => {
                !action.args.is_empty() && action.args[0].is_numeric()
            }
        };
        if !valid { return false; }
        self.inner.lock().unwrap().state_actions.entry((state_id, trigger)).or_default().push(action);
        true
    }

    pub fn get_active_states(&self) -> Vec<StateID> { self.inner.lock().unwrap().active_states.clone() }
    pub fn get_last_active_state(&self) -> Option<StateID> { self.inner.lock().unwrap().active_states.last().copied() }
    pub fn is_state_active(&self, state: StateID) -> bool { self.inner.lock().unwrap().active_states.contains(&state) }

    pub fn is_transition_possible(&self, event: EventID, args: &[Variant]) -> bool {
        let inner = self.inner.lock().unwrap();
        let mut active = inner.active_states.clone();
        if let Some(ref weak) = inner.dispatcher {
            if let Some(disp) = weak.upgrade() {
                let pending = disp.get_pending_events_snapshot();
                for (_, evt, _) in pending {
                    if let Some(new_active) = inner.simulate_transition(&active, evt, args) {
                        active = new_active;
                    } else {
                        return false;
                    }
                }
            }
        }
        inner.simulate_transition(&active, event, args).is_some()
    }

    pub fn register_failed_transition_callback(&self, cb: Option<FailedTransitionCallback>) {
        self.inner.lock().unwrap().failed_transition_cb = cb;
    }


    pub fn set_state_name_fn(&mut self, f: Option<Arc<dyn Fn(StateID) -> String + Send + Sync>>) {
        self.inner.lock().unwrap().state_name_fn = f;
    }
    pub fn set_event_name_fn(&mut self, f: Option<Arc<dyn Fn(EventID) -> String + Send + Sync>>) {
        self.inner.lock().unwrap().event_name_fn = f;
    }
    pub fn get_state_name(&self, state_id: StateID) -> String {
        let inner = self.inner.lock().unwrap();
        if let Some(ref name_fn) = inner.state_name_fn {
            (name_fn)(state_id)
        } else {
            state_id.to_string()
        }
    }
    pub fn get_event_name(&self, event_id: EventID) -> String {
        let inner = self.inner.lock().unwrap();
        if let Some(ref name_fn) = inner.event_name_fn {
            (name_fn)(event_id)
        } else {
            event_id.to_string()
        }
    }
}

#[cfg(feature = "hsmbuild_debugging")]
impl Hsm {
    pub fn enable_hsm_debugging(&mut self, path: Option<&str>) -> bool {
        let mut inner = self.inner.lock().unwrap();
        let mgr = inner.debug_mgr.get_or_insert_with(|| Mutex::new(DebugManager::new()));
        let mut dm = mgr.lock().unwrap();
        dm.enable(path)
    }
    pub fn disable_hsm_debugging(&mut self) {
        let mut inner = self.inner.lock().unwrap();
        if let Some(mgr) = inner.debug_mgr.as_mut() {
            let mut dm = mgr.lock().unwrap();
            dm.disable();
        }
    }
}

#[cfg(not(feature = "hsmbuild_debugging"))]
impl Hsm {
    pub fn enable_hsm_debugging(&mut self, _path: Option<&str>) -> bool {
        true
    }
    pub fn disable_hsm_debugging(&mut self) {
    }
}

impl HsmInner {
    fn new(initial_state: StateID) -> Self {
        HsmInner {
            dispatcher: None, event_handler_id: INVALID_HANDLER_ID, enqueued_event_handler_id: INVALID_HANDLER_ID,
            timer_handler_id: INVALID_HANDLER_ID, initial_state, released: false,
            stop_dispatching: false,
            states: HashMap::new(), final_states: HashMap::new(), transitions: HashMap::new(),
            parent_map: HashMap::new(), children_map: HashMap::new(),
            history_states: HashMap::new(), history_data: HashMap::new(), active_states: Vec::new(),
            timers: HashMap::new(), state_actions: HashMap::new(), failed_transition_cb: None,
            #[cfg(feature = "hsmbuild_debugging")] debug_mgr: None,
            state_name_fn: None,
            event_name_fn: None,
            sync_waiter: None,
            ignore_entry_points: HashSet::new(),
        }
    }

    fn is_ancestor(&self, anc: StateID, desc: StateID) -> bool {
        let mut cur = desc;
        while let Some(&p) = self.parent_map.get(&cur) { if p == anc { return true; } cur = p; }
        false
    }

    fn handle_startup(&mut self) {
        let initial = self.initial_state;
        if self.enter_state(initial, &[]) {
            #[cfg(feature = "hsmbuild_debugging")]
            {
                self.debug_log_transition("startup", initial, initial, INVALID_EVENT_ID, &[]);
            }
            if let Some(callbacks) = self.states.get(&initial) {
                if let Some(ref on_changed) = callbacks.on_state_changed {
                    (on_changed)(INVALID_STATE_ID, initial, &[]);
                    #[cfg(feature = "hsmbuild_debugging")]
                    {
                        self.debug_log_transition("CALLBACK_STATE", INVALID_STATE_ID, initial, INVALID_EVENT_ID, &[]);
                    }
                }
            }
        }
    }

    #[cfg(feature = "hsmbuild_debugging")]
    fn debug_log_transition(&mut self, action: &str, from: StateID, to: StateID, event: EventID, args: &[Variant]) {
        let own_name = |id: StateID| -> String {
            if let Some(ref f) = self.state_name_fn { (f)(id) } else { id.to_string() }
        };
        let ev_name = |id: EventID| -> String {
            if let Some(ref f) = self.event_name_fn { (f)(id) } else { id.to_string() }
        };
        let active: Vec<String> = self.active_states.iter().map(|&s| own_name(s)).collect();
        let msg = format!(
            "action: {}, from: {}, to: {}, event: {}, active: [{}], args: [{}]",
            action,
            own_name(from),
            own_name(to),
            ev_name(event),
            active.join(", "),
            // args debug print
            args.iter().map(|v| format!("{v:?}")).collect::<Vec<_>>().join(", ")
        );
        if let Some(ref mut mgr) = self.debug_mgr {
            let mut dm = mgr.lock().unwrap();
            dm.log_event(&msg);
        }
    }

    fn process_event(&mut self, event: EventID, args: &[Variant]) {
        if self.stop_dispatching { return; }
        let sender = self.sync_waiter.take();
        let result = self.do_transition(event, args);
        if let Some(s) = sender { let _ = s.send(result == HsmEventStatus::DoneOk); }
    }

    fn do_transition(&mut self, event: EventID, args: &[Variant]) -> HsmEventStatus {
        self.ignore_entry_points.clear();
        let snap = self.active_states.clone();
        let mut accepted: HashSet<StateID> = HashSet::new();
        let mut final_result = HsmEventStatus::DoneFailed;
        for &state in snap.iter().rev() {
            if !self.active_states.contains(&state) {
                continue;
            }
            if accepted.iter().any(|&a| self.is_ancestor(a, state)) {
                continue;
            }
            let mut cur = Some(state);
            let mut candidate: Option<(StateID, usize, StateID, TransitionType, StateID)> = None;
            while let Some(s) = cur {
                if let Some(trans_list) = self.transitions.get(&(s, event)) {
                    for (idx, t) in trans_list.iter().enumerate() {
                        let ok = match t.condition.as_ref() {
                            Some(c) => (c)(args) == t.expected_condition_value,
                            None => true,
                        };
                        if ok {
                            let t_target = resolve_history_target(
                                &self.history_states,
                                &self.history_data,
                                &self.parent_map,
                                t.to,
                            );
                            candidate = Some((s, idx, t_target, t.trans_type.clone(), t.to));
                            break;
                        }
                    }
                }
                if candidate.is_some() {
                    break;
                }
                cur = self.parent_map.get(&s).copied();
            }
            if candidate.is_none() {
                continue;
            }
            let (source, idx, target, trans_type, original_to) = candidate.unwrap();
            if self.history_states.contains_key(&original_to) {
                if let Some(&parent) = self.parent_map.get(&original_to) {
                    self.ignore_entry_points.insert(parent);
                }
            }
            if trans_type == TransitionType::Internal && source == target {
                #[cfg(feature = "hsmbuild_debugging")]
                {
                    self.debug_log_transition("transition", source, target, event, args);
                }
                let cb_ref = self
                    .transitions
                    .get(&(source, event))
                    .and_then(|v| v.get(idx))
                    .and_then(|t| t.on_transition.as_ref());
                if let Some(ref cb) = cb_ref {
                    (cb)(args);
                }
                #[cfg(feature = "hsmbuild_debugging")]
                {
                    self.debug_log_transition("callback", source, target, event, args);
                }
                final_result = HsmEventStatus::DoneOk;
                accepted.insert(source);
                continue;
            }
            let common = self.find_common_ancestor(source, target);
            let exited: Vec<StateID> = {
                let pos = self.active_states.iter().position(|&s| s == source)
                    .expect("source not found in active_states");
                self.active_states[pos..].to_vec()
            };
            let mut exited_ok = true;
            let mut successfully_exited: Vec<StateID> = Vec::new();
            for &st in exited.iter().rev() {
                if !self.exit_state(st, args) {
                    exited_ok = false;
                    break;
                }
                successfully_exited.push(st);
            }
            if !exited_ok {
                for &rst in successfully_exited.iter().rev() {
                    self.enter_state_silent(rst);
                }
                continue;
            }
            self.update_history_full(&exited, source);
            #[cfg(feature = "hsmbuild_debugging")]
            {
                self.debug_log_transition("transition", source, target, event, args);
            }
            {
                let cb_ref = self
                    .transitions
                    .get(&(source, event))
                    .and_then(|v| v.get(idx))
                    .and_then(|t| t.on_transition.as_ref());
                if let Some(ref cb) = cb_ref {
                    (cb)(args);
                }
            }
            #[cfg(feature = "hsmbuild_debugging")]
            {
                self.debug_log_transition("callback", source, target, event, args);
            }
            let entered = self.collect_entered(common, target);
            let mut entered_ok = true;
            for &st in &entered {
                if !self.enter_state(st, args) {
                    entered_ok = false;
                    break;
                }
            }
            if !entered_ok {
                for &rst in exited.iter().rev() {
                    self.enter_state_silent(rst);
                }
                continue;
            }
            if let Some(cbs) = self.states.get(&target) {
                if let Some(ref on_changed) = cbs.on_state_changed {
                    let from = snap.last().copied().unwrap_or(INVALID_STATE_ID);
                    (on_changed)(from, target, args);
                }
            }
            #[cfg(feature = "hsmbuild_debugging")]
            {
                self.debug_log_transition(
                    "CALLBACK_STATE",
                    INVALID_STATE_ID,
                    target,
                    event,
                    args,
                );
            }
            self.maybe_trigger_final(target, event);
            #[cfg(feature = "hsmbuild_debugging")]
            {
                self.debug_log_transition("transition_complete", source, target, event, args);
            }
            final_result = HsmEventStatus::DoneOk;
            accepted.insert(source);
        }
        if final_result == HsmEventStatus::DoneFailed || final_result == HsmEventStatus::Canceled {
            if let Some(ref cb) = self.failed_transition_cb {
                (cb)(&snap, event, args);
            }
        }
        self.ignore_entry_points.clear();
        final_result
    }

    fn find_common_ancestor(&self, a: StateID, b: StateID) -> StateID {
        let anc_a = self.ancestors(a); let anc_b = self.ancestors(b);
        let mut common = INVALID_STATE_ID;
        for (pa, pb) in anc_a.iter().zip(anc_b.iter()) { if pa == pb { common = *pa; } else { break; } }
        common
    }

    fn ancestors(&self, state: StateID) -> Vec<StateID> {
        let mut path = vec![state]; let mut cur = state;
        while let Some(&p) = self.parent_map.get(&cur) { path.push(p); cur = p; }
        path.reverse(); path
    }

    fn collect_exited(&self, source: StateID, common: StateID) -> Vec<StateID> {
        let mut list = vec![]; let mut cur = Some(source);
        while let Some(s) = cur { if s == common { break; } list.push(s); cur = self.parent_map.get(&s).copied(); }
        list
    }

    fn collect_entered(&self, common: StateID, target: StateID) -> Vec<StateID> {
        let mut list = vec![]; let mut cur = Some(target);
        while let Some(s) = cur { if s == common { break; } list.push(s); cur = self.parent_map.get(&s).copied(); }
        list.reverse(); list
    }

    fn exit_state(&mut self, state: StateID, args: &[Variant]) -> bool {
        if let Some(pos) = self.active_states.iter().position(|&s| s == state) {
            let removed = self.active_states.split_off(pos);
            for st in removed.iter().rev() {
                #[cfg(feature = "hsmbuild_debugging")]
                {
                    self.debug_log_transition("CALLBACK_EXIT", *st, INVALID_STATE_ID, INVALID_EVENT_ID, args);
                }
                if let Some(cbs) = self.states.get(st) {
                    if let Some(ref exiting) = cbs.on_exiting {
                        if !exiting(args) {
                            #[cfg(feature = "hsmbuild_debugging")]
                            {
                                self.debug_log_transition("CALLBACK_EXIT_FAILED", *st, INVALID_STATE_ID, INVALID_EVENT_ID, args);
                            }
                            return false;
                        }
                    }
                }
                self.run_actions(*st, StateActionTrigger::OnStateExit, args);
            }
            #[cfg(feature = "hsmbuild_debugging")]
            {
                self.debug_log_transition("exit_state", state, state, INVALID_EVENT_ID, args);
            }
            true
        } else { false }
    }

    fn enter_state(&mut self, state: StateID, args: &[Variant]) -> bool {
        #[cfg(feature = "hsmbuild_debugging")]
        {
            self.debug_log_transition("CALLBACK_ENTER", INVALID_STATE_ID, state, INVALID_EVENT_ID, args);
        }
        if let Some(cbs) = self.states.get(&state) {
            if let Some(ref entering) = cbs.on_entering {
                if !entering(args) {
                    #[cfg(feature = "hsmbuild_debugging")]
                    {
                        self.debug_log_transition("CALLBACK_ENTER_FAILED", INVALID_STATE_ID, state, INVALID_EVENT_ID, args);
                    }
                    return false;
                }
            }
        }
        self.active_states.push(state);
        self.run_actions(state, StateActionTrigger::OnStateEntry, args);
        if !self.ignore_entry_points.contains(&state) {
            if let Some(children) = self.children_map.get(&state).cloned() {
                if let Some(&first) = children.first() {
                    let target = resolve_history_target(&self.history_states, &self.history_data, &self.parent_map, first);
                    if !self.enter_state(target, args) {
                        return false;
                    }
                }
            }
        }
        #[cfg(feature = "hsmbuild_debugging")]
        {
            self.debug_log_transition("enter_state", state, state, INVALID_EVENT_ID, args);
        }
        true
    }

    fn enter_state_silent(&mut self, state: StateID) {
        self.active_states.push(state);
        if let Some(children) = self.children_map.get(&state).cloned() {
            if let Some(&first) = children.first() { self.enter_state_silent(first); }
        }
    }

    fn run_actions(&mut self, state: StateID, trigger: StateActionTrigger, args: &[Variant]) {
        #[cfg(feature = "hsmbuild_debugging")]
        {
            let tag = match trigger {
                StateActionTrigger::OnStateEntry => "ON_ENTER_ACTIONS",
                StateActionTrigger::OnStateExit => "ON_EXIT_ACTIONS",
                // other variants not used
            };
            self.debug_log_transition(tag, INVALID_STATE_ID, state, INVALID_EVENT_ID, args);
        }
        if let Some(actions) = self.state_actions.get(&(state, trigger)) {
            for action in actions.clone() { self.dispatch_action(action, args); }
        }
    }

    fn dispatch_action(&mut self, action: StateAction, _ctx_args: &[Variant]) {
        match action.action_type {
            StateActionType::StartTimer => {
                if action.args.len() >= 3 {
                    let tid = action.args[0].to_int64() as TimerID;
                    let intv = action.args[1].to_int64() as u32;
                    let single = action.args[2].to_bool();
                    if let Some(ref weak) = self.dispatcher {
                        if let Some(disp) = weak.upgrade() { disp.start_timer(self.timer_handler_id, tid, intv, single); }
                    }
                }
            }
            StateActionType::StopTimer => {
                if let Some(first) = action.args.first() {
                    let tid = first.to_int64() as TimerID;
                    if let Some(ref weak) = self.dispatcher { if let Some(disp) = weak.upgrade() { disp.stop_timer(tid); } }
                }
            }
            StateActionType::RestartTimer => {
                if let Some(first) = action.args.first() {
                    let tid = first.to_int64() as TimerID;
                    if let Some(ref weak) = self.dispatcher {
                        if let Some(disp) = weak.upgrade() { if disp.find_active_timer(tid).is_some() { disp.restart_timer(tid); } }
                    }
                }
            }
            StateActionType::TriggerTransition => {
                if let Some(first) = action.args.first() {
                    let evid = first.to_int64() as EventID;
                    let rest: Vec<Variant> = action.args[1..].to_vec();
                    if let Some(ref weak) = self.dispatcher {
                        if let Some(disp) = weak.upgrade() { disp.emit_event(self.event_handler_id, evid, &rest); }
                    }
                }
            }
        }
    }

    fn update_history_full(&mut self, exited: &[StateID], top_level_state: StateID) {
        let mut updated: HashSet<StateID> = HashSet::new();
        for &active in exited {
            let mut cur = active;
            loop {
                if let Some(&parent) = self.parent_map.get(&cur) {
                    for (&hid, info) in &self.history_states {
                        if self.parent_map.get(&hid) == Some(&parent) {
                            if updated.contains(&hid) {
                                continue;
                            }
                            updated.insert(hid);
                            let entry = self.history_data.entry(hid).or_insert(HistoryData { previous_active_states: vec![] });
                            match info.mode {
                                HistoryType::Shallow => {
                                    entry.previous_active_states = vec![cur];
                                }
                                HistoryType::Deep => {
                                    entry.previous_active_states = vec![active];
                                }
                            }
                        }
                    }
                    if parent == top_level_state {
                        break;
                    }
                    cur = parent;
                } else {
                    break;
                }
            }
        }
    }

    fn maybe_trigger_final(&mut self, target: StateID, current: EventID) {
        if let Some(&auto) = self.final_states.get(&target) {
            let event = auto.unwrap_or(current);
            if let Some(ref weak) = self.dispatcher {
                if let Some(disp) = weak.upgrade() { disp.emit_event(self.event_handler_id, event, &[]); }
            }
        }
    }

    fn handle_timer_expired(&mut self, timer_id: TimerID) {
        if let Some(&event_id) = self.timers.get(&timer_id) {
            if let Some(ref weak) = self.dispatcher {
                if let Some(disp) = weak.upgrade() { disp.emit_event(self.event_handler_id, event_id, &[]); }
            }
        }
    }

    fn expand_entry_chain(&self, state: StateID) -> Vec<StateID> {
        let mut result = vec![state];
        let mut cur = state;
        loop {
            if let Some(children) = self.children_map.get(&cur) {
                if let Some(&first) = children.first() {
                    let actual = resolve_history_target(&self.history_states, &self.history_data, &self.parent_map, first);
                    result.push(actual);
                    cur = actual;
                } else {
                    break;
                }
            } else {
                break;
            }
        }
        result
    }

    fn simulate_transition(&self, active: &[StateID], event: EventID, args: &[Variant]) -> Option<Vec<StateID>> {
        for &state in active.iter().rev() {
            let mut cur = Some(state);
            while let Some(s) = cur {
                if let Some(trans) = self.transitions.get(&(s, event)) {
                    for t in trans {
                        let ok = match t.condition.as_ref() {
                            Some(c) => (c)(args) == t.expected_condition_value,
                            None => true,
                        };
                        if ok {
                            let target = resolve_history_target(&self.history_states, &self.history_data, &self.parent_map, t.to);
                            if t.trans_type == TransitionType::Internal && s == target {
                                return Some(active.to_vec());
                            }
                            let common = self.find_common_ancestor(s, target);
                            let exited: Vec<StateID> = {
                                let pos = active.iter().position(|&id| id == s)
                                    .expect("source not found in active_states");
                                active[pos..].to_vec()
                            };
                            let full_entered = self.expand_entry_chain(target);
                            let new_active: Vec<StateID> = active.iter()
                                .filter(|id| !exited.contains(id))
                                .cloned()
                                .chain(full_entered.iter().cloned())
                                .collect();
                            return Some(new_active);
                        }
                    }
                }
                cur = self.parent_map.get(&s).copied();
            }
        }
        None
    }
}

impl TransitionInfo {
    fn clone(&self) -> TransitionInfo {
        TransitionInfo {
            to: self.to,
            trans_type: self.trans_type.clone(),
            condition: None,
            expected_condition_value: self.expected_condition_value,
            on_transition: None,
        }
    }
}

fn resolve_history_target(
    hist_map: &HashMap<StateID, HistoryInfo>,
    hist_data: &HashMap<StateID, HistoryData>,
    parent_map: &HashMap<StateID, StateID>,
    id: StateID,
) -> StateID {
    if let Some(info) = hist_map.get(&id) {
        if let Some(data) = hist_data.get(&id) {
            if let Some(&first) = data.previous_active_states.first() { return first; }
        }
        if let Some(target) = info.default_target { return target; }
        if let Some(&parent) = parent_map.get(&id) { return parent; }
    }
    id
}
