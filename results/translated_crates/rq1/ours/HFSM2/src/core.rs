#![allow(missing_docs, non_snake_case, non_camel_case_types, non_upper_case_globals, dead_code, unused_imports, unused_variables, unused_mut)]

use crate::{log_transition, log_method, log_task_status};
use crate::StateId;
use crate::Short;
use crate::Prong;
use crate::INVALID_STATE_ID;
use crate::registry::Registry;
use crate::regions::CompositeStrategy;
use crate::plan::PlanData;
use crate::random::Rng;
use crate::logging::RawLogger;
use crate::transition::{Request, TransitionType, Method};
use crate::containers::DynamicArray;
use crate::plan::{TaskStatus, PlanError, TaskResult};
use crate::state::State;
use std::marker::PhantomData;

pub(crate) trait Lockable {
    fn lock(&mut self);
    fn unlock(&mut self);
}

#[must_use]
pub(crate) struct LockGuard<'a, T: Lockable> {
    ptr: &'a mut T,
}

impl<'a, T: Lockable> LockGuard<'a, T> {
    pub(crate) fn new(ptr: &'a mut T) -> Self {
        ptr.lock();
        LockGuard { ptr }
    }
}

impl<'a, T: Lockable> std::ops::Deref for LockGuard<'a, T> {
    type Target = T;
    fn deref(&self) -> &Self::Target {
        self.ptr
    }
}

impl<'a, T: Lockable> std::ops::DerefMut for LockGuard<'a, T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.ptr
    }
}

