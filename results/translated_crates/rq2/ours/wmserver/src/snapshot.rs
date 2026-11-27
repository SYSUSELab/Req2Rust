use crate::render_service_adapter::capture_snapshot;

use std::collections::HashMap;
use std::sync::{Arc, Mutex, mpsc, OnceLock};
use std::thread;
use std::time::Duration;

use crate::window_node::WindowRoot;
use crate::{SurfaceNodeHandle, PixelMap, Rect};
use crate::agent::VisibilityState;

/// Defines how to capture surface content into a PixelMap.
pub trait SurfaceCapture: Send + Sync + 'static {
    fn capture(&self, node: &SurfaceNodeHandle, _rect: Rect) -> Option<PixelMap>;
}

/// Real capture implementation that calls the RS surface snapshot API via FFI.
pub struct RealSurfaceCapture;

impl SurfaceCapture for RealSurfaceCapture {
    fn capture(&self, node: &SurfaceNodeHandle, _rect: Rect) -> Option<PixelMap> {
        // Use the node id to capture the surface.
        // The timeout is fixed at 300ms; rect is ignored because the RS capture
        // respects occlusion and returns only the visible content.
        capture_snapshot(node.node_id(), 300)
    }
}

static CAPTURE_IMPL: OnceLock<Arc<dyn SurfaceCapture>> = OnceLock::new();

/// Replace the global surface capture implementation.
/// Returns Err if already set; can only be called once.
pub fn set_surface_capture(capture: Arc<dyn SurfaceCapture>) -> Result<(), String> {
    CAPTURE_IMPL.set(capture).map_err(|_| "surface capture already set".to_string())
}

fn get_capture_impl() -> Arc<dyn SurfaceCapture> {
    CAPTURE_IMPL
        .get_or_init(|| Arc::new(RealSurfaceCapture))
        .clone()
}

/// Synchronous capture using the currently installed SurfaceCapture.
pub fn get_surface_snapshot(
    node: &SurfaceNodeHandle,
    _timeout_ms: i32,
    rect: Rect,
) -> Option<PixelMap> {
    get_capture_impl().capture(node, rect)
}

/// Capture a display snapshot for the given surface node (used by freeze).
pub fn capture_window_snapshot(node: &SurfaceNodeHandle, rect: Rect) -> Option<PixelMap> {
    get_capture_impl().capture(node, rect)
}

/// Future-based asynchronous capture with timeout.
pub struct SurfaceCaptureFuture {
    rx: mpsc::Receiver<Option<PixelMap>>,
}

impl SurfaceCaptureFuture {
    /// Spawn a thread that calls the global capture and sends the result.
    pub fn new(node: SurfaceNodeHandle, rect: Rect) -> Self {
        let (tx, rx) = mpsc::channel();
        let capture_impl = get_capture_impl();
        thread::spawn(move || {
            let pm = capture_impl.capture(&node, rect);
            let _ = tx.send(pm);
        });
        SurfaceCaptureFuture { rx }
    }

    /// Wait for the capture result, returning None if timeout_ms is exceeded.
    pub fn get_result(self, timeout_ms: u64) -> Option<PixelMap> {
        match self.rx.recv_timeout(Duration::from_millis(timeout_ms)) {
            Ok(pm_option) => pm_option,
            _ => None,
        }
    }
}

/// Controller that provides snapshot functionality per-ability-token.
/// It maintains an internal cache of recently taken snapshots (keyed by window ID).
pub struct SnapshotController {
    root: Arc<Mutex<WindowRoot>>,
    cached_snapshots: Mutex<HashMap<u32, PixelMap>>,
}

impl SnapshotController {
    pub fn new(root: Arc<Mutex<WindowRoot>>) -> Self {
        SnapshotController {
            root,
            cached_snapshots: Mutex::new(HashMap::new()),
        }
    }

    /// Store a pre-captured snapshot for the window identified by `token`.
    /// The snapshot will be returned on the next call to `get_snapshot` for the same window.
    pub fn set_snapshot(&self, token: u32, pixel_map: PixelMap) {
        let root = self.root.lock().unwrap();
        // Find window id by token
        let node_id = {
            let found = root.window_map.iter().find_map(|(&id, node_arc)| {
                let node = node_arc.lock().unwrap();
                if node.property.token == Some(token) {
                    Some(id)
                } else {
                    None
                }
            });
            found
        };
        drop(root);
        if let Some(node_id) = node_id {
            let mut cache = self.cached_snapshots.lock().unwrap();
            cache.insert(node_id, pixel_map);
        }
    }

    /// Retrieve a snapshot for the window identified by the given ability token.
    /// Returns `Some(PixelMap)` on success, or `None` on error or timeout.
    /// Uses the cached snapshot if available; otherwise performs an async capture
    /// with a 300ms timeout via `SurfaceCaptureFuture`.
    pub fn get_snapshot(&self, token: u32) -> Option<PixelMap> {
        // Validate token (0 is invalid)
        if token == 0 {
            return None;
        }

        // Obtain surface node and window rect under the root lock; check cache.
        let (surface_node, rect) = {
            let root = self.root.lock().unwrap();
            // Find window node by ability token
            let target_node_opt = root.window_map.iter().find_map(|(&_id, node_arc)| {
                let node = node_arc.lock().unwrap();
                if node.property.token == Some(token) {
                    Some(node_arc.clone())
                } else {
                    None
                }
            });
            if target_node_opt.is_none() {
                return None;
            }
            let target_node_arc = target_node_opt.unwrap();
            let node = target_node_arc.lock().unwrap();
            let node_id = node.id;

            // Check internal cache first
            let mut cache = self.cached_snapshots.lock().unwrap();
            if let Some(cached) = cache.remove(&node_id) {
                return Some(cached);
            }

            // No cache – obtain surface node and window rect for external capture
            let surface_node = if node.surface_node.is_some() && node.first_frame_available {
                node.surface_node.clone()
            } else {
                node.starting_win_surface_node.clone()
            };
            let rect = node.property.rect;

            (surface_node, rect)
        };

        // If we have a surface node, perform a future-based capture with timeout
        if let Some(surface_node) = surface_node {
            let future = SurfaceCaptureFuture::new(surface_node, rect);
            return future.get_result(300);
        }

        None
    }

    /// Snapshot by window ID (used by `WindowController::GetSnapshot`).
    /// Looks up the window, then performs future-based capture with timeout.
    pub fn get_snapshot_by_window_id(
        root: &Arc<Mutex<WindowRoot>>,
        window_id: u32,
    ) -> Option<PixelMap> {
        // Look up window node
        let root_guard = root.lock().unwrap();
        let node_arc = root_guard.window_map.get(&window_id).cloned()?;
        let (surface_node, rect) = {
            let node = node_arc.lock().unwrap();
            (node.surface_node.clone(), node.property.rect)
        };
        drop(root_guard);

        if let Some(surface_node) = surface_node {
            let future = SurfaceCaptureFuture::new(surface_node, rect);
            return future.get_result(300);
        }
        None
    }
}
