// agent.rs – WindowManagerAgentController and global instance
// Re-exports necessary types from crate for ease of use.

pub use crate::VisibilityState;
pub use crate::SystemBarRegionTint;
pub use crate::WindowVisibilityInfo;
pub use crate::AgentType;
pub use crate::Agent;

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, OnceLock};

// --------------------------------------------------------------------
// Global singleton of the agent controller
// --------------------------------------------------------------------
static AGENT_CONTROLLER: OnceLock<Arc<Mutex<WindowManagerAgentController>>> = OnceLock::new();

pub fn get_agent_controller_instance() -> Arc<Mutex<WindowManagerAgentController>> {
    AGENT_CONTROLLER
        .get_or_init(|| Arc::new(Mutex::new(WindowManagerAgentController::new())))
        .clone()
}

// --------------------------------------------------------------------
// Agent controller implementation
// --------------------------------------------------------------------

struct AgentEntry(Box<dyn crate::Agent>);

impl std::ops::Deref for AgentEntry {
    type Target = dyn crate::Agent;
    fn deref(&self) -> &Self::Target {
        &*self.0
    }
}

impl std::cmp::PartialEq for AgentEntry {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(
            &*self.0 as *const dyn crate::Agent as *const (),
            &*other.0 as *const dyn crate::Agent as *const (),
        )
    }
}

impl std::cmp::Eq for AgentEntry {}

impl std::hash::Hash for AgentEntry {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        std::hash::Hash::hash(&(&*self.0 as *const dyn crate::Agent as *const ()), state);
    }
}

pub struct WindowManagerAgentController {
    agents: HashMap<crate::AgentType, HashSet<AgentEntry>>,
}

impl WindowManagerAgentController {
    pub fn new() -> Self {
        WindowManagerAgentController {
            agents: HashMap::new(),
        }
    }

    pub fn register_agent(&mut self, agent_type: crate::AgentType, agent: Option<Box<dyn crate::Agent>>) -> crate::WMError {
        let agent = match agent {
            Some(a) => a,
            None => return crate::WMError::NullPtr,
        };
        let entry = AgentEntry(agent);
        self.agents.entry(agent_type).or_default().insert(entry);
        crate::WMError::OK
    }

    pub fn unregister_agent(&mut self, agent_type: crate::AgentType, agent: Option<Box<dyn crate::Agent>>) -> crate::WMError {
        let agent = match agent {
            Some(a) => a,
            None => return crate::WMError::NullPtr,
        };
        if let Some(agents) = self.agents.get_mut(&agent_type) {
            let target_ptr = &*agent as *const dyn crate::Agent as *const ();
            agents.retain(|a| !std::ptr::eq(&*a.0 as *const dyn crate::Agent as *const (), target_ptr));
        }
        crate::WMError::OK
    }

    pub fn update_system_bar_region_tints(&self, display_id: u64, tints: &[crate::SystemBarRegionTint]) -> crate::WMError {
        if tints.is_empty() {
            return crate::WMError::OK;
        }
        if let Some(agents) = self.agents.get(&crate::AgentType::SystemBar) {
            for agent in agents.iter() {
                agent.update_system_bar_region_tints(display_id, tints);
            }
        }
        crate::WMError::OK
    }

    pub fn update_window_visibility_info(&self, infos: &[crate::WindowVisibilityInfo]) -> crate::WMError {
        if infos.is_empty() {
            return crate::WMError::OK;
        }
        if let Some(agents) = self.agents.get(&crate::AgentType::WindowVisibility) {
            for agent in agents.iter() {
                agent.update_window_visibility_info(infos);
            }
        }
        crate::WMError::OK
    }

    pub fn update_camera_float_window_status(&self, access_token_id: u32, is_showing: bool) -> crate::WMError {
        if let Some(agents) = self.agents.get(&crate::AgentType::CameraFloat) {
            for agent in agents.iter() {
                agent.update_camera_float_window_status(access_token_id, is_showing);
            }
        }
        crate::WMError::OK
    }

    pub fn notify_accessibility_window_info(&self, infos: &[crate::AccessibilityWindowInfo], update_type: i32) -> crate::WMError {
        if let Some(agents) = self.agents.get(&crate::AgentType::Accessibility) {
            for agent in agents.iter() {
                agent.notify_accessibility_window_info(infos, update_type);
            }
        }
        crate::WMError::OK
    }

    pub fn notify_focus_change(&self, info: &crate::FocusChangeInfo) -> crate::WMError {
        if let Some(agents) = self.agents.get(&crate::AgentType::Focus) {
            for agent in agents.iter() {
                agent.update_focus_change_info(info);
            }
        }
        crate::WMError::OK
    }

    pub fn notify_client_rect_update(&self, window_id: u32, rect: crate::Rect, safe_rect: crate::Rect) {
        // This stub previously logged; now delegates to the token adapter
        // which performs the actual IPC if a token is registered.
        let occupied_rect = crate::Rect::new(0, 0, 0, 0);
        crate::token_adapter::update_occupied_area_and_rect(window_id, rect, occupied_rect, safe_rect.height);
    }
}

// Old stub for `update_private_state_and_notify` used by window_controller.rs
pub(crate) fn update_private_state_and_notify(window_id: u32) {
    eprintln!("update_private_state_and_notify called for window {window_id}");
}
