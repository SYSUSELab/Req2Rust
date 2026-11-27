use crate::{Rect, WMError, WindowMode, WindowType};
use crate::window_node::WindowNode;
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex, OnceLock, Weak};

pub static MAX_APP_WINDOW_COUNT: AtomicU32 = AtomicU32::new(100);
pub static MAX_MAIN_FLOATING_WINDOW_NUMBER: AtomicU32 = AtomicU32::new(100);

// ---------------------------------------------------------------------------
// MinimizeReason – bitmask enum matching OHOS MinimizeReason
// ---------------------------------------------------------------------------
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MinimizeReason {
    MinimizeButton = 1,
    MinimizeAll = 1 << 1,
    LayoutTile = 1 << 2,
    LayoutCascade = 1 << 3,
    MaxAppCount = 1 << 4,
    SplitReplace = 1 << 5,
    SplitQuit = 1 << 6,
    GestureAnimation = 1 << 7,
    OtherWindow = 1 << 8,
    InvalidModeOrSizeInTile = 1 << 9,
}

impl MinimizeReason {
    pub fn from_bits(bits: u32) -> Option<Self> {
        match bits {
            1 => Some(Self::MinimizeButton),
            2 => Some(Self::MinimizeAll),
            4 => Some(Self::LayoutTile),
            8 => Some(Self::LayoutCascade),
            16 => Some(Self::MaxAppCount),
            32 => Some(Self::SplitReplace),
            64 => Some(Self::SplitQuit),
            128 => Some(Self::GestureAnimation),
            256 => Some(Self::OtherWindow),
            512 => Some(Self::InvalidModeOrSizeInTile),
            _ => None,
        }
    }

    fn is_from_user(&self) -> bool {
        matches!(self, MinimizeReason::MinimizeAll | MinimizeReason::MinimizeButton)
    }
}

// ---------------------------------------------------------------------------
// Backup state per display (mirrors C++ container backup fields)
// ---------------------------------------------------------------------------
#[derive(Debug, Default)]
struct BackupState {
    ids: Vec<u32>,
    modes: HashMap<u32, WindowMode>,
    split_modes: HashSet<WindowMode>,
    divider_rect: Option<crate::Rect>,
}

// ---------------------------------------------------------------------------
// MinimizeApp – global singleton with per‑reason minimizable nodes and
//              per‑display backup state
// ---------------------------------------------------------------------------
pub struct MinimizeApp {
    /// Pending minimizable windows per reason.
    need_minimize: Mutex<HashMap<MinimizeReason, Vec<Weak<Mutex<WindowNode>>>>>,
    /// Controls whether minimizing by OTHER_WINDOW is enabled.
    is_minimized_by_other: Mutex<bool>,
    /// Backup data keyed by display id.
    backup_states: Mutex<HashMap<u64, BackupState>>,
    /// Optional call-back invoked by `execute_minimize_*` to actually minimise
    /// a window.  Signature: (window_id, is_from_user).
    pub minimize_handler: Mutex<Option<Box<dyn Fn(u32, bool) + Send>>>,
}

impl MinimizeApp {
    pub fn new() -> Self {
        Self {
            need_minimize: Mutex::new(HashMap::new()),
            is_minimized_by_other: Mutex::new(true),
            backup_states: Mutex::new(HashMap::new()),
            minimize_handler: Mutex::new(None),
        }
    }

