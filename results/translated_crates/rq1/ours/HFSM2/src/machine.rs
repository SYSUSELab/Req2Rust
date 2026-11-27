pub use crate::*;

use crate::transition::TransitionType;
use crate::core::Core;
use crate::core::PlanControl;
use crate::core::FullControl;
use crate::core::EventControl;
use crate::core::GuardControl;
use crate::StateId;
use crate::state::State;
use crate::structure_report::{ActivityHistory, Structure, StructureEntry};
use std::any::Any;

pub struct Machine<
    C,
    const STATE_COUNT: usize,
    const COMPO_COUNT: usize,
    const REQUEST_CAP: usize,
    const TASK_CAP: usize,
    const REGION_COUNT: usize,
> {
    core: Core<C, STATE_COUNT, COMPO_COUNT, REQUEST_CAP, TASK_CAP, REGION_COUNT>,
    activity_history: ActivityHistory,
    structure: Structure<STATE_COUNT>,
}

impl<
    C,
    const STATE_COUNT: usize,
    const COMPO_COUNT: usize,
    const REQUEST_CAP: usize,
    const TASK_CAP: usize,
    const REGION_COUNT: usize,
> Machine<C, STATE_COUNT, COMPO_COUNT, REQUEST_CAP, TASK_CAP, REGION_COUNT>
{
    pub fn new(
        core: Core<C, STATE_COUNT, COMPO_COUNT, REQUEST_CAP, TASK_CAP, REGION_COUNT>,
    ) -> Self {
        Self { core, activity_history: ActivityHistory::new(), structure: Structure::new() }
    }

    pub fn is_active(&self, state_id: StateId) -> bool { self.core.registry.is_active(state_id) }

    pub fn state<T: State + 'static>(&self) -> Option<&T> {
        for slot in self.core.states.iter() {
            if let Some(state) = slot.as_ref() {
                if let Some(down) = (state.as_ref() as &dyn Any).downcast_ref::<T>() { return Some(down); }
            }
        }
        None
    }

    pub fn state_mut<T: State + 'static>(&mut self) -> Option<&mut T> {
        for slot in self.core.states.iter_mut() {
            if let Some(state) = slot.as_mut() {
                if let Some(down) = (state.as_mut() as &mut dyn Any).downcast_mut::<T>() { return Some(down); }
            }
        }
        None
    }

    pub fn activity_history(&self) -> &ActivityHistory { &self.activity_history }
    pub fn structure(&self) -> &Structure<STATE_COUNT> { &self.structure }

    pub fn populate_structure(&mut self) {
        for (i, slot) in self.core.states.iter().enumerate() {
            if let Some(state) = slot.as_ref() {
                let name = std::any::type_name_of_val(state.as_ref());
                let simple = if let Some(pos) = name.rfind("::") { &name[pos + 2..] } else { name };
                let entry = StructureEntry::new(simple, self.core.registry.is_active(i));
                self.structure.set_entry(i, entry);
            }
        }
    }
}

impl<
    C: 'static,
    const STATE_COUNT: usize,
    const COMPO_COUNT: usize,
    const REQUEST_CAP: usize,
    const TASK_CAP: usize,
    const REGION_COUNT: usize,
> Machine<C, STATE_COUNT, COMPO_COUNT, REQUEST_CAP, TASK_CAP, REGION_COUNT>
{
    pub fn update(&mut self) {
        debug_assert!(self.is_active(0));
        self.core.deep_pre_update(0);
        self.core.deep_update(0);
        self.core.deep_post_update(0);
        if cfg!(feature = "plans") { self.core.deep_update_plans(); }
        self.core.process_requests();
        let mut is_active_arr = [false; STATE_COUNT];
        for i in 0..STATE_COUNT { is_active_arr[i] = self.core.registry.is_active(i); }
        self.activity_history.update_activity(&is_active_arr);
    }
}

impl<
    C: 'static,
    const STATE_COUNT: usize,
    const COMPO_COUNT: usize,
    const REQUEST_CAP: usize,
    const TASK_CAP: usize,
    const REGION_COUNT: usize,
> Machine<C, STATE_COUNT, COMPO_COUNT, REQUEST_CAP, TASK_CAP, REGION_COUNT>
{
    pub fn react(&mut self, event: &dyn std::any::Any) {
        assert!(self.is_active(0));
        let mut control = EventControl::new(&mut self.core as *mut _ as *mut (), event);
        self.core.deep_pre_react(0, &mut control);
        control._consumed = false;
        self.core.deep_react(0, &mut control);
        control._consumed = false;
        self.core.deep_post_react(0, &mut control);
        if cfg!(feature = "plans") { self.core.deep_update_plans(); }
        self.core.process_requests();
        let mut is_active_arr = [false; STATE_COUNT];
        for i in 0..STATE_COUNT { is_active_arr[i] = self.core.registry.is_active(i); }
        self.activity_history.update_activity(&is_active_arr);
    }
}

