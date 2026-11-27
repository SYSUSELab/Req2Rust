use crate::constants::{
    MAX_CREATE_NUM_PERSECOND, MAX_UPDATE_NUM_PERSECOND,
    MAX_CREATE_NUM_PERSECOND_PERAPP, MAX_UPDATE_NUM_PERSECOND_PERAPP,
};
use crate::error::{AnsError, AnsResult};
use crate::record::NotificationRecord;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Flow control threshold configuration
/// Matching OHOS Notification::FlowControlThreshold
#[derive(Debug, Clone)]
pub struct FlowControlThreshold {
    pub max_create_num_per_second: u32,
    pub max_update_num_per_second: u32,
    pub max_create_num_per_second_per_app: u32,
    pub max_update_num_per_second_per_app: u32,
}

impl Default for FlowControlThreshold {
    fn default() -> Self {
        FlowControlThreshold {
            max_create_num_per_second: MAX_CREATE_NUM_PERSECOND,
            max_update_num_per_second: MAX_UPDATE_NUM_PERSECOND,
            max_create_num_per_second_per_app: MAX_CREATE_NUM_PERSECOND_PERAPP,
            max_update_num_per_second_per_app: MAX_UPDATE_NUM_PERSECOND_PERAPP,
        }
    }
}

/// Flow control scene types
/// Matching OHOS FlowControlSceneType enum
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FlowControlSceneType {
    GlobalSystemNormalCreate,
    GlobalSystemNormalUpdate,
    GlobalSystemLiveViewCreate,
    GlobalSystemLiveViewUpdate,
    GlobalThirdPartyNormalCreate,
    GlobalThirdPartyNormalUpdate,
    GlobalThirdPartyLiveViewCreate,
    GlobalThirdPartyLiveViewUpdate,
    CallerSystemNormalCreate,
    CallerSystemNormalUpdate,
    CallerSystemLiveViewCreate,
    CallerSystemLiveViewUpdate,
    CallerThirdPartyNormalCreate,
    CallerThirdPartyNormalUpdate,
    CallerThirdPartyLiveViewCreate,
    CallerThirdPartyLiveViewUpdate,
}

/// Global flow controller - rate limits across all apps
/// Matching OHOS Notification::GlobalFlowController
pub struct GlobalFlowController {
    threshold: u32,
    timestamps: parking_lot::Mutex<Vec<Instant>>,
}

impl GlobalFlowController {
    pub fn new(threshold: u32) -> Self {
        GlobalFlowController {
            threshold,
            timestamps: parking_lot::Mutex::new(Vec::new()),
        }
    }

    /// Check if the operation should be allowed (flow control check)
    pub fn flow_control(&self, _record: &NotificationRecord, now: Instant) -> AnsResult<()> {
        let mut timestamps = self.timestamps.lock();

        // Remove expired timestamps (older than 1 second)
        let cutoff = now - Duration::from_secs(1);
        timestamps.retain(|t| *t > cutoff);

        if timestamps.len() >= self.threshold as usize {
            log::warn!(
                "Global flow control limit reached: threshold={}, count={}",
                self.threshold,
                timestamps.len()
            );
            return Err(AnsError::FlowControl);
        }

        Ok(())
    }

    /// Record a timestamp for flow control tracking
    pub fn record_timestamp(&self, now: Instant) {
        let mut timestamps = self.timestamps.lock();

        // Clean expired first
        let cutoff = now - Duration::from_secs(1);
        timestamps.retain(|t| *t > cutoff);

        timestamps.push(now);
    }
}

/// Caller flow controller - rate limits per app
/// Matching OHOS Notification::CallerFlowController
pub struct CallerFlowController {
    threshold: u32,
    caller_mapper: parking_lot::Mutex<HashMap<i32, Vec<Instant>>>,
}

impl CallerFlowController {
    pub fn new(threshold: u32) -> Self {
        CallerFlowController {
            threshold,
            caller_mapper: parking_lot::Mutex::new(HashMap::new()),
        }
    }