impl<'a, T: Lockable> Drop for LockGuard<'a, T> {
    fn drop(&mut self) {
        self.ptr.unlock();
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ReactOrder {
    TopDown,
    BottomUp,
}

pub struct Core<
    C,
    const STATE_COUNT: usize,
    const COMPO_COUNT: usize,
    const REQUEST_CAP: usize,
    const TASK_CAP: usize,
    const REGION_COUNT: usize,
> {
    pub(crate) context: C,
    pub(crate) registry: Registry<STATE_COUNT, COMPO_COUNT>,
    pub(crate) plan_data: PlanData<TASK_CAP, STATE_COUNT, REGION_COUNT>,
    pub(crate) rng: Box<dyn crate::random::Rng>,
    pub(crate) logger: Option<Box<dyn crate::logging::RawLogger>>,
    pub(crate) request_queue: DynamicArray<Request, REQUEST_CAP>,
    pub(crate) states: [Option<Box<dyn State>>; STATE_COUNT],
    pub(crate) children: Vec<Vec<StateId>>,
    pub(crate) react_order: ReactOrder,
    pub(crate) region_strategy: Vec<Option<crate::regions::CompositeStrategy>>,
    pub(crate) region_ids: [Short; STATE_COUNT],
    pub(crate) compo_index_to_state: [StateId; COMPO_COUNT],
}

pub struct FullControl {
    core: *mut (),
    pub(crate) _locked: bool,
    pub(crate) _region_state_id: StateId,
    pub(crate) _region_size: StateId,
    pub(crate) _region_id: Short,
    pub(crate) _task_status: TaskStatus,
    pub(crate) origin: StateId,
}

impl FullControl {
    pub(crate) fn new(core: *mut (), region_id: Short) -> Self {
        Self {
            core,
            _locked: false,
            _region_state_id: 0,
            _region_size: 0,
            _region_id: region_id,
            _task_status: TaskStatus::new(),
            origin: 0,
        }
    }

    pub(crate) fn with_region(core: *mut (), region_id: Short, region_state_id: StateId, region_size: StateId) -> Self {
        Self {
            core,
            _locked: false,
            _region_state_id: region_state_id,
            _region_size: region_size,
            _region_id: region_id,
            _task_status: TaskStatus::new(),
            origin: 0,
        }
    }

    pub(crate) fn with_origin(core: *mut (), region_id: Short, origin: StateId) -> Self {
        Self {
            core,
            _locked: false,
            _region_state_id: 0,
            _region_size: 0,
            _region_id: region_id,
            _task_status: TaskStatus::new(),
            origin,
        }
    }

    pub(crate) fn lock(&mut self) { self._locked = true; }
    pub(crate) fn unlock(&mut self) { self._locked = false; }

    #[allow(dead_code)]
    pub(crate) fn complete() -> Self {
        Self {
            core: std::ptr::null_mut(),
            _locked: false,
            _region_state_id: 0,
            _region_size: 0,
            _region_id: 0,
            _task_status: TaskStatus::new(),
            origin: 0,
        }
    }

    pub fn change_to(&mut self, state_id: StateId) {
        if self._locked { return; }
        let request = Request { transition_type: TransitionType::Change, index: state_id };
        let core = unsafe { &mut *(self.core as *mut Core<(),1,1,1,1,1>) };
        log_transition!(core.logger, &core.context as *const _ as *const (), self.origin, TransitionType::Change, state_id);
        core.add_request(request);
        if state_id < self._region_state_id || state_id >= self._region_state_id + self._region_size { self._task_status.outer_transition = true; }
    }

    pub fn plan(&mut self) -> PlanControl {
        let mut pc = PlanControl::new(self.core, self._region_id);
        pc._region_state_id = self._region_state_id;
        pc._region_size = self._region_size;
        pc
    }

    pub fn succeed(&mut self) {
        let core = unsafe { &mut *(self.core as *mut Core<(),1,1,1,1,1>) };
        core.plan_data.set_success(self.origin);
        log_task_status!(core.logger, &core.context as *const _ as *const (), self._region_state_id, self.origin, TaskResult::Success);
    }
    pub fn fail(&mut self) {
        let core = unsafe { &mut *(self.core as *mut Core<(),1,1,1,1,1>) };
        core.plan_data.set_failure(self.origin);
        log_task_status!(core.logger, &core.context as *const _ as *const (), self._region_state_id, self.origin, TaskResult::Failure);
    }
    pub fn restart(&mut self, state_id: StateId) {
        if self._locked { return; }
        let request = Request { transition_type: TransitionType::Restart, index: state_id };
        let core = unsafe { &mut *(self.core as *mut Core<(),1,1,1,1,1>) };
        log_transition!(core.logger, &core.context as *const _ as *const (), self.origin, TransitionType::Restart, state_id);
        core.add_request(request);
        if state_id < self._region_state_id || state_id >= self._region_state_id + self._region_size { self._task_status.outer_transition = true; }
    }
    pub fn resume(&mut self, state_id: StateId) {
        if self._locked { return; }
        let request = Request { transition_type: TransitionType::Resume, index: state_id };
        let core = unsafe { &mut *(self.core as *mut Core<(),1,1,1,1,1>) };
        log_transition!(core.logger, &core.context as *const _ as *const (), self.origin, TransitionType::Resume, state_id);
        core.add_request(request);
        if state_id < self._region_state_id || state_id >= self._region_state_id + self._region_size { self._task_status.outer_transition = true; }
    }
    pub fn schedule(&mut self, state_id: StateId) {
        if self._locked { return; }
        let request = Request { transition_type: TransitionType::Schedule, index: state_id };
        let core = unsafe { &mut *(self.core as *mut Core<(),1,1,1,1,1>) };
        log_transition!(core.logger, &core.context as *const _ as *const (), self.origin, TransitionType::Schedule, state_id);
        core.add_request(request);
        if state_id < self._region_state_id || state_id >= self._region_state_id + self._region_size { self._task_status.outer_transition = true; }
    }
    pub fn select(&mut self, state_id: StateId) {
        if self._locked { return; }
        let request = Request { transition_type: TransitionType::Select, index: state_id };
        let core = unsafe { &mut *(self.core as *mut Core<(),1,1,1,1,1>) };
        log_transition!(core.logger, &core.context as *const _ as *const (), self.origin, TransitionType::Select, state_id);
        core.add_request(request);
        if state_id < self._region_state_id || state_id >= self._region_state_id + self._region_size { self._task_status.outer_transition = true; }
    }
    pub fn utilize(&mut self, state_id: StateId) {
        if self._locked { return; }
        let request = Request { transition_type: TransitionType::Utilize, index: state_id };
        let core = unsafe { &mut *(self.core as *mut Core<(),1,1,1,1,1>) };
        log_transition!(core.logger, &core.context as *const _ as *const (), self.origin, TransitionType::Utilize, state_id);
        core.add_request(request);
        if state_id < self._region_state_id || state_id >= self._region_state_id + self._region_size { self._task_status.outer_transition = true; }
    }
    pub fn randomize(&mut self, state_id: StateId) {
        if self._locked { return; }
        let request = Request { transition_type: TransitionType::Randomize, index: state_id };
        let core = unsafe { &mut *(self.core as *mut Core<(),1,1,1,1,1>) };
        log_transition!(core.logger, &core.context as *const _ as *const (), self.origin, TransitionType::Randomize, state_id);
        core.add_request(request);
        if state_id < self._region_state_id || state_id >= self._region_state_id + self._region_size { self._task_status.outer_transition = true; }
    }

    pub fn get_resumable_prong(&self) -> Option<Prong> { None }
    pub fn select_child(&self) -> Option<Prong> { None }
    pub fn evaluate_utility(&self, _prong: Short) -> f64 { 0.0 }
    pub fn random_f64(&self) -> f64 { 0.0 }
    pub fn exit_child(&mut self, _prong: Short) {}
    pub fn enter_child(&mut self, _prong: Short) {}
    pub fn composite_width(&self) -> usize { 0 }
    pub fn composite_active_prong(&self) -> Short { 0 }
    pub fn set_resumable_prong(&mut self, _prong: Short) {}
    pub fn clear_ortho_requested(&mut self) {}
    pub fn orthogonal_head_id(&self) -> StateId { crate::INVALID_STATE_ID }
    pub fn orthogonal_sub_state_ids(&self) -> &[StateId] { &[] }
    pub fn enter_state(&mut self, _state_id: StateId) {}
    pub fn exit_state(&mut self, _state_id: StateId) {}
    pub fn wide_report_rank(&self) -> Vec<f64> { vec![] }
    pub fn wide_report_randomize(&self, _ranks: &[f64], _top: f64) -> (Vec<f64>, f64) { (vec![], 0.0) }
    pub fn prong_from_index(&self, _idx: usize) -> Prong { 0 }
}

impl Lockable for FullControl {
    fn lock(&mut self) { self._locked = true; }
    fn unlock(&mut self) { self._locked = false; }
}

pub struct GuardControl<'a> {
    core: *mut (),
    pub(crate) cancelled: bool,
    _phantom: PhantomData<&'a mut ()>,
}

impl<'a> GuardControl<'a> {
    pub(crate) fn new(core: *mut ()) -> Self {
        Self { core, cancelled: false, _phantom: PhantomData }
    }
    pub fn cancel_pending_transitions(&mut self) { self.cancelled = true; }
    pub fn is_cancelled(&self) -> bool { self.cancelled }
}

pub struct PlanControl {
    core: *mut (),
    pub(crate) _locked: bool,
    pub(crate) _region_state_id: StateId,
    pub(crate) _region_size: StateId,
    pub(crate) region_id: Short,
    pub(crate) _task_status: TaskStatus,
    pub(crate) origin: StateId,
}

impl PlanControl {
    pub(crate) fn new(core: *mut (), region_id: Short) -> Self {
        Self { core, _locked: false, _region_state_id: 0, _region_size: 0, region_id, _task_status: TaskStatus::new(), origin: 0 }
    }
    pub fn change_to(&mut self, state_id: StateId) {
        if self._locked { return; }
        let request = Request { transition_type: TransitionType::Change, index: state_id };
        let core = unsafe { &mut *(self.core as *mut Core<(),1,1,1,1,1>) };
        log_transition!(core.logger, &core.context as *const _ as *const (), self.origin, TransitionType::Change, state_id);
        core.add_request(request);
        if state_id < self._region_state_id || state_id >= self._region_state_id + self._region_size { self._task_status.outer_transition = true; }
    }
    pub fn plan_change(&mut self, origin: StateId, dest: StateId) -> Result<(), PlanError> {
        let core = unsafe { &mut *(self.core as *mut Core<(),1,1,1,1,1>) };
        core.plan_data.append_task(self.region_id as usize, origin, dest, TransitionType::Change)
    }
    pub(crate) fn lock(&mut self) { self._locked = true; }
    pub(crate) fn unlock(&mut self) { self._locked = false; }
}

impl Lockable for PlanControl {
    fn lock(&mut self) { self._locked = true; }
    fn unlock(&mut self) { self._locked = false; }
}

pub struct EventControl<'a> {
    core: *mut (),
    event: &'a dyn std::any::Any,
    pub(crate) _consumed: bool,
    pub(crate) _locked: bool,
    pub(crate) _region_state_id: StateId,
    pub(crate) _region_size: StateId,
    pub(crate) _task_status: TaskStatus,
}