impl<
    C: 'static,
    const STATE_COUNT: usize,
    const COMPO_COUNT: usize,
    const REQUEST_CAP: usize,
    const TASK_CAP: usize,
    const REGION_COUNT: usize,
> Machine<C, STATE_COUNT, COMPO_COUNT, REQUEST_CAP, TASK_CAP, REGION_COUNT>
{
    pub fn change_to(&mut self, state_id: StateId) {
        debug_assert!(self.is_active(0));
        log_transition!(self.core.logger, &self.core.context as *const _ as *const (), crate::INVALID_STATE_ID, TransitionType::Change, state_id);
        self.core.add_request(crate::transition::Request { transition_type: TransitionType::Change, index: state_id });
    }

    pub fn immediate_change_to(&mut self, state_id: StateId) { self.change_to(state_id); self.core.process_requests(); }

    pub fn restart(&mut self, state_id: StateId) {
        log_transition!(self.core.logger, &self.core.context as *const _ as *const (), crate::INVALID_STATE_ID, TransitionType::Restart, state_id);
        self.core.add_request(crate::transition::Request { transition_type: TransitionType::Restart, index: state_id });
    }

    pub fn resume(&mut self, state_id: StateId) {
        log_transition!(self.core.logger, &self.core.context as *const _ as *const (), crate::INVALID_STATE_ID, TransitionType::Resume, state_id);
        self.core.add_request(crate::transition::Request { transition_type: TransitionType::Resume, index: state_id });
    }

    pub fn schedule(&mut self, state_id: StateId) {
        log_transition!(self.core.logger, &self.core.context as *const _ as *const (), crate::INVALID_STATE_ID, TransitionType::Schedule, state_id);
        self.core.add_request(crate::transition::Request { transition_type: TransitionType::Schedule, index: state_id });
    }

    pub fn select(&mut self, state_id: StateId) {
        log_transition!(self.core.logger, &self.core.context as *const _ as *const (), crate::INVALID_STATE_ID, TransitionType::Select, state_id);
        self.core.add_request(crate::transition::Request { transition_type: TransitionType::Select, index: state_id });
    }

    pub fn utilize(&mut self, state_id: StateId) {
        log_transition!(self.core.logger, &self.core.context as *const _ as *const (), crate::INVALID_STATE_ID, TransitionType::Utilize, state_id);
        self.core.add_request(crate::transition::Request { transition_type: TransitionType::Utilize, index: state_id });
    }

    pub fn randomize(&mut self, state_id: StateId) {
        log_transition!(self.core.logger, &self.core.context as *const _ as *const (), crate::INVALID_STATE_ID, TransitionType::Randomize, state_id);
        self.core.add_request(crate::transition::Request { transition_type: TransitionType::Randomize, index: state_id });
    }

    pub fn succeed(&mut self, origin: StateId) {
        self.core.plan_data.set_success(origin);
        log_task_status!(self.core.logger, &self.core.context as *const _ as *const (), crate::INVALID_STATE_ID, origin, crate::plan::TaskResult::Success);
    }

    pub fn fail(&mut self, origin: StateId) {
        self.core.plan_data.set_failure(origin);
        log_task_status!(self.core.logger, &self.core.context as *const _ as *const (), crate::INVALID_STATE_ID, origin, crate::plan::TaskResult::Failure);
    }
}

impl<
    C: 'static,
    const STATE_COUNT: usize,
    const COMPO_COUNT: usize,
    const REQUEST_CAP: usize,
    const TASK_CAP: usize,
    const REGION_COUNT: usize,
> Machine<C, STATE_COUNT, COMPO_COUNT, REQUEST_CAP, TASK_CAP, REGION_COUNT>
{
    pub fn reset(&mut self) {
        debug_assert!(self.is_active(0));
        self.core.deep_exit(0);
        self.core.registry.clear();
        if cfg!(feature = "plans") { self.core.plan_data.clear_statuses(); }
        log_transition!(self.core.logger, &self.core.context as *const _ as *const (), crate::INVALID_STATE_ID, TransitionType::Restart, 0);
        self.core.add_request(crate::transition::Request { transition_type: TransitionType::Restart, index: 0 });
        self.core.deep_enter(0);
    }
}

impl<
    C: 'static,
    const STATE_COUNT: usize,
    const COMPO_COUNT: usize,
    const REQUEST_CAP: usize,
    const TASK_CAP: usize,
    const REGION_COUNT: usize,
> Machine<C, STATE_COUNT, COMPO_COUNT, REQUEST_CAP, TASK_CAP, REGION_COUNT>
{
    pub fn attach_logger(&mut self, logger: Option<Box<dyn crate::logging::RawLogger>>) {
        self.core.logger = logger;
    }
}