    /// Returns the global singleton.
    pub fn instance() -> &'static Self {
        static INSTANCE: OnceLock<MinimizeApp> = OnceLock::new();
        INSTANCE.get_or_init(MinimizeApp::new)
    }

    // ------------------------------------------------------------------
    // EnableMinimize – is this reason currently active?
    // ------------------------------------------------------------------
    fn enable_minimize(reason: MinimizeReason) -> bool {
        let app = Self::instance();
        let is_from_user = reason.is_from_user();
        if !*app.is_minimized_by_other.lock().unwrap() && !is_from_user {
            return false;
        }
        true
    }

    // ------------------------------------------------------------------
    // AddNeedMinimizeApp – deduplicate & enqueue
    // ------------------------------------------------------------------
    pub fn add_need_minimize_app(node: Arc<Mutex<WindowNode>>, reason: MinimizeReason) {
        if !Self::enable_minimize(reason) {
            return;
        }
        let node_id = {
            node.lock().map(|n| n.id).unwrap_or(0)
        };
        if node_id == 0 {
            eprintln!("[Minimize] add_need_minimize_app failed – node id is 0");
            return;
        }
        let app = Self::instance();
        let mut map = app.need_minimize.lock().unwrap();
        // deduplicate across all reasons
        for (_, nodes) in map.iter() {
            for weak in nodes {
                if let Some(promoted) = weak.upgrade() {
                    if promoted.lock().ok().map(|n| n.id == node_id).unwrap_or(false) {
                        eprintln!("[Minimize] Window {node_id} is already in minimize list");
                        return;
                    }
                }
            }
        }
        println!("[Minimize] Add Window {node_id} to minimize list, reason {:?}", reason);
        map.entry(reason).or_default().push(Arc::downgrade(&node));
    }

    // ------------------------------------------------------------------
    // ExecuteMinimizeAll – drain every reason list
    // ------------------------------------------------------------------
    pub fn execute_minimize_all() {
        let app = Self::instance();
        let mut map = app.need_minimize.lock().unwrap();
        // Take ownership of all nodes so we can release the map lock early.
        let all: HashMap<_, _> = std::mem::take(&mut *map).into_iter().collect();
        drop(map);
        for (reason, nodes) in all {
            let is_from_user = reason.is_from_user();
            println!("[Minimize] ExecuteMinimizeAll with size: {}, reason: {:?}",
                     nodes.len(), reason);
            for weak in nodes {
                let node_id = weak.upgrade()
                    .and_then(|n| Some(n.lock().ok()?.id))
                    .unwrap_or(0);
                if node_id != 0 {
                    Self::call_minimize_handler(node_id, is_from_user);
                }
            }
        }
    }

    // ------------------------------------------------------------------
    // ExecuteMinimizeTargetReasons – drain only specific reasons
    // ------------------------------------------------------------------
    pub fn execute_minimize_target_reasons(reasons: u32) {
        let app = Self::instance();
        let mut map = app.need_minimize.lock().unwrap();
        // collect and clear the wanted reasons
        let mut to_process = Vec::new();
        for (reason, nodes) in map.iter_mut() {
            let bits = *reason as u32;
            if (reasons & bits) != 0 && !nodes.is_empty() {
                let mut taken = std::mem::take(nodes);
                to_process.push((*reason, taken));
            }
        }
        drop(map);

        for (reason, nodes) in to_process {
            let is_from_user = reason.is_from_user();
            println!("[Minimize] ExecuteMinimizeTargetReasons size: {}, reason: {:?}",
                     nodes.len(), reason);
            for weak in nodes {
                let node_id = weak.upgrade()
                    .and_then(|n| Some(n.lock().ok()?.id))
                    .unwrap_or(0);
                if node_id != 0 {
                    Self::call_minimize_handler(node_id, is_from_user);
                }
            }
        }
    }

    fn call_minimize_handler(window_id: u32, is_from_user: bool) {
        let app = Self::instance();
        let handler = app.minimize_handler.lock().unwrap();
        if let Some(ref cb) = *handler {
            cb(window_id, is_from_user);
        } else {
            eprintln!("[Minimize] minimize_handler not set – skipping window {window_id}");
        }
    }

    // ------------------------------------------------------------------
    // MinimizeAppNodeExceptOptions – skip exceptional IDs/modes and
    // non‑main windows; add the rest.
    // ------------------------------------------------------------------
    pub fn minimize_app_node_except_options(
        reason: MinimizeReason,
        main_windows: &[Arc<Mutex<WindowNode>>],
        exceptional_ids: &[u32],
        exceptional_modes: &[WindowMode],
    ) {
        for node_arc in main_windows {
            let (id, ty, mode) = {
                let node = match node_arc.lock() {
                    Ok(n) => n,
                    Err(_) => continue,
                };
                (node.id, node.property.type_, node.property.mode)
            };
            if exceptional_ids.contains(&id)
                || exceptional_modes.contains(&mode)
                || ty != WindowType::AppMain
            {
                continue;
            }
            Self::add_need_minimize_app(node_arc.clone(), reason);
        }
    }

    // ------------------------------------------------------------------
    // MinimizeOldestAppWindow – find the first app main window and
    // schedule it for MAX_APP_COUNT minimization.
    // ------------------------------------------------------------------
    pub fn minimize_oldest_app_window(main_windows: &[Arc<Mutex<WindowNode>>]) {
        for node_arc in main_windows {
            let is_main = node_arc.lock().ok()
                .map(|n| n.property.type_ == WindowType::AppMain)
                .unwrap_or(false);
            if is_main {
                Self::add_need_minimize_app(node_arc.clone(), MinimizeReason::MaxAppCount);
                return;
            }
        }
        eprintln!("no window needs to minimize");
    }

    // ------------------------------------------------------------------
    // MinimizeOldestMainFloatingWindow – if floating window count exceeds
    // limit, enqueue the oldest eligible window (excluding the given id).
    // ------------------------------------------------------------------
    pub fn minimize_oldest_main_floating_window(
        main_windows: &[Arc<Mutex<WindowNode>>],
        exclude_window_id: u32,
        max_floating_number: i32,
    ) {
        if max_floating_number <= 0 {
            return;
        }
        // Count current main floating windows (including the one being added).
        let count = main_windows.iter()
            .filter(|w| {
                w.lock().ok().map_or(false, |n| Self::is_main_floating_window(n.property.type_, n.property.mode))
            })
            .count() as i32;
        if count <= max_floating_number {
            return;
        }
        for node_arc in main_windows {
            let (ty, mode, id) = {
                let node = match node_arc.lock() {
                    Ok(n) => n,
                    Err(_) => continue,
                };
                (node.property.type_, node.property.mode, node.id)
            };
            if id != exclude_window_id && Self::is_main_floating_window(ty, mode) {
                Self::add_need_minimize_app(node_arc.clone(), MinimizeReason::MaxAppCount);
                return;
            }
        }
        eprintln!("[Minimize] no floating window to minimize");
    }

    pub fn is_node_need_minimize_with_reason(node: &crate::window_node::WindowNode, reason: MinimizeReason) -> bool {
        if reason != MinimizeReason::OtherWindow {
            return false;
        }
        node.property.type_ == crate::WindowType::AppMain
    }
    pub fn is_main_floating_window(ty: WindowType, mode: WindowMode) -> bool {
        ty == WindowType::AppMain && (mode == WindowMode::Floating || mode == WindowMode::Pip)
    }
    pub fn backup_all_app_windows(
        display_id: u64,
        main_windows: &[Arc<Mutex<WindowNode>>],
        remove_func: impl Fn(u32),
        ability_background: impl Fn(u32),
        divider_rect: Option<Rect>,
    ) {
        let app = Self::instance();
        // Collect modes, tokens, then call remove_func and ability_background.
        let mut backup = app.backup_states.lock().unwrap();
        let state = backup.entry(display_id).or_default();
        state.ids.clear();
        state.modes.clear();
        state.split_modes.clear();
        state.divider_rect = divider_rect;
        let mut token_map: HashMap<u32, u32> = HashMap::new();
        for node_arc in main_windows.iter() {
            let (id, ty, mode, token) = {
                let node = match node_arc.lock() {
                    Ok(n) => n,
                    Err(_) => continue,
                };
                (node.id, node.property.type_, node.property.mode, node.ability_token.unwrap_or(0))
            };
            if ty != WindowType::AppMain {
                eprintln!("BackupAllAppWindows: not main window {id}");
                continue;
            }
            state.modes.insert(id, mode);
            token_map.insert(id, token);
            if WindowMode::is_split(mode) { // helper we add
                state.split_modes.insert(mode);
            }
        }
        // Now remove windows – must drop backup lock before calling remove_func
        // to avoid deadlock (remove_func may call back into MinimizeApp).
        let ids_to_remove: Vec<u32> = state.modes.keys().cloned().collect();
        drop(backup);

        for id in &ids_to_remove {
            // Notify ability background before removal.
            if let Some(&token) = token_map.get(id) {
                if token != 0 {
                    ability_background(token);
                }
            }
            remove_func(*id);
        }

        // Record the IDs that were backed up.
        let mut backup = app.backup_states.lock().unwrap();
        let state = backup.get_mut(&display_id).unwrap();
        state.ids = ids_to_remove;
    }

    /// Check whether a backup exists for this display.
    pub fn backup_exists(display_id: u64) -> bool {
        let app = Self::instance();
        let backup = app.backup_states.lock().unwrap();
        backup.get(&display_id).map_or(false, |s| !s.ids.is_empty())
    }

    // ------------------------------------------------------------------
    // RestoreAllAppWindows – restore via provided closure.
    // ------------------------------------------------------------------
    pub fn restore_all_app_windows(
        display_id: u64,
        restore_func: impl Fn(u32, WindowMode) -> bool,
        restoring_flag: Option<Arc<AtomicBool>>,
    ) -> Option<Rect> {
        let app = Self::instance();
        let mut backup = app.backup_states.lock().unwrap();
        let state = match backup.get_mut(&display_id) {
            Some(s) => s,
            None => return None,
        };
        let ids = std::mem::take(&mut state.ids);
        let modes = std::mem::take(&mut state.modes);
        let split_modes = std::mem::take(&mut state.split_modes);
        drop(backup);

        let has_both_splits = split_modes.contains(&WindowMode::SplitPrimary)
            && split_modes.contains(&WindowMode::SplitSecondary);
        if has_both_splits {
            if let Some(ref flag) = restoring_flag {
                flag.store(true, Ordering::SeqCst);
            }
        }

        for id in &ids {
            let mode = modes.get(id).copied().unwrap_or(WindowMode::Fullscreen);
            if !restore_func(*id, mode) {
                eprintln!("restore {id} failed");
            } else {
                println!("restore {id}");
            }
        }

        // Clean up divider rects and return them.
        let saved_rect = {
            let mut backup = app.backup_states.lock().unwrap();
            if let Some(state) = backup.get_mut(&display_id) {
                std::mem::take(&mut state.divider_rect)
            } else {
                None
            }
        };

        if has_both_splits {
            if let Some(ref flag) = restoring_flag {
                flag.store(false, Ordering::SeqCst);
            }
        }
        saved_rect
    }

    // ------------------------------------------------------------------
    // ToggleShownStateForAllAppWindows – backup / restore with launcher
    // recent guard.
    //
    // The `above_app_windows` slice is used to check for a full‑screen
    // WINDOW_TYPE_LAUNCHER_RECENT window.
    // ------------------------------------------------------------------
    pub fn toggle_shown_state_for_all_app_windows(
        display_id: u64,
        restore: bool,
        main_windows: &[Arc<Mutex<WindowNode>>],
        above_app_windows: &[Arc<Mutex<WindowNode>>],
        restore_func: impl Fn(u32, WindowMode) -> bool,
        remove_func: impl Fn(u32),
        ability_background: impl Fn(u32),
        restoring_flag: Option<Arc<AtomicBool>>,
        backup_divider_rect: Option<Rect>,
    ) -> (WMError, Option<Rect>) {
        // Launcher recent fullscreen guard – only when restoring.
        if restore {
            for node_arc in above_app_windows {
                let (ty, mode) = {
                    let node = match node_arc.lock() {
                        Ok(n) => n,
                        Err(_) => continue,
                    };
                    (node.property.type_, node.property.mode)
                };
                if ty == WindowType::LauncherRecent
                    && mode == WindowMode::Fullscreen
                {
                    return (WMError::DoNothing, None);
                }
            }
        }

        if !restore && main_windows.is_empty() && Self::backup_exists(display_id) {
            // stale backup – clear
            let app = Self::instance();
            let mut backup = app.backup_states.lock().unwrap();
            backup.remove(&display_id);
        }

        let restored_divider_rect;

        if !restore && !main_windows.is_empty() && !Self::backup_exists(display_id) {
            println!("backup");
            Self::backup_all_app_windows(display_id, main_windows, remove_func, ability_background, backup_divider_rect);
            restored_divider_rect = None;
        } else if restore && Self::backup_exists(display_id) {
            println!("restore");
            restored_divider_rect = Self::restore_all_app_windows(display_id, restore_func, restoring_flag);
        } else {
            println!("do nothing because shown app windows is empty or backup windows is empty.");
            restored_divider_rect = None;
        }
        (WMError::OK, restored_divider_rect)
    }

    // ------------------------------------------------------------------
    // group.requires_main_window_id – utility used by grouping operations.
    // ------------------------------------------------------------------
    pub fn require_main_window_id(node_id: u32, maybe_node: Option<&WindowNode>) -> WMError {
        match maybe_node {
            Some(node) if node.property.type_ == WindowType::AppMain => WMError::OK,
            _ => {
                eprintln!("window {node_id} is not main window");
                WMError::InvalidParam
            }
        }
    }

    /// Stub for creating a group. Enforces that the group leader is a main window.
    pub fn create_group(group_id: u32, main_window_id: u32, node_opt: Option<&WindowNode>) -> WMError {
        Self::require_main_window_id(main_window_id, node_opt)
    }

    /// Set the handler that actually minimises a window (called from `execute_*`).
    pub fn set_minimize_handler(handler: Box<dyn Fn(u32, bool) + Send>) {
        let app = Self::instance();
        *app.minimize_handler.lock().unwrap() = Some(handler);
    }

    /// Control whether minimisation by OTHER_WINDOW is enabled (used for config).
    pub fn set_minimized_by_other_config(val: bool) {
        let app = Self::instance();
        *app.is_minimized_by_other.lock().unwrap() = val;
    }

    /// Recover a node from the minimize list (LayoutTile reason) for tile recovery.
    pub fn get_recoverd_node_from_minimize_list() -> Option<Arc<Mutex<WindowNode>>> {
        let app = Self::instance();
        let mut map = app.need_minimize.lock().unwrap();
        if let Some(nodes) = map.get_mut(&MinimizeReason::LayoutTile) {
            while let Some(weak) = nodes.pop() {
                if let Some(arc) = weak.upgrade() {
                    return Some(arc);
                }
            }
        }
        None
    }
}