    /// Check flow control for a specific caller uid
    pub fn flow_control(
        &self,
        _record: &NotificationRecord,
        calling_uid: i32,
        now: Instant,
    ) -> AnsResult<()> {
        let mut mapper = self.caller_mapper.lock();

        let timestamps = mapper.entry(calling_uid).or_insert_with(Vec::new);

        // Remove expired timestamps
        let cutoff = now - Duration::from_secs(1);
        timestamps.retain(|t| *t > cutoff);

        if timestamps.len() >= self.threshold as usize {
            log::warn!(
                "Caller flow control limit reached for uid={}: threshold={}, count={}",
                calling_uid,
                self.threshold,
                timestamps.len()
            );
            return Err(AnsError::FlowControl);
        }

        Ok(())
    }

    /// Record a timestamp for a specific caller
    pub fn record_timestamp(
        &self,
        _record: &NotificationRecord,
        calling_uid: i32,
        now: Instant,
    ) {
        let mut mapper = self.caller_mapper.lock();

        let timestamps = mapper.entry(calling_uid).or_insert_with(Vec::new);

        let cutoff = now - Duration::from_secs(1);
        timestamps.retain(|t| *t > cutoff);

        timestamps.push(now);
    }

    /// Remove expired entries from the mapper
    pub fn remove_expired(&self, now: Instant) {
        let mut mapper = self.caller_mapper.lock();
        let cutoff = now - Duration::from_secs(10); // Keep entries for 10 seconds
        mapper.retain(|_, timestamps| {
            timestamps.retain(|t| *t > cutoff);
            !timestamps.is_empty()
        });
    }
}

/// Flow control service - main entry point
/// Matching OHOS Notification::FlowControlService
pub struct FlowControlService {
    threshold: FlowControlThreshold,
    global_controllers: HashMap<FlowControlSceneType, Arc<GlobalFlowController>>,
    caller_controllers: HashMap<FlowControlSceneType, Arc<CallerFlowController>>,
}

impl FlowControlService {
    pub fn new() -> Self {
        let mut service = FlowControlService {
            threshold: FlowControlThreshold::default(),
            global_controllers: HashMap::new(),
            caller_controllers: HashMap::new(),
        };
        service.init_global_flow_control();
        service.init_caller_flow_control();
        service
    }

