use crate::error::{AnsError, AnsResult};
use crate::record::NotificationRecord;
use crate::service::AdvancedNotificationService;
use crate::types::{BundleOption, NotificationRequest};
use std::sync::Arc;

/// Publish service - orchestrates the notification publish workflow
/// Matching OHOS Notification::AdvancedNotificationPublishService
pub struct PublishService;

impl PublishService {
    pub fn new() -> Self {
        PublishService
    }

    /// Main publish entry point
    pub fn publish_notification(
        &self,
        request: &NotificationRequest,
        label: &str,
    ) -> AnsResult<()> {
        AdvancedNotificationService::get_instance().publish(label, request)
    }

    /// Prepare notification request before publish
    pub fn prepare_notification_info(
        &self,
        request: &NotificationRequest,
    ) -> AnsResult<BundleOption> {
        let service = AdvancedNotificationService::get_instance();

        // Generate valid bundle option
        let bundle_option = BundleOption::new(
            request.creator_bundle_name.clone(),
            request.creator_uid,
        );

        let valid = service.generate_valid_bundle_option(&bundle_option);
        Ok(valid)
    }

    /// Publish a prepared notification
    pub fn publish_prepared_notification(
        &self,
        request: &NotificationRequest,
        bundle_option: &BundleOption,
        is_update_by_owner: bool,
    ) -> AnsResult<()> {
        let record = Arc::new(NotificationRecord::from_request(
            request.clone(),
            bundle_option.clone(),
        ));

        let service = AdvancedNotificationService::get_instance();

        // Execute through filter and publish
        service.publish_prepared_notification_internal(
            &record,
            is_update_by_owner,
        )
    }

    /// Cancel a prepared notification
    pub fn cancel_prepared_notification(
        &self,
        notification_id: i32,
        label: &str,
        bundle_option: &BundleOption,
        reason: i32,
    ) -> AnsResult<()> {
        log::info!(
            "Cancel prepared notification: id={}, label={}, bundle={}, reason={}",
            notification_id,
            label,
            bundle_option.bundle_name,
            reason
        );
        Ok(())
    }

    /// Publish a continuous task notification
    pub fn publish_continuous_task_notification(
        &self,
        request: &NotificationRequest,
    ) -> AnsResult<()> {
        log::info!(
            "Publish continuous task: id={}, bundle={}",
            request.notification_id,
            request.creator_bundle_name
        );
        Ok(())
    }

    /// Cancel a continuous task notification
    pub fn cancel_continuous_task_notification(
        &self,
        label: &str,
        notification_id: i32,
    ) -> AnsResult<()> {
        log::info!(
            "Cancel continuous task: id={}, label={}",
            notification_id,
            label
        );
        Ok(())
    }
}

impl Default for PublishService {
    fn default() -> Self {
        Self::new()
    }
}

impl AdvancedNotificationService {
    pub fn publish_prepared_notification_internal(
        &self,
        record: &Arc<NotificationRecord>,
        is_update_by_owner: bool,
    ) -> AnsResult<()> {
        self.filter(record)?;
        self.add_to_notification_list(record)?;

        if let Some(notification) = record.get_notification() {
            let sorting_map = self.generate_sorting_map();
            self.subscriber_manager
                .notify_consumed(notification, &sorting_map);
        }

        Ok(())
    }
}