impl<'a> EventControl<'a> {
    pub(crate) fn new(core: *mut (), event: &'a dyn std::any::Any) -> Self {
        EventControl { core, event, _consumed: false, _locked: false, _region_state_id: 0, _region_size: 0, _task_status: TaskStatus::new() }
    }
    pub fn change_to(&mut self, state_id: StateId) {
        if self._locked { return; }
        let request = Request { transition_type: TransitionType::Change, index: state_id };
        let core = unsafe { &mut *(self.core as *mut Core<(),1,1,1,1,1>) };
        core.add_request(request);
        if state_id < self._region_state_id || state_id >= self._region_state_id + self._region_size { self._task_status.outer_transition = true; }
    }
    pub fn consume_event(&mut self) { self._consumed = true; }
    pub fn event(&self) -> &dyn std::any::Any { self.event }
    pub(crate) fn lock(&mut self) { self._locked = true; }
    pub(crate) fn unlock(&mut self) { self._locked = false; }
}

impl<'a> Lockable for EventControl<'a> {
    fn lock(&mut self) { self._locked = true; }
    fn unlock(&mut self) { self._locked = false; }
}

impl<
    C,
    const STATE_COUNT: usize,
    const COMPO_COUNT: usize,
    const REQUEST_CAP: usize,
    const TASK_CAP: usize,
    const REGION_COUNT: usize,
> Core<C, STATE_COUNT, COMPO_COUNT, REQUEST_CAP, TASK_CAP, REGION_COUNT>
{
    pub fn new(
        context: C,
        registry: Registry<STATE_COUNT, COMPO_COUNT>,
        plan_data: PlanData<TASK_CAP, STATE_COUNT, REGION_COUNT>,
        rng: Box<dyn Rng>,
        logger: Option<Box<dyn crate::logging::RawLogger>>,
    ) -> Self {
        let mut core = Core {
            context,
            registry,
            plan_data,
            rng,
            logger,
            request_queue: DynamicArray::new(),
            states: std::array::from_fn(|_| None),
            children: vec![Vec::new(); STATE_COUNT],
            react_order: ReactOrder::TopDown,
            region_strategy: vec![None; STATE_COUNT],
            region_ids: [0; STATE_COUNT],
            compo_index_to_state: [INVALID_STATE_ID; COMPO_COUNT],
        };
        core
    }

    pub fn set_react_order(&mut self, order: ReactOrder) { self.react_order = order; }

    pub fn set_region_strategy(&mut self, state_id: StateId, strategy: CompositeStrategy) {
        if let Some(entry) = self.region_strategy.get_mut(state_id) { *entry = Some(strategy); }
    }

    pub fn build_hierarchy(&mut self) {
        for i in 0..STATE_COUNT { self.children[i].clear(); }
        self.region_ids = [0; STATE_COUNT];
        self.compo_index_to_state = [INVALID_STATE_ID; COMPO_COUNT];
        for child_id in 0..STATE_COUNT {
            if let Some(parent_id) = self.registry.parent_of(child_id) {
                if parent_id < STATE_COUNT { self.children[parent_id].push(child_id); }
            }
        }
        for parent in 0..STATE_COUNT {
            self.children[parent].sort_by_key(|&child_id| self.registry.state_parents[child_id].prong);
            if let Some(&first_child) = self.children[parent].first() {
                let fork_id = self.registry.state_parents[first_child].fork_id;
                if fork_id > 0 {
                    let compo_idx = (fork_id - 1) as usize;
                    if compo_idx < COMPO_COUNT {
                        self.region_ids[parent] = compo_idx as Short;
                        self.compo_index_to_state[compo_idx] = parent;
                    }
                }
            }
        }
        // Compute ortho fork layout for dynamic width indexing
        self.registry.compute_ortho_layout();
    }
}