// ---------------------------------------------------------------------------
// Helper extension for WindowMode – is this a split mode?
// ---------------------------------------------------------------------------
impl WindowMode {
    pub fn is_split(mode: WindowMode) -> bool {
        matches!(mode, WindowMode::SplitPrimary | WindowMode::SplitSecondary)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};

    /// Create a minimal WindowNode for testing.
    fn create_node(id: u32, ty: WindowType, mode: WindowMode) -> Arc<Mutex<WindowNode>> {
        let property = crate::WindowProperty::new(ty, mode);
        let node = WindowNode::new(id, property);
        Arc::new(Mutex::new(node))
    }

    #[test]
    fn test_exceptional_window_ids_omitted() {
        let w1 = create_node(1, WindowType::AppMain, WindowMode::Fullscreen);
        let w2 = create_node(2, WindowType::AppMain, WindowMode::Floating);
        let w3 = create_node(3, WindowType::AppMain, WindowMode::Fullscreen);
        let main_windows = vec![w1.clone(), w2.clone(), w3.clone()];

        let app = MinimizeApp::instance();
        app.need_minimize.lock().unwrap().clear();

        MinimizeApp::minimize_app_node_except_options(
            MinimizeReason::OtherWindow,
            &main_windows,
            &[1],
            &[WindowMode::Floating],
        );

        let map = app.need_minimize.lock().unwrap();
        let list = map.get(&MinimizeReason::OtherWindow).expect("other window list missing");
        assert_eq!(list.len(), 1, "only one window should be added (id=3)");
        let promoted = list[0].upgrade().unwrap();
        let node = promoted.lock().unwrap();
        assert_eq!(node.id, 3);
    }

