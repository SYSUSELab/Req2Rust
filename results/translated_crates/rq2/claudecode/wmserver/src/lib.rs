//! wmserver - OHOS Window Manager Service (Rust translation)
//!
//! This crate provides the core window management functionality translated
//! from the OHOS `foundation/window/window_manager/wmserver` C++ module.
//!
//! The module handles:
//! - Window lifecycle management (create, destroy, show, hide)
//! - Window tree management across displays and screen groups
//! - Z-order and layout policy management (cascade, tile)
//! - Split-screen window pairing
//! - Avoid area calculation (system bars, keyboard)
//! - Multi-display support
//! - Window animations and effects
//! - IPC interfaces (stub/proxy patterns)
//! - Snapshot capture
//! - Input window monitoring
//! - Accessibility window info
//! - Drag and move operations
//! - Display zoom control
//! - Starting window (splash screen) support

pub mod accessibility_connection;
pub mod animation_config;
pub mod avoid_area_controller;
pub mod display_group_controller;
pub mod display_group_info;
pub mod display_zoom_controller;
pub mod drag_controller;
pub mod freeze_controller;
pub mod input_window_monitor;
pub mod memory_guard;
pub mod minimize_app;
pub mod mock_session_manager_service;
pub mod remote_animation;
pub mod snapshot;
pub mod starting_window;
pub mod types;
pub mod utils;
pub mod window_common_event;
pub mod window_controller;
pub mod window_dumper;
pub mod window_inner_manager;
pub mod window_layout_policy;
pub mod window_layout_policy_cascade;
pub mod window_layout_policy_tile;
pub mod window_manager_agent_controller;
pub mod window_manager_config;
pub mod window_manager_service;
pub mod window_node;
pub mod window_node_container;
pub mod window_node_state_machine;
pub mod window_pair;
pub mod window_property;
pub mod window_root;
pub mod window_system_effect;
pub mod window_zorder_policy;
pub mod zidl;

// Re-export commonly used types
pub use types::*;
pub use window_manager_service::WindowManagerService;
pub use window_node::WindowNode;
pub use window_node_container::WindowNodeContainer;
pub use window_property::WindowProperty;
pub use window_root::WindowRoot;
pub use window_controller::WindowController;