// Region ID helpers
impl<
    C,
    const STATE_COUNT: usize,
    const COMPO_COUNT: usize,
    const REQUEST_CAP: usize,
    const TASK_CAP: usize,
    const REGION_COUNT: usize,
> Core<C, STATE_COUNT, COMPO_COUNT, REQUEST_CAP, TASK_CAP, REGION_COUNT>
{
    pub(crate) fn make_full_control(&self, state_id: StateId) -> FullControl {
        let region_id = self.region_id_for_state(state_id);
        FullControl::with_origin(self as *const _ as *mut _, region_id, state_id)
    }
    fn region_id_for_state(&self, state_id: StateId) -> Short {
        let mut current = state_id;
        loop {
            if current == crate::INVALID_STATE_ID { break; }
            let rid = self.region_ids[current];
            if rid != 0 { return rid; }
            if let Some(parent) = self.registry.parent_of(current) { current = parent; } else { break; }
        }
        0
    }
}

// 请求管理
impl<
    C,
    const STATE_COUNT: usize,
    const COMPO_COUNT: usize,
    const REQUEST_CAP: usize,
    const TASK_CAP: usize,
    const REGION_COUNT: usize,
> Core<C, STATE_COUNT, COMPO_COUNT, REQUEST_CAP, TASK_CAP, REGION_COUNT>
{
    pub(crate) fn add_request(&mut self, request: Request) { let _ = self.request_queue.emplace(request); }
}

// 守卫
impl<
    C,
    const STATE_COUNT: usize,
    const COMPO_COUNT: usize,
    const REQUEST_CAP: usize,
    const TASK_CAP: usize,
    const REGION_COUNT: usize,
> Core<C, STATE_COUNT, COMPO_COUNT, REQUEST_CAP, TASK_CAP, REGION_COUNT>
{
    fn recurse_deep_entry_guard(&mut self, sid: StateId, control: &mut GuardControl) -> bool {
        if let Some(parent) = self.registry.parent_of(sid) {
            if !self.recurse_deep_entry_guard(parent, control) { return false; }
        }
        let cancelled_before = control.is_cancelled();
        if let Some(state) = self.states[sid].as_mut() {
            log_method!(self.logger, &self.context as *const _ as *const (), sid, Method::EntryGuard);
            if !crate::state::guards::deep_entry_guard(state.as_mut(), control) { return false; }
            log_method!(self.logger, &self.context as *const _ as *const (), sid, Method::EntryGuard);
        }
        if !cancelled_before && control.is_cancelled() { return false; }
        true
    }

    pub(crate) fn deep_entry_guard(&mut self, state_id: StateId, control: &mut GuardControl) -> bool {
        self.recurse_deep_entry_guard(state_id, control)
    }

    fn exit_guard_subtree(&mut self, state_id: StateId, control: &mut GuardControl) -> bool {
        if let Some(children) = self.children.get(state_id) {
            let children = children.clone();
            for &child_id in &children {
                if self.registry.is_active(child_id) {
                    if !self.exit_guard_subtree(child_id, control) { return false; }
                }
            }
        }
        if control.is_cancelled() { return false; }
        if let Some(state) = self.states[state_id].as_mut() {
            log_method!(self.logger, &self.context as *const _ as *const (), state_id, Method::ExitGuard);
            if !crate::state::guards::deep_exit_guard(state.as_mut(), control) { return false; }
            log_method!(self.logger, &self.context as *const _ as *const (), state_id, Method::ExitGuard);
        }
        if control.is_cancelled() { return false; }
        true
    }
}

// 深进入/退出
impl<
    C: 'static,
    const STATE_COUNT: usize,
    const COMPO_COUNT: usize,
    const REQUEST_CAP: usize,
    const TASK_CAP: usize,
    const REGION_COUNT: usize,
