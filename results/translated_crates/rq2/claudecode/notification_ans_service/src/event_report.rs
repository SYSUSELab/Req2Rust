/// Event info for HiSysEvent reporting
/// Matching OHOS Notification::EventInfo
#[derive(Debug, Clone, Default)]
pub struct EventInfo {
    pub notification_id: i32,
    pub content_type: i32,
    pub user_id: i32,
    pub pid: i32,
    pub uid: i32,
    pub slot_type: i32,
    pub err_code: i32,
    pub enable: bool,
    pub bundle_name: String,
    pub notification_label: String,
    pub operate_flag: i32,
    pub message_type: i32,
    pub reason: String,
    pub reminder_flags: u32,
    pub notification_control_flags: u32,
    pub classification: String,
}

/// Event report - sends HiSysEvent for monitoring/analytics
/// Matching OHOS Notification::EventReport
pub struct EventReport;

// Event name constants matching OHOS definitions
pub const SUBSCRIBE_ERROR: &str = "SUBSCRIBE_ERROR";
pub const ENABLE_NOTIFICATION_ERROR: &str = "ENABLE_NOTIFICATION_ERROR";
pub const ENABLE_NOTIFICATION_SLOT_ERROR: &str = "ENABLE_NOTIFICATION_SLOT_ERROR";
pub const PUBLISH_ERROR: &str = "PUBLISH_ERROR";
pub const FLOW_CONTROL_OCCUR: &str = "FLOW_CONTROL_OCCUR";
pub const SUBSCRIBE: &str = "SUBSCRIBE";
pub const UNSUBSCRIBE: &str = "UNSUBSCRIBE";
pub const ENABLE_NOTIFICATION: &str = "ENABLE_NOTIFICATION";
pub const ENABLE_NOTIFICATION_SLOT: &str = "ENABLE_NOTIFICATION_SLOT";
pub const PUBLISH: &str = "PUBLISH";
pub const CANCEL: &str = "CANCEL";
pub const REMOVE: &str = "REMOVE";
pub const STATIC_LIVE_VIEW_UPLOAD: &str = "STATIC_LIVE_VIEW_UPLOAD";

impl EventReport {
    /// Send a HiSysEvent for fault reporting
    pub fn send_hi_sys_event(event_name: &str, event_info: &EventInfo) {
        #[cfg(feature = "hisysevent")]
        {
            // In OHOS, this calls HiviewDFX::HiSysEvent::Write
            log::info!(
                "HiSysEvent: name={}, bundle={}, uid={}, errCode={}",
                event_name,
                event_info.bundle_name,
                event_info.uid,
                event_info.err_code
            );
        }
        #[cfg(not(feature = "hisysevent"))]
        {
            log::debug!(
                "HiSysEvent (disabled): name={}, bundle={}, uid={}",
                event_name,
                event_info.bundle_name,
                event_info.uid
            );
        }
    }

    /// Send subscribe error event
    pub fn send_subscribe_error_event(pid: i32, uid: i32, err_code: i32) {
        let info = EventInfo {
            pid,
            uid,
            err_code,
            ..Default::default()
        };
        Self::send_hi_sys_event(SUBSCRIBE_ERROR, &info);
    }

    /// Send publish error event
    pub fn send_publish_error_event(
        notification_id: i32,
        content_type: i32,
        slot_type: i32,
        uid: i32,
        pid: i32,
        bundle_name: &str,
        err_code: i32,
    ) {
        let info = EventInfo {
            notification_id,
            content_type,
            slot_type,
            uid,
            pid,
            bundle_name: bundle_name.to_string(),
            err_code,
            ..Default::default()
        };
        Self::send_hi_sys_event(PUBLISH_ERROR, &info);
    }

    /// Send cancel event
    pub fn send_cancel_event(
        notification_id: i32,
        bundle_name: &str,
        uid: i32,
        err_code: i32,
    ) {
        let info = EventInfo {
            notification_id,
            bundle_name: bundle_name.to_string(),
            uid,
            err_code,
            ..Default::default()
        };
        Self::send_hi_sys_event(CANCEL, &info);
    }

    /// Send remove event
    pub fn send_remove_event(
        notification_id: i32,
        bundle_name: &str,
        uid: i32,
        err_code: i32,
    ) {
        let info = EventInfo {
            notification_id,
            bundle_name: bundle_name.to_string(),
            uid,
            err_code,
            ..Default::default()
        };
        Self::send_hi_sys_event(REMOVE, &info);
    }

    /// Send flow control occur event
    pub fn send_flow_control_occur_event(
        notification_id: i32,
        bundle_name: &str,
        uid: i32,
        slot_type: i32,
    ) {
        let info = EventInfo {
            notification_id,
            bundle_name: bundle_name.to_string(),
            uid,
            slot_type,
            ..Default::default()
        };
        Self::send_hi_sys_event(FLOW_CONTROL_OCCUR, &info);
    }

    /// Send live view upload event
    pub fn send_live_view_upload_event(
        notification_id: i32,
        bundle_name: &str,
        uid: i32,
        upload_status: i32,
    ) {
        let info = EventInfo {
            notification_id,
            bundle_name: bundle_name.to_string(),
            uid,
            err_code: upload_status,
            ..Default::default()
        };
        Self::send_hi_sys_event(STATIC_LIVE_VIEW_UPLOAD, &info);
    }
}
