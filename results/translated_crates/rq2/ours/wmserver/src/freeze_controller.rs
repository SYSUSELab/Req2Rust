use crate::*;
use crate::window_node::{WindowNode, WindowState, WindowRoot};
use crate::snapshot;
use crate::SurfaceNodeHandle;

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::sync::atomic::{AtomicU32, AtomicU64};

pub struct FreezeController {
    cover_window_map: Mutex<HashMap<u64, Option<Arc<Mutex<WindowNode>>>>>,
    default_display_rect: Rect,
    next_node_id: AtomicU32,
    next_surface_id: AtomicU64,
    root: Arc<Mutex<WindowRoot>>,
}

impl FreezeController {
    pub fn new(default_display_rect: Rect, root: Arc<Mutex<WindowRoot>>) -> Self {
        FreezeController {
            cover_window_map: Mutex::new(HashMap::new()),
            default_display_rect,
            next_node_id: AtomicU32::new(u32::MAX / 2),
            next_surface_id: AtomicU64::new(1),
            root,
        }
    }

    /// Always creates a full‑screen cover window for the given display, shows it,
    /// captures a snapshot and draws it on the surface. Returns true on success.
    pub fn freeze_display(&self, display_id: u64) -> bool {
        // 1. Create cover window node with a real surface node handle.
        let id = self.next_node_id.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let surface_id = self.next_surface_id.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let mut property = WindowProperty::new(WindowType::FreezeDisplay, WindowMode::Unspecified);
        property.rect = self.default_display_rect;
        let mut node = WindowNode::new(id, property);
        node.surface_node = Some(SurfaceNodeHandle::new(surface_id));
        node.display_id = display_id;
        let window_node = Arc::new(Mutex::new(node));

        // Add to window root
        {
            let mut root_guard = self.root.lock().unwrap();
            if root_guard.add_node(window_node.clone(), display_id) != WMError::OK {
                return false;
            }
            {
                let mut node_guard = window_node.lock().unwrap();
                node_guard.visibility_state = crate::window_node::LocalVisibilityState::Shown;
                node_guard.state = WindowState::Shown;
                if let Some(ref surf) = node_guard.surface_node {
                    surf.set_visible(true);
                }
            }
        }

        // Store in map immediately (as C++ CreateCoverWindow does)
        {
            let mut map = self.cover_window_map.lock().unwrap();
            map.insert(display_id, Some(window_node.clone()));
        }

        // 2. Capture display snapshot
        let pixel_map = self.capture_snapshot(display_id, &window_node);
        match pixel_map {
            Some(ref pm) => {
                if !self.draw_image(&window_node, pm) {
                    return false;
                }
                {
                    let node_guard = window_node.lock().unwrap();
                    if let Some(ref surf) = node_guard.surface_node {
                        surf.commit();
                    }
                }
            }
            None => return false,
        }



        true
    }

    /// Destroys the cover window for the given display using the window root if available.
    /// Returns true on success. The map entry is NOT erased after destruction (matching C++).
    pub fn unfreeze_display(&self, display_id: u64) -> bool {
        let mut map = self.cover_window_map.lock().unwrap();
        let entry = match map.get_mut(&display_id) {
            Some(e) => e,
            None => return false,
        };
        let window = match entry {
            Some(w) => w,
            None => return false,
        };
        let window_id = window.lock().unwrap().id;

        {
            let mut root_guard = self.root.lock().unwrap();
            if root_guard.destroy_window(window_id, true) != WMError::OK {
                return false;
            }
        }

        // Do NOT set entry to None; keep the (now destroyed/hidden) reference to match C++.
        true
    }

    fn capture_snapshot(&self, _display_id: u64, window_node: &Arc<Mutex<WindowNode>>) -> Option<crate::PixelMap> {
        let node = window_node.lock().unwrap();
        if let Some(ref surface_node) = node.surface_node {
            let rect = node.property.rect;
            snapshot::capture_window_snapshot(surface_node, rect)
        } else {
            None
        }
    }

    fn draw_image(&self, window_node: &Arc<Mutex<WindowNode>>, pixel_map: &crate::PixelMap) -> bool {
        let node = window_node.lock().unwrap();
        if let Some(ref surface_node) = node.surface_node {
            surface_node.set_pixel_map(pixel_map);
            true
        } else {
            false
        }
    }

    fn fill_surface_black(&self, window_node: &Arc<Mutex<WindowNode>>) {
        let node = window_node.lock().unwrap();
        if let Some(ref surface_node) = node.surface_node {
            surface_node.set_background_color(0xFF000000); // black with full alpha
        } else {
            eprintln!("fill_surface_black: no surface node to fill");
        }
    }
}