> Core<C, STATE_COUNT, COMPO_COUNT, REQUEST_CAP, TASK_CAP, REGION_COUNT>
{
    pub(crate) fn deep_enter(&mut self, state_id: StateId) {
        self.registry.apply_pending(state_id);
        let mut fc = self.make_full_control(state_id);
        log_method!(self.logger, &self.context as *const _ as *const (), state_id, Method::Enter);
        if let Some(state) = self.states[state_id].as_mut() {
            let mut guard = LockGuard::new(&mut fc);
            state.enter(&mut *guard);
        }
        log_method!(self.logger, &self.context as *const _ as *const (), state_id, Method::Enter);
        self.enter_children(state_id);
    }

    pub(crate) fn deep_exit(&mut self, state_id: StateId) {
        self.exit_children(state_id);
        let mut fc = self.make_full_control(state_id);
        log_method!(self.logger, &self.context as *const _ as *const (), state_id, Method::Exit);
        if let Some(state) = self.states[state_id].as_mut() {
            let mut guard = LockGuard::new(&mut fc);
            state.exit(&mut *guard);
        }
        log_method!(self.logger, &self.context as *const _ as *const (), state_id, Method::Exit);
        self.plan_data.clear_task_status(state_id);
    }

    fn enter_children(&mut self, state_id: StateId) {
        let strategy = self.region_strategy.get(state_id).and_then(|s| s.as_ref().copied());
        if let Some(strat) = strategy {
            if strat == CompositeStrategy::Orthogonal {
                if let Some(children) = self.children.get(state_id) {
                    let children = children.clone();
                    for &child_id in &children {
                        self.deep_enter(child_id);
                        let parent = &self.registry.state_parents[child_id];
                        if parent.fork_id < 0 {
                            self.registry.activate_ortho_child(parent.fork_id, parent.prong);
                        }
                    }
                }
            } else { self.enter_composite(state_id, strat); }
        } else {
            if let Some(children) = self.children.get(state_id) {
                let children = children.clone();
                for &child_id in &children { if self.registry.is_active(child_id) { self.deep_enter(child_id); } }
            }
        }
    }

    fn exit_children(&mut self, state_id: StateId) {
        let strategy = self.region_strategy.get(state_id).and_then(|s| s.as_ref().copied());
        if let Some(strat) = strategy {
            if strat == CompositeStrategy::Orthogonal {
                if let Some(children) = self.children.get(state_id) {
                    let children = children.clone();
                    for &child_id in children.iter().rev() { self.deep_exit(child_id); }
                }
            } else { self.exit_composite(state_id, strat); }
        } else {
            if let Some(children) = self.children.get(state_id) {
                let children = children.clone();
                for &child_id in children.iter().rev() { if self.registry.is_active(child_id) { self.deep_exit(child_id); } }
            }
        }
    }

    fn enter_composite(&mut self, state_id: StateId, strat: CompositeStrategy) {
        let children: Vec<StateId> = self.children[state_id].clone();
        if children.is_empty() { return; }
        let compo_idx = self.compo_index_of(state_id);
        if compo_idx.is_none() { return; }
        let compo_idx = compo_idx.unwrap();
        let active_prong = self.registry.compo_active[compo_idx];
        let active_valid = (active_prong as usize) < children.len();
        let target_prong = match strat {
            CompositeStrategy::Composite => 0,
            CompositeStrategy::Resumable => {
                let resumable = self.registry.compo_resumable[compo_idx];
                if (resumable as usize) < children.len() { resumable as usize } else { 0 }
            }
            CompositeStrategy::Selectable => 0,
            CompositeStrategy::Utilitarian => self.select_highest_utility(state_id, compo_idx, &children),
            CompositeStrategy::Random => self.select_weighted_random(state_id, &children),
            CompositeStrategy::Orthogonal => unreachable!("Orthogonal handled separately"),
        };
        let target_prong = if target_prong >= children.len() { 0 } else { target_prong };
        let target_child = children[target_prong];
        // evaluate wide entry guard on all siblings
        let core_ptr = self as *mut _ as *mut ();
        let mut gc = GuardControl::new(core_ptr);
        for &child_id in &children {
            if let Some(state) = self.states[child_id].as_mut() {
                state.wide_entry_guard(&mut gc);
                if gc.is_cancelled() { return; }
            }
        }
        if let Some(state) = self.states[target_child].as_mut() {
            if !crate::state::guards::deep_entry_guard(state.as_mut(), &mut gc) { return; }
        }
        if active_valid && (active_prong as usize) != target_prong {
            let active_child = children[active_prong as usize];
            self.deep_exit(active_child);
        }
        self.registry.compo_active[compo_idx] = target_prong as Prong;
        self.deep_enter(target_child);
    }

    fn exit_composite(&mut self, state_id: StateId, strat: CompositeStrategy) {
        let children: Vec<StateId> = self.children[state_id].clone();
        if children.is_empty() { return; }
        let compo_idx = self.compo_index_of(state_id).unwrap();
        let active_prong = self.registry.compo_active[compo_idx];
        if (active_prong as usize) >= children.len() { return; }
        let core_ptr = self as *mut _ as *mut ();
        let mut gc = GuardControl::new(core_ptr);
        for &child_id in &children {
            if let Some(state) = self.states[child_id].as_mut() {
                state.wide_exit_guard(&mut gc);
                if gc.is_cancelled() { return; }
            }
        }
        if matches!(strat, CompositeStrategy::Resumable) {
            self.registry.compo_resumable[compo_idx] = active_prong;
        }
        let active_child = children[active_prong as usize];
        self.deep_exit(active_child);
        self.registry.compo_active[compo_idx] = crate::INVALID_PRONG;
    }

    fn compo_index_of(&self, state_id: StateId) -> Option<usize> {
        if let Some(first_child) = self.children[state_id].first() {
            let fork_id = self.registry.state_parents[*first_child].fork_id;
            if fork_id > 0 { return Some((fork_id - 1) as usize); }
        }
        None
    }

    fn select_highest_utility(&self, state_id: StateId, _compo_idx: usize, children: &[StateId]) -> usize {
        crate::utility::utilize_in_core(self, state_id, children)
    }

    fn select_weighted_random(&mut self, state_id: StateId, children: &[StateId]) -> usize {
        crate::utility::randomize_in_core(self, state_id, children)
    }
}

// 计划更新
impl<
    C,
    const STATE_COUNT: usize,
    const COMPO_COUNT: usize,
    const REQUEST_CAP: usize,
    const TASK_CAP: usize,
    const REGION_COUNT: usize,
> Core<C, STATE_COUNT, COMPO_COUNT, REQUEST_CAP, TASK_CAP, REGION_COUNT>
{
    pub(crate) fn deep_update_plans(&mut self) {
        for region_id in 0..REGION_COUNT {
            let indices: Vec<usize> = self.plan_data.task_list.region_task_indices(region_id);
            for idx in indices {
                let task = self.plan_data.task_list.get_task(idx).clone();
                if self.registry.is_active(task.origin) {
                    if self.plan_data.is_task_success(task.origin) {
                        log_method!(self.logger, &self.context as *const _ as *const (), task.origin, Method::PlanSucceeded);
                        let tt = task.transition_type;
                        let dest = task.destination;
                        let origin = task.origin;
                        self.add_request(Request { transition_type: tt, index: dest });
                        self.plan_data.clear_task_status(origin);
                        self.plan_data.task_list.remove(idx);
                    } else {
                        log_method!(self.logger, &self.context as *const _ as *const (), task.origin, Method::PlanFailed);
                    }
                }
            }
        }
    }
}

