// Copyright (c) 2024-2025 Huawei Device Co., Ltd.
// Translated from: utils/event_handler_factory.h / event_handler_factory.cpp
//
// EventHandlerFactory singleton - creates and manages event handlers for async task posting.

use std::sync::{Arc, Mutex, atomic::{AtomicBool, Ordering}};

use log::{info, warn, error, debug};
use once_cell::sync::OnceCell;

use crate::common::errors::{DpError, DpResult};

/// Trait for event handlers (replaces OHOS AppExecFwk::EventHandler).
/// Provides methods for posting tasks to a thread pool.
pub trait EventHandlerTrait: Send + Sync {
    /// Post a task to be executed after a delay (in milliseconds).
    fn post_task(&self, task: Box<dyn FnOnce() + Send + 'static>, task_id: &str, delay_ms: u64);

    /// Remove a pending task by its ID.
    fn remove_task(&self, task_id: &str);

    /// Post a task for immediate execution. Returns true if posted successfully.
    fn post_task_immediate(&self, task: Box<dyn FnOnce() + Send + 'static>) -> bool;
}

/// Default event handler implementation using std::thread::spawn.
struct DefaultEventHandler;

impl EventHandlerTrait for DefaultEventHandler {
    fn post_task(&self, task: Box<dyn FnOnce() + Send + 'static>, task_id: &str, delay_ms: u64) {
        let task_id_owned = task_id.to_string();
        debug!("PostTask: taskId={}, delayMs={}", task_id_owned, delay_ms);
        if delay_ms > 0 {
            std::thread::spawn(move || {
                std::thread::sleep(std::time::Duration::from_millis(delay_ms));
                task();
            });
        } else {
            std::thread::spawn(task);
        }
    }

    fn remove_task(&self, task_id: &str) {
        debug!("RemoveTask: taskId={}", task_id);
        // In full OHOS implementation, this would cancel a scheduled task.
        // For the default impl, we cannot cancel already-spawned threads.
    }

    fn post_task_immediate(&self, task: Box<dyn FnOnce() + Send + 'static>) -> bool {
        debug!("PostTaskImmediate");
        std::thread::spawn(task);
        true
    }
}

/// EventHandlerFactory singleton - creates and manages event handlers.
pub struct EventHandlerFactory {
    event_handler: Mutex<Option<Arc<dyn EventHandlerTrait>>>,
}

static INSTANCE: OnceCell<EventHandlerFactory> = OnceCell::new();

impl EventHandlerFactory {
    pub fn instance() -> &'static EventHandlerFactory {
        INSTANCE.get_or_init(|| EventHandlerFactory::new())
    }

    pub fn new() -> Self {
        EventHandlerFactory {
            event_handler: Mutex::new(None),
        }
    }

    /// Initialize the event handler factory. Creates the default event handler.
    pub fn init(&self) -> DpResult<()> {
        info!("call!");
        let mut handler_guard = self.event_handler.lock().unwrap();
        if handler_guard.is_some() {
            return Ok(());
        }
        // In OHOS: creates EventRunner::Create(DP_HANDLER) and EventHandler
        let handler: Arc<dyn EventHandlerTrait> = Arc::new(DefaultEventHandler);
        *handler_guard = Some(handler);
        Ok(())
    }

    /// Uninitialize the event handler factory.
    pub fn uninit(&self) -> DpResult<()> {
        info!("UnInit");
        let mut handler_guard = self.event_handler.lock().unwrap();
        if let Some(ref _handler) = *handler_guard {
            // In OHOS: handler->RemoveAllEvents()
            *handler_guard = None;
        }
        Ok(())
    }

    /// Get the current event handler. Returns None if not initialized.
    pub fn get_event_handler(&self) -> Option<Arc<dyn EventHandlerTrait>> {
        debug!("call!");
        self.event_handler.lock().unwrap().clone()
    }
}
