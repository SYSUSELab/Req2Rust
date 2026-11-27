/// Event scene IDs matching OHOS analytics definitions
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventSceneId {
    Scene1 = 1,
    Scene2 = 2,
    Scene3 = 3,
    Scene4 = 4,
    Scene5 = 5,
    Scene6 = 6,
    Scene7 = 7,
    Scene8 = 8,
    Scene9 = 9,
    Scene10 = 10,
    Scene11 = 11,
    Scene12 = 12,
    Scene13 = 13,
    Scene14 = 14,
    Unknown = -1,
}

impl EventSceneId {
    pub fn from_i32(v: i32) -> Self {
        match v {
            1 => EventSceneId::Scene1,
            2 => EventSceneId::Scene2,
            3 => EventSceneId::Scene3,
            4 => EventSceneId::Scene4,
            5 => EventSceneId::Scene5,
            6 => EventSceneId::Scene6,
            7 => EventSceneId::Scene7,
            8 => EventSceneId::Scene8,
            9 => EventSceneId::Scene9,
            10 => EventSceneId::Scene10,
            11 => EventSceneId::Scene11,
            12 => EventSceneId::Scene12,
            13 => EventSceneId::Scene13,
            14 => EventSceneId::Scene14,
            _ => EventSceneId::Unknown,
        }
    }
}

/// Event branch IDs matching OHOS analytics definitions
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventBranchId {
    Branch0 = 0,
    Branch1 = 1,
    Branch2 = 2,
    Branch3 = 3,
    Branch4 = 4,
    Unknown = -1,
}

impl EventBranchId {
    pub fn from_i32(v: i32) -> Self {
        match v {
            0 => EventBranchId::Branch0,
            1 => EventBranchId::Branch1,
            2 => EventBranchId::Branch2,
            3 => EventBranchId::Branch3,
            4 => EventBranchId::Branch4,
            _ => EventBranchId::Unknown,
        }
    }
}

/// HA Meta Message for analytics reporting
/// Matching OHOS Notification::HaMetaMessage
#[derive(Debug, Clone)]
pub struct HaMetaMessage {
    pub scene_id: EventSceneId,
    pub branch_id: EventBranchId,
    pub error_code: i32,
    pub msg: String,
}

impl HaMetaMessage {
    pub fn new(scene_id: EventSceneId, branch_id: EventBranchId) -> Self {
        HaMetaMessage {
            scene_id,
            branch_id,
            error_code: 0,
            msg: String::new(),
        }
    }

    pub fn error_code(mut self, code: i32) -> Self {
        self.error_code = code;
        self
    }

    pub fn branch_id(mut self, branch: EventBranchId) -> Self {
        self.branch_id = branch;
        self
    }

    pub fn msg(mut self, msg: &str) -> Self {
        self.msg = msg.to_string();
        self
    }
}

/// Notification analytics utility
/// Matching OHOS Notification::NotificationAnalyticsUtil
pub struct NotificationAnalyticsUtil;

impl NotificationAnalyticsUtil {
    /// Report a modify event
    pub fn report_modify_event(message: HaMetaMessage) {
        log::info!(
            "Analytics modify event: scene={:?}, branch={:?}, errorCode={}, msg={}",
            message.scene_id,
            message.branch_id,
            message.error_code,
            message.msg
        );
    }

    /// Report a publish failed event
    pub fn report_publish_failed_event(
        request: &crate::types::NotificationRequest,
        message: HaMetaMessage,
    ) {
        log::warn!(
            "Publish failed: id={}, bundle={}, scene={:?}, branch={:?}, errorCode={}",
            request.notification_id,
            request.creator_bundle_name,
            message.scene_id,
            message.branch_id,
            message.error_code
        );
    }

    /// Report a cancel failed event
    pub fn report_cancel_failed_event(
        notification_id: i32,
        label: &str,
        bundle_option: &crate::types::BundleOption,
        message: HaMetaMessage,
    ) {
        log::warn!(
            "Cancel failed: id={}, label={}, bundle={}, errorCode={}",
            notification_id,
            label,
            bundle_option.bundle_name,
            message.error_code
        );
    }

    /// Report a flow control event
    pub fn report_flow_control_event(message: HaMetaMessage) {
        log::warn!(
            "Flow control triggered: scene={:?}, branch={:?}",
            message.scene_id,
            message.branch_id
        );
    }
}