// 请求处理
impl<
    C: 'static,
    const STATE_COUNT: usize,
    const COMPO_COUNT: usize,
    const REQUEST_CAP: usize,
    const TASK_CAP: usize,
    const REGION_COUNT: usize,
> Core<C, STATE_COUNT, COMPO_COUNT, REQUEST_CAP, TASK_CAP, REGION_COUNT>
{
    pub(crate) fn process_requests(&mut self) {
        const SUBSTITUTION_LIMIT: usize = 4;
        for _ in 0..SUBSTITUTION_LIMIT {
            if self.request_queue.count() == 0 { break; }
            let mut immediate: Vec<Request> = Vec::new();
            let mut scheduled: Vec<Request> = Vec::new();
            let mut index = 0;
            while index < self.request_queue.count() {
                if let Some(&req) = self.request_queue.get(index) {
                    if req.transition_type == TransitionType::Schedule { scheduled.push(req); }
                    else { immediate.push(req); }
                    self.request_queue.remove_stable(index);
                } else { index += 1; }
            }
            for req in &scheduled { self.registry.request_scheduled(req.index); }
            if immediate.is_empty() { break; }
            // Batch all immediate requests
            let backup = self.registry.clone();
            for req in &immediate {
                if req.index != 0 {
                    self.registry.request_immediate(req);
                }
            }
            if !Self::registry_changed(&self.registry, &backup) { continue; }
            // Wide guards for the whole batch
            let core_ptr = self as *mut _ as *mut ();
            let mut gc = GuardControl::new(core_ptr);
            if !self.approved_by_guards(&mut gc) {
                self.registry = backup;
                continue;
            }
            // Apply transitions with per-state narrow guards (per-fork cancellation)
            self.deep_apply_requested();
            // Apply pending ortho bits
            self.registry.apply_pending(0);
        }
        self.request_queue.clear();
    }

    fn deep_apply_requested(&mut self) {
        // Collect all changed forks from current registry state
        let mut changed_forks: Vec<(usize, Prong)> = Vec::new();
        for i in 0..COMPO_COUNT {
            let requested = self.registry.compo_requested[i];
            if requested == crate::INVALID_PRONG { continue; }
            let active = self.registry.compo_active[i];
            if requested != active {
                changed_forks.push((i, requested));
            }
        }
        // Process each changed fork
        for (compo_idx, requested_prong) in changed_forks {
            let parent_id = self.compo_index_to_state[compo_idx];
            if parent_id == crate::INVALID_STATE_ID { continue; }
            let children = self.children[parent_id].clone();
            if children.is_empty() { continue; }
            let active_prong = self.registry.compo_active[compo_idx];
            let mut apply = true;
            // Exit guard for old child
            if (active_prong as usize) < children.len() {
                let old_child = children[active_prong as usize];
                let core_ptr = self as *mut _ as *mut ();
                let mut gc = GuardControl::new(core_ptr);
                if !self.exit_guard_subtree(old_child, &mut gc) {
                    // exit guard failed, cancel this transition for this fork
                    apply = false;
                }
            }
            if apply {
                // Enter guard for new child
                if (requested_prong as usize) < children.len() {
                    let new_child = children[requested_prong as usize];
                    let core_ptr = self as *mut _ as *mut ();
                    let mut gc = GuardControl::new(core_ptr);
                    if !self.recurse_deep_entry_guard(new_child, &mut gc) {
                        // entry guard failed, still set active but skip enter
                    }
                }
                // Perform exit/enter
                if (active_prong as usize) < children.len() {
                    let old_child = children[active_prong as usize];
                    self.deep_exit(old_child);
                }
                self.registry.compo_active[compo_idx] = requested_prong;
                self.registry.compo_requested[compo_idx] = crate::INVALID_PRONG;
                if (requested_prong as usize) < children.len() {
                    let new_child = children[requested_prong as usize];
                    if apply {
                        self.deep_enter(new_child);
                    }
                }
            } else {
                // Exit guard cancelled: do not change active, clear requested
                self.registry.compo_requested[compo_idx] = crate::INVALID_PRONG;
            }
        }
    }

    fn deep_exit_guard_for_request(&mut self, _req: &Request, control: &mut GuardControl) -> bool { self.exit_guard_subtree(0, control) }

    fn collect_changed_forks(&self, target: StateId) -> Vec<(usize, Prong)> {
        let mut forks = Vec::new();
        let mut current = target;
        loop {
            if current == 0 { break; }
            let parent = &self.registry.state_parents[current];
            let fork_id = parent.fork_id;
            if fork_id > 0 {
                let idx = (fork_id - 1) as usize;
                if idx < COMPO_COUNT {
                    let requested = self.registry.compo_requested[idx];
                    if requested != crate::INVALID_PRONG && requested != self.registry.compo_active[idx] {
                        forks.push((idx, requested));
                    }
                }
            }
            current = if fork_id != 0 {
                let head_id = parent.parent_id;
                if head_id == 0 { break; }
                self.registry.state_parents[head_id].parent_id
            } else { break; };
        }
        forks
    }

    fn apply_targeted_transition(&mut self, target: StateId) {
        let changed_forks = self.collect_changed_forks(target);
        for (compo_idx, requested_prong) in changed_forks {
            let parent_id = self.compo_index_to_state[compo_idx];
            if parent_id == crate::INVALID_STATE_ID { continue; }
            let children = self.children[parent_id].clone();
            if children.is_empty() { continue; }
            let active_prong = self.registry.compo_active[compo_idx];
            if (active_prong as usize) < children.len() {
                let old_child = children[active_prong as usize];
                self.deep_exit(old_child);
            }
            self.registry.compo_active[compo_idx] = requested_prong;
            self.registry.compo_requested[compo_idx] = crate::INVALID_PRONG;
            let new_prong = requested_prong as usize;
            if new_prong < children.len() {
                let new_child = children[new_prong];
                self.deep_enter(new_child);
            }
        }
    }

    fn deep_forward_entry_guard(&mut self, target: StateId, control: &mut GuardControl) -> bool {
        let mut current = target;
        while current != 0 {
            let p = &self.registry.state_parents[current];
            if p.fork_id > 0 {
                let composite_id = p.parent_id;
                if let Some(children) = self.children.get(composite_id) {
                    let children = children.clone();
                    for &child_id in &children {
                        if let Some(state) = self.states[child_id].as_mut() {
                            state.wide_entry_guard(control);
                            if control.is_cancelled() { return false; }
                        }
                    }
                }
            }
            current = p.parent_id;
        }
        true
    }

    fn deep_forward_exit_guard(&mut self, origin: StateId, control: &mut GuardControl) -> bool {
        let mut current = origin;
        while current != 0 {
            let p = &self.registry.state_parents[current];
            if p.fork_id > 0 {
                let composite_id = p.parent_id;
                if let Some(children) = self.children.get(composite_id) {
                    let children = children.clone();
                    for &child_id in &children {
                        if let Some(state) = self.states[child_id].as_mut() {
                            state.wide_exit_guard(control);
                            if control.is_cancelled() { return false; }
                        }
                    }
                }
            }
            current = p.parent_id;
        }
        true
    }

    fn approved_by_guards(&mut self, control: &mut GuardControl) -> bool {
        for compo_idx in 0..COMPO_COUNT {
            let requested = self.registry.compo_requested[compo_idx];
            if requested == crate::INVALID_PRONG { continue; }
            let active = self.registry.compo_active[compo_idx];
            if requested == active { continue; }
            let parent_id = self.compo_index_to_state[compo_idx];
            if parent_id == crate::INVALID_STATE_ID { continue; }
            let children = self.children[parent_id].clone();
            if children.is_empty() { continue; }
            let active_prong = active as usize;
            if active_prong < children.len() {
                let origin = children[active_prong];
                if !self.deep_forward_exit_guard(origin, control) { return false; }
            }
            let requested_prong = requested as usize;
            if requested_prong < children.len() {
                let dest = children[requested_prong];
                if !self.deep_forward_entry_guard(dest, control) { return false; }
            }
        }
        true
    }

    fn check_narrow_guards_for_request(&mut self, req: &Request, control: &mut GuardControl) -> bool {
        for compo_idx in 0..COMPO_COUNT {
            let requested = self.registry.compo_requested[compo_idx];
            if requested == crate::INVALID_PRONG { continue; }
            let active = self.registry.compo_active[compo_idx];
            if requested == active { continue; }
            let parent_id = self.compo_index_to_state[compo_idx];
            if parent_id == crate::INVALID_STATE_ID { continue; }
            let children = self.children[parent_id].clone();
            if children.is_empty() { continue; }
            let active_prong = active as usize;
            if active_prong < children.len() {
                let origin = children[active_prong];
                if !self.exit_guard_subtree(origin, control) { return false; }
            }
            let requested_prong = requested as usize;
            if requested_prong < children.len() {
                let dest = children[requested_prong];
                if !self.deep_entry_guard(dest, control) { return false; }
            }
        }
        true
    }

    fn registry_changed(
        reg: &Registry<STATE_COUNT, COMPO_COUNT>,
        backup: &Registry<STATE_COUNT, COMPO_COUNT>,
    ) -> bool {
        for i in 0..COMPO_COUNT {
            if reg.compo_requested[i] != backup.compo_requested[i] { return true; }
            if reg.compo_remains.get(i as crate::Short) != backup.compo_remains.get(i as crate::Short) { return true; }
        }
        for i in 0..STATE_COUNT {
            if reg.ortho_requested.get(i as crate::Short) != backup.ortho_requested.get(i as crate::Short) { return true; }
        }
        false
    }
}

