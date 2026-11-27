use crate::error::AnsResult;
use crate::types::NotificationRequest;
use crate::constants::SlotType;

/// System live view service - manages system-level live view notifications
/// Matching OHOS Notification system live view service
pub struct SystemLiveViewService;

impl SystemLiveViewService {
    pub fn new() -> Self {
        SystemLiveViewService
    }

    /// Check if a notification is a system live view
    pub fn is_system_live_view(&self, request: &NotificationRequest) -> bool {
        let slot_type = SlotType::from_i32(request.slot_type);
        matches!(slot_type, SlotType::SystemLiveView)
    }

    /// Process a system live view notification
    pub fn process_system_live_view(
        &self,
        request: &NotificationRequest,
    ) -> AnsResult<()> {
        log::info!(
            "Processing system live view: id={}, bundle={}",
            request.notification_id,
            request.creator_bundle_name
        );
        Ok(())
    }

    /// Remove system live view notifications for a bundle
    pub fn remove_system_live_view(
        &self,
        bundle_name: &str,
        uid: i32,
    ) -> AnsResult<()> {
        log::info!(
            "Removing system live view: bundle={}, uid={}",
            bundle_name,
            uid
        );
        Ok(())
    }

    /// Remove system live view notifications created by SA
    pub fn remove_system_live_view_of_sa(&self, uid: i32) -> AnsResult<()> {
        log::info!("Removing system live view for SA: uid={}", uid);
        Ok(())
    }

    /// Check if a notification is an update by owner
    pub fn is_update_system_live_view_by_owner(
        &self,
        request: &NotificationRequest,
    ) -> bool {
        request.creator_uid == request.owner_uid
    }

    /// Check if SA creates system live view as bundle
    pub fn is_sa_create_system_live_view_as_bundle(
        &self,
        uid: i32,
        request: &NotificationRequest,
    ) -> bool {
        uid < 10000 && self.is_system_live_view(request)
    }
}

impl Default for SystemLiveViewService {
    fn default() -> Self {
        Self::new()
    }
}
