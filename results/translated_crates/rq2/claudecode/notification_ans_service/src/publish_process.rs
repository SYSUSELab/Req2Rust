use crate::error::{AnsError, AnsResult};
use crate::status::AnsStatus;
use crate::types::NotificationRequest;
use crate::constants::SlotType;

/// Base publish process - common logic for all publish types
/// Matching OHOS Notification::BasePublishProcess
pub struct BasePublishProcess;

impl BasePublishProcess {
    pub fn new() -> Self {
        BasePublishProcess
    }

    /// Pre-work before publishing a notification
    pub fn publish_pre_work(
        &self,
        request: &NotificationRequest,
        is_update_by_owner_allowed: bool,
    ) -> AnsStatus {
        // Default implementation: no pre-work needed
        AnsStatus::ok()
    }

    /// Common publish check shared by all publish processes
    pub fn common_publish_check(&self, request: &NotificationRequest) -> AnsResult<()> {
        if request.notification_id < 0 {
            return Err(AnsError::InvalidParam);
        }
        if request.creator_bundle_name.is_empty() {
            return Err(AnsError::InvalidBundle);
        }
        Ok(())
    }

    /// Common publish process shared by all publish processes
    pub fn common_publish_process(&self, request: &NotificationRequest) -> AnsResult<()> {
        // Validate the request
        self.common_publish_check(request)?;

        // Process common notification
        log::info!(
            "Common publish process for notification id={}, bundle={}",
            request.notification_id,
            request.creator_bundle_name
        );

        Ok(())
    }
}

impl Default for BasePublishProcess {
    fn default() -> Self {
        Self::new()
    }
}

/// Common notification publish process
/// Matching OHOS Notification::CommonNotificationPublishProcess
pub struct CommonNotificationPublishProcess {
    base: BasePublishProcess,
}

impl CommonNotificationPublishProcess {
    pub fn new() -> Self {
        CommonNotificationPublishProcess {
            base: BasePublishProcess::new(),
        }
    }

    pub fn get_instance() -> &'static CommonNotificationPublishProcess {
        use once_cell::sync::Lazy;
        static INSTANCE: Lazy<CommonNotificationPublishProcess> =
            Lazy::new(|| CommonNotificationPublishProcess::new());
        &INSTANCE
    }

    /// Publish a notification by an application
    pub fn publish_notification_by_app(&self, request: &NotificationRequest) -> AnsResult<()> {
        // Perform common check and process
        self.base.common_publish_check(request)?;
        self.base.common_publish_process(request)?;

        // Common notification specific processing
        let slot_type = SlotType::from_i32(request.slot_type);
        match slot_type {
            SlotType::SocialCommunication
            | SlotType::ServiceInformation
            | SlotType::ContentInformation
            | SlotType::Other
            | SlotType::CustomerService
            | SlotType::EmergencyInformation => {
                log::info!(
                    "Publishing common notification: id={}, slot={:?}",
                    request.notification_id,
                    slot_type
                );
            }
            _ => {
                log::info!(
                    "Publishing notification with slot type: id={}, slot={}",
                    request.notification_id,
                    request.slot_type
                );
            }
        }

        Ok(())
    }
}

impl Default for CommonNotificationPublishProcess {
    fn default() -> Self {
        Self::new()
    }
}

/// Live view publish process
/// Matching OHOS Notification::LivePublishProcess
pub struct LivePublishProcess {
    base: BasePublishProcess,
    local_live_view_subscribed_list: parking_lot::Mutex<std::collections::HashSet<i32>>,
}

impl LivePublishProcess {
    pub fn new() -> Self {
        LivePublishProcess {
            base: BasePublishProcess::new(),
            local_live_view_subscribed_list: parking_lot::Mutex::new(std::collections::HashSet::new()),
        }
    }