// 生命周期
impl<
    C: 'static,
    const STATE_COUNT: usize,
    const COMPO_COUNT: usize,
    const REQUEST_CAP: usize,
    const TASK_CAP: usize,
    const REGION_COUNT: usize,
> Core<C, STATE_COUNT, COMPO_COUNT, REQUEST_CAP, TASK_CAP, REGION_COUNT>
{
    pub(crate) fn deep_pre_update(&mut self, state_id: StateId) {
        let mut fc = self.make_full_control(state_id);
        log_method!(self.logger, &self.context as *const _ as *const (), state_id, Method::PreUpdate);
        if let Some(state) = self.states[state_id].as_mut() {
            let mut guard = LockGuard::new(&mut fc);
            state.pre_update(&mut *guard);
        }
        log_method!(self.logger, &self.context as *const _ as *const (), state_id, Method::PreUpdate);
        if let Some(children) = self.children.get(state_id) {
            let children = children.clone();
            for &child_id in &children { if self.registry.is_active(child_id) { self.deep_pre_update(child_id); } }
        }
    }

    pub(crate) fn deep_update(&mut self, state_id: StateId) {
        let mut fc = self.make_full_control(state_id);
        log_method!(self.logger, &self.context as *const _ as *const (), state_id, Method::Update);
        if let Some(state) = self.states[state_id].as_mut() {
            let mut guard = LockGuard::new(&mut fc);
            state.update(&mut *guard);
        }
        log_method!(self.logger, &self.context as *const _ as *const (), state_id, Method::Update);
        if let Some(children) = self.children.get(state_id) {
            let children = children.clone();
            for &child_id in &children { if self.registry.is_active(child_id) { self.deep_update(child_id); } }
        }
    }

    pub(crate) fn deep_post_update(&mut self, state_id: StateId) {
        if let Some(children) = self.children.get(state_id) {
            let children = children.clone();
            for &child_id in &children { if self.registry.is_active(child_id) { self.deep_post_update(child_id); } }
        }
        let mut fc = self.make_full_control(state_id);
        log_method!(self.logger, &self.context as *const _ as *const (), state_id, Method::PostUpdate);
        if let Some(state) = self.states[state_id].as_mut() {
            let mut guard = LockGuard::new(&mut fc);
            state.post_update(&mut *guard);
        }
        log_method!(self.logger, &self.context as *const _ as *const (), state_id, Method::PostUpdate);
    }
}