    pub fn get_instance() -> &'static FlowControlService {
        use once_cell::sync::Lazy;
        static INSTANCE: Lazy<FlowControlService> = Lazy::new(|| FlowControlService::new());
        &INSTANCE
    }

    /// Main flow control entry point
    pub fn flow_control(
        &self,
        record: &NotificationRecord,
        calling_uid: i32,
        is_notification_exists: bool,
    ) -> AnsResult<()> {
        let now = Instant::now();

        let (global_scene, caller_scene) =
            self.get_scene_type_pair(record, is_notification_exists);

        // Check global flow control
        if let Some(controller) = self.global_controllers.get(&global_scene) {
            controller.flow_control(record, now)?;
        }

        // Check caller flow control
        if let Some(controller) = self.caller_controllers.get(&caller_scene) {
            controller.flow_control(record, calling_uid, now)?;
        }

        // Record timestamps on success
        if let Some(controller) = self.global_controllers.get(&global_scene) {
            controller.record_timestamp(now);
        }
        if let Some(controller) = self.caller_controllers.get(&caller_scene) {
            controller.record_timestamp(record, calling_uid, now);
        }

        Ok(())
    }

    fn init_global_flow_control(&mut self) {
        let t = &self.threshold;
        let scenes = vec![
            (
                FlowControlSceneType::GlobalSystemNormalCreate,
                t.max_create_num_per_second,
            ),
            (
                FlowControlSceneType::GlobalSystemNormalUpdate,
                t.max_update_num_per_second,
            ),
            (
                FlowControlSceneType::GlobalSystemLiveViewCreate,
                t.max_create_num_per_second,
            ),
            (
                FlowControlSceneType::GlobalSystemLiveViewUpdate,
                t.max_update_num_per_second,
            ),
            (
                FlowControlSceneType::GlobalThirdPartyNormalCreate,
                t.max_create_num_per_second,
            ),
            (
                FlowControlSceneType::GlobalThirdPartyNormalUpdate,
                t.max_update_num_per_second,
            ),
            (
                FlowControlSceneType::GlobalThirdPartyLiveViewCreate,
                t.max_create_num_per_second,
            ),
            (
                FlowControlSceneType::GlobalThirdPartyLiveViewUpdate,
                t.max_update_num_per_second,
            ),
        ];

        for (scene, threshold) in scenes {
            self.global_controllers.insert(
                scene,
                Arc::new(GlobalFlowController::new(threshold)),
            );
        }
    }

    fn init_caller_flow_control(&mut self) {
        let t = &self.threshold;
        let scenes = vec![
            (
                FlowControlSceneType::CallerSystemNormalCreate,
                t.max_create_num_per_second_per_app,
            ),
            (
                FlowControlSceneType::CallerSystemNormalUpdate,
                t.max_update_num_per_second_per_app,
            ),
            (
                FlowControlSceneType::CallerSystemLiveViewCreate,
                t.max_create_num_per_second_per_app,
            ),
            (
                FlowControlSceneType::CallerSystemLiveViewUpdate,
                t.max_update_num_per_second_per_app,
            ),
            (
                FlowControlSceneType::CallerThirdPartyNormalCreate,
                t.max_create_num_per_second_per_app,
            ),
            (
                FlowControlSceneType::CallerThirdPartyNormalUpdate,
                t.max_update_num_per_second_per_app,
            ),
            (
                FlowControlSceneType::CallerThirdPartyLiveViewCreate,
                t.max_create_num_per_second_per_app,
            ),
            (
                FlowControlSceneType::CallerThirdPartyLiveViewUpdate,
                t.max_update_num_per_second_per_app,
            ),
        ];

        for (scene, threshold) in scenes {
            self.caller_controllers.insert(
                scene,
                Arc::new(CallerFlowController::new(threshold)),
            );
        }
    }

    fn get_scene_type_pair(
        &self,
        record: &NotificationRecord,
        is_notification_exists: bool,
    ) -> (FlowControlSceneType, FlowControlSceneType) {
        let is_system = record.is_system_app();
        let is_live_view = record
            .request
            .as_ref()
            .map(|r| {
                let st = crate::constants::SlotType::from_i32(r.slot_type);
                matches!(st, crate::constants::SlotType::LiveView)
            })
            .unwrap_or(false);

        match (is_system, is_live_view, is_notification_exists) {
            (true, false, false) => (
                FlowControlSceneType::GlobalSystemNormalCreate,
                FlowControlSceneType::CallerSystemNormalCreate,
            ),
            (true, false, true) => (
                FlowControlSceneType::GlobalSystemNormalUpdate,
                FlowControlSceneType::CallerSystemNormalUpdate,
            ),
            (true, true, false) => (
                FlowControlSceneType::GlobalSystemLiveViewCreate,
                FlowControlSceneType::CallerSystemLiveViewCreate,
            ),
            (true, true, true) => (
                FlowControlSceneType::GlobalSystemLiveViewUpdate,
                FlowControlSceneType::CallerSystemLiveViewUpdate,
            ),
            (false, false, false) => (
                FlowControlSceneType::GlobalThirdPartyNormalCreate,
                FlowControlSceneType::CallerThirdPartyNormalCreate,
            ),
            (false, false, true) => (
                FlowControlSceneType::GlobalThirdPartyNormalUpdate,
                FlowControlSceneType::CallerThirdPartyNormalUpdate,
            ),
            (false, true, false) => (
                FlowControlSceneType::GlobalThirdPartyLiveViewCreate,
                FlowControlSceneType::CallerThirdPartyLiveViewCreate,
            ),
            (false, true, true) => (
                FlowControlSceneType::GlobalThirdPartyLiveViewUpdate,
                FlowControlSceneType::CallerThirdPartyLiveViewUpdate,
            ),
        }
    }
}

impl Default for FlowControlService {
    fn default() -> Self {
        Self::new()
    }
}