    #[test]
    fn test_quota_enforcement_minimizes_oldest_app_window() {
        let w1 = create_node(10, WindowType::AppMain, WindowMode::Fullscreen);
        let w2 = create_node(20, WindowType::AppMain, WindowMode::Fullscreen);
        let main_windows = vec![w1.clone(), w2.clone()];
        let app = MinimizeApp::instance();
        app.need_minimize.lock().unwrap().clear();

        MinimizeApp::minimize_oldest_app_window(&main_windows);

        let map = app.need_minimize.lock().unwrap();
        let list = map.get(&MinimizeReason::MaxAppCount).expect("max app count list missing");
        assert_eq!(list.len(), 1);
        let promoted = list[0].upgrade().unwrap();
        let node = promoted.lock().unwrap();
        assert_eq!(node.id, 10); // oldest
    }

    #[test]
    fn test_quota_enforcement_oldest_floating_window() {
        let w1 = create_node(100, WindowType::AppMain, WindowMode::Floating);
        let w2 = create_node(200, WindowType::AppMain, WindowMode::Floating);
        let main_windows = vec![w1.clone(), w2.clone()];
        let app = MinimizeApp::instance();
        app.need_minimize.lock().unwrap().clear();

        // max_floating_number = 1, count = 2 -> exceed, exclude 200 -> oldest 100.
        MinimizeApp::minimize_oldest_main_floating_window(&main_windows, 200, 1);
        let map = app.need_minimize.lock().unwrap();
        let list = map.get(&MinimizeReason::MaxAppCount).expect("max app count list missing");
        assert_eq!(list.len(), 1);
        let promoted = list[0].upgrade().unwrap();
        let node = promoted.lock().unwrap();
        assert_eq!(node.id, 100);
    }