// 反应（React）
impl<
    C: 'static,
    const STATE_COUNT: usize,
    const COMPO_COUNT: usize,
    const REQUEST_CAP: usize,
    const TASK_CAP: usize,
    const REGION_COUNT: usize,
> Core<C, STATE_COUNT, COMPO_COUNT, REQUEST_CAP, TASK_CAP, REGION_COUNT>
{
    pub(crate) fn deep_pre_react(&mut self, state_id: StateId, control: &mut EventControl) {
        if control._consumed { return; }
        if self.react_order == ReactOrder::TopDown {
            log_method!(self.logger, &self.context as *const _ as *const (), state_id, Method::PreReact);
            if let Some(state) = self.states[state_id].as_mut() {
                let mut guard = LockGuard::new(control);
                state.pre_react(&mut *guard);
            }
            log_method!(self.logger, &self.context as *const _ as *const (), state_id, Method::PreReact);
            if control._consumed { return; }
            if let Some(children) = self.children.get(state_id) {
                let children = children.clone();
                for &child_id in &children { if self.registry.is_active(child_id) { self.deep_pre_react(child_id, control); if control._consumed { return; } } }
            }
        } else {
            if let Some(children) = self.children.get(state_id) {
                let children = children.clone();
                for &child_id in &children { if self.registry.is_active(child_id) { self.deep_pre_react(child_id, control); if control._consumed { return; } } }
            }
            if !control._consumed {
                log_method!(self.logger, &self.context as *const _ as *const (), state_id, Method::PreReact);
                if let Some(state) = self.states[state_id].as_mut() {
                    let mut guard = LockGuard::new(control);
                    state.pre_react(&mut *guard);
                }
                log_method!(self.logger, &self.context as *const _ as *const (), state_id, Method::PreReact);
            }
        }
    }

    pub(crate) fn deep_react(&mut self, state_id: StateId, control: &mut EventControl) {
        if control._consumed { return; }
        if self.react_order == ReactOrder::TopDown {
            log_method!(self.logger, &self.context as *const _ as *const (), state_id, Method::React);
            if let Some(state) = self.states[state_id].as_mut() {
                let mut guard = LockGuard::new(control);
                state.react(&mut *guard);
            }
            log_method!(self.logger, &self.context as *const _ as *const (), state_id, Method::React);
            if control._consumed { return; }
            if let Some(children) = self.children.get(state_id) {
                let children = children.clone();
                for &child_id in &children { if self.registry.is_active(child_id) { self.deep_react(child_id, control); if control._consumed { return; } } }
            }
        } else {
            if let Some(children) = self.children.get(state_id) {
                let children = children.clone();
                for &child_id in &children { if self.registry.is_active(child_id) { self.deep_react(child_id, control); if control._consumed { return; } } }
            }
            if !control._consumed {
                log_method!(self.logger, &self.context as *const _ as *const (), state_id, Method::React);
                if let Some(state) = self.states[state_id].as_mut() {
                    let mut guard = LockGuard::new(control);
                    state.react(&mut *guard);
                }
                log_method!(self.logger, &self.context as *const _ as *const (), state_id, Method::React);
            }
        }
    }

    pub(crate) fn deep_post_react(&mut self, state_id: StateId, control: &mut EventControl) {
        if control._consumed { return; }
        if self.react_order == ReactOrder::TopDown {
            log_method!(self.logger, &self.context as *const _ as *const (), state_id, Method::PostReact);
            if let Some(state) = self.states[state_id].as_mut() {
                let mut guard = LockGuard::new(control);
                state.post_react(&mut *guard);
            }
            log_method!(self.logger, &self.context as *const _ as *const (), state_id, Method::PostReact);
            if control._consumed { return; }
            if let Some(children) = self.children.get(state_id) {
                let children = children.clone();
                for &child_id in &children { if self.registry.is_active(child_id) { self.deep_post_react(child_id, control); if control._consumed { return; } } }
            }
        } else {
            if let Some(children) = self.children.get(state_id) {
                let children = children.clone();
                for &child_id in &children { if self.registry.is_active(child_id) { self.deep_post_react(child_id, control); if control._consumed { return; } } }
            }
            if !control._consumed {
                log_method!(self.logger, &self.context as *const _ as *const (), state_id, Method::PostReact);
                if let Some(state) = self.states[state_id].as_mut() {
                    let mut guard = LockGuard::new(control);
                    state.post_react(&mut *guard);
                }
                log_method!(self.logger, &self.context as *const _ as *const (), state_id, Method::PostReact);
            }
        }
    }
}