    pub fn get_instance() -> &'static LivePublishProcess {
        use once_cell::sync::Lazy;
        static INSTANCE: Lazy<LivePublishProcess> = Lazy::new(|| LivePublishProcess::new());
        &INSTANCE
    }

    /// Pre-work for live view publish
    pub fn publish_pre_work(
        &self,
        request: &NotificationRequest,
        is_update_by_owner_allowed: bool,
    ) -> AnsStatus {
        // Check if local live view is allowed
        if !self.check_local_live_view_allowed(request, is_update_by_owner_allowed) {
            return AnsStatus::invalid_param_with_msg(
                "live view not allowed",
                1, // SCENE_ID
                1, // BRANCH_ID
            );
        }
        AnsStatus::ok()
    }

    /// Publish a live view notification
    pub fn publish_notification_by_app(&self, request: &NotificationRequest) -> AnsResult<()> {
        self.base.common_publish_check(request)?;
        self.base.common_publish_process(request)?;

        log::info!(
            "Publishing live view notification: id={}, bundle={}",
            request.notification_id,
            request.creator_bundle_name
        );

        Ok(())
    }

    /// Erase a live view subscriber
    pub fn erase_live_view_subscriber(&self, uid: i32) {
        let mut list = self.local_live_view_subscribed_list.lock();
        list.remove(&uid);
        log::info!("Erased live view subscriber: uid={}", uid);
    }

    /// Add a live view subscriber
    pub fn add_live_view_subscriber(&self, uid: i32) {
        let mut list = self.local_live_view_subscribed_list.lock();
        list.insert(uid);
        log::info!("Added live view subscriber: uid={}", uid);
    }

    /// Check if local live view is subscribed
    pub fn check_local_live_view_subscribed(
        &self,
        request: &NotificationRequest,
        is_update_by_owner_allowed: bool,
        uid: i32,
    ) -> bool {
        self.check_local_live_view_allowed(request, is_update_by_owner_allowed)
            && self.get_live_view_subscribe_state(uid)
    }

    fn check_local_live_view_allowed(
        &self,
        request: &NotificationRequest,
        _is_update_by_owner_allowed: bool,
    ) -> bool {
        // Check if the notification slot type supports live view
        let slot_type = SlotType::from_i32(request.slot_type);
        matches!(slot_type, SlotType::LiveView)
    }

    fn get_live_view_subscribe_state(&self, uid: i32) -> bool {
        let list = self.local_live_view_subscribed_list.lock();
        list.contains(&uid)
    }
}

impl Default for LivePublishProcess {
    fn default() -> Self {
        Self::new()
    }
}

/// Factory for publish process selection based on slot type
pub fn get_publish_process(slot_type: i32) -> Option<Box<dyn PublishProcessTrait>> {
    let st = SlotType::from_i32(slot_type);
    match st {
        SlotType::LiveView | SlotType::SystemLiveView => {
            Some(Box::new(LivePublishProcessWrapper))
        }
        _ => Some(Box::new(CommonPublishProcessWrapper)),
    }
}

/// Trait abstracting publish process polymorphism
pub trait PublishProcessTrait: Send + Sync {
    fn publish_pre_work(
        &self,
        request: &NotificationRequest,
        is_update_by_owner_allowed: bool,
    ) -> AnsStatus;
    fn publish_notification_by_app(&self, request: &NotificationRequest) -> AnsResult<()>;
}

struct CommonPublishProcessWrapper;

impl PublishProcessTrait for CommonPublishProcessWrapper {
    fn publish_pre_work(
        &self,
        request: &NotificationRequest,
        is_update_by_owner_allowed: bool,
    ) -> AnsStatus {
        CommonNotificationPublishProcess::get_instance()
            .base
            .publish_pre_work(request, is_update_by_owner_allowed)
    }

    fn publish_notification_by_app(&self, request: &NotificationRequest) -> AnsResult<()> {
        CommonNotificationPublishProcess::get_instance().publish_notification_by_app(request)
    }
}

struct LivePublishProcessWrapper;

impl PublishProcessTrait for LivePublishProcessWrapper {
    fn publish_pre_work(
        &self,
        request: &NotificationRequest,
        is_update_by_owner_allowed: bool,
    ) -> AnsStatus {
        LivePublishProcess::get_instance().publish_pre_work(request, is_update_by_owner_allowed)
    }

    fn publish_notification_by_app(&self, request: &NotificationRequest) -> AnsResult<()> {
        LivePublishProcess::get_instance().publish_notification_by_app(request)
    }
}