    #[test]
    fn test_backup_restore_preserves_modes() {
        let app = MinimizeApp::instance();
        app.backup_states.lock().unwrap().clear();

        let w1 = create_node(11, WindowType::AppMain, WindowMode::Fullscreen);
        let w2 = create_node(12, WindowType::AppMain, WindowMode::SplitPrimary);
        let main_windows = vec![w1.clone(), w2.clone()];

        let mut removed_ids = Vec::new();
        let remove_func = |id: u32| {
            removed_ids.push(id);
        };

        MinimizeApp::backup_all_app_windows(0, &main_windows, remove_func, |_token| {}, None);

        let backup = app.backup_states.lock().unwrap();
        let state = backup.get(&0).expect("backup state missing");
        assert!(removed_ids.contains(&11));
        assert!(removed_ids.contains(&12));
        assert_eq!(state.modes.get(&11), Some(&WindowMode::Fullscreen));
        assert_eq!(state.modes.get(&12), Some(&WindowMode::SplitPrimary));

        drop(backup);

        let mut restored_ids = Vec::new();
        let restore_func = |id: u32, mode: WindowMode| {
            restored_ids.push((id, mode));
            true
        };
        MinimizeApp::restore_all_app_windows(0, restore_func, None);

        assert!(restored_ids.contains(&(11, WindowMode::Fullscreen)));
        assert!(restored_ids.contains(&(12, WindowMode::SplitPrimary)));
        let backup = app.backup_states.lock().unwrap();
        assert!(!backup.contains_key(&0) || backup.get(&0).unwrap().ids.is_empty());
    }

