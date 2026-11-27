pub use crate::*;

use crate::StateId;
use crate::transition::TransitionType;
use crate::transition::Method;
use crate::plan::TaskResult;

pub trait Logger<C = ()> {
    fn record_transition(&self, ctx: &C, origin: StateId, ttype: TransitionType, dest: StateId) {}
    fn record_task_status(&self, ctx: &C, region: StateId, origin: StateId, event: TaskResult) {}
    fn record_plan_status(&self, ctx: &C, region: StateId, event: TaskResult) {}
    fn record_method(&self, ctx: &C, state: StateId, method: Method) {}
}

pub(crate) trait RawLogger {
    fn record_transition_raw(&self, ctx: *const (), origin: StateId, ttype: TransitionType, dest: StateId);
    fn record_task_status_raw(&self, ctx: *const (), region: StateId, origin: StateId, event: TaskResult);
    fn record_plan_status_raw(&self, ctx: *const (), region: StateId, event: TaskResult);
    fn record_method_raw(&self, ctx: *const (), state: StateId, method: Method);
}

pub(crate) struct LoggerBridge<C> {
    inner: Box<dyn Logger<C>>,
    context_ptr: *const C,
}

impl<C> LoggerBridge<C> {
    pub fn new(inner: Box<dyn Logger<C>>, context: &C) -> Self {
        Self { inner, context_ptr: context as *const C }
    }
}

impl<C> RawLogger for LoggerBridge<C> {
    fn record_transition_raw(&self, _ctx: *const (), origin: StateId, ttype: TransitionType, dest: StateId) {
        let ctx = unsafe { &*self.context_ptr };
        self.inner.record_transition(ctx, origin, ttype, dest);
    }
    fn record_task_status_raw(&self, _ctx: *const (), region: StateId, origin: StateId, event: TaskResult) {
        let ctx = unsafe { &*self.context_ptr };
        self.inner.record_task_status(ctx, region, origin, event);
    }
    fn record_plan_status_raw(&self, _ctx: *const (), region: StateId, event: TaskResult) {
        let ctx = unsafe { &*self.context_ptr };
        self.inner.record_plan_status(ctx, region, event);
    }
    fn record_method_raw(&self, _ctx: *const (), state: StateId, method: Method) {
        let ctx = unsafe { &*self.context_ptr };
        self.inner.record_method(ctx, state, method);
    }
}

#[macro_export]
macro_rules! log_transition {
    ($logger:expr, $ctx:expr, $origin:expr, $ttype:expr, $dest:expr) => {
        if let Some(ref l) = $logger {
            l.record_transition_raw($ctx, $origin, $ttype, $dest);
        }
    };
}

#[macro_export]
macro_rules! log_task_status {
    ($logger:expr, $ctx:expr, $region:expr, $origin:expr, $event:expr) => {
        if let Some(ref l) = $logger {
            l.record_task_status_raw($ctx, $region, $origin, $event);
        }
    };
}

#[macro_export]
macro_rules! log_plan_status {
    ($logger:expr, $ctx:expr, $region:expr, $event:expr) => {
        if let Some(ref l) = $logger {
            l.record_plan_status_raw($ctx, $region, $event);
        }
    };
}

#[macro_export]
macro_rules! log_method {
    ($logger:expr, $ctx:expr, $state:expr, $method:expr) => {
        if let Some(ref l) = $logger {
            l.record_method_raw($ctx, $state, $method);
        }
    };
}