    #[test]
    fn test_toggle_with_launcher_guard_returns_do_nothing() {
        let launcher = create_node(999, WindowType::LauncherRecent, WindowMode::Fullscreen);
        let above_windows = vec![launcher.clone()];
        let main_windows: Vec<Arc<Mutex<WindowNode>>> = vec![];

        let app = MinimizeApp::instance();
        app.backup_states.lock().unwrap().clear();

        let result = MinimizeApp::toggle_shown_state_for_all_app_windows(
            0,
            true, // restore
            &main_windows,
            &above_windows,
            |_, _| true,
            |_| {},
            |_| {},
            None,
        );
        assert_eq!(result.0, WMError::DoNothing);
    }

    #[test]
    fn test_require_main_window_id_rejects_sub_windows() {
        let node = create_node(500, WindowType::AppSub, WindowMode::Fullscreen);
        let guard = node.lock().unwrap();
        let result = MinimizeApp::require_main_window_id(500, Some(&*guard));
        assert_eq!(result, WMError::InvalidParam);

        let node2 = create_node(501, WindowType::AppMain, WindowMode::Fullscreen);
        let guard2 = node2.lock().unwrap();
        let result2 = MinimizeApp::require_main_window_id(501, Some(&*guard2));
        assert_eq!(result2, WMError::OK);
    }
}
