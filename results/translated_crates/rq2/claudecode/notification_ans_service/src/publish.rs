/// Publish sub-module
/// Contains publish-related utilities and internal types
pub mod publish_utils {
    use crate::types::NotificationRequest;
    use crate::error::AnsResult;
    use crate::error::AnsError;

    /// Check if a notification request is valid for publishing
    pub fn validate_publish_request(request: &NotificationRequest) -> AnsResult<()> {
        if request.notification_id < 0 {
            return Err(AnsError::InvalidParam);
        }
        if request.creator_bundle_name.is_empty() {
            return Err(AnsError::InvalidBundle);
        }
        Ok(())
    }

    /// Determine if a notification is an update to an existing one
    pub fn is_notification_update(
        request: &NotificationRequest,
        existing_requests: &[NotificationRequest],
    ) -> bool {
        existing_requests.iter().any(|existing| {
            existing.notification_id == request.notification_id
                && existing.creator_bundle_name == request.creator_bundle_name
                && existing.label == request.label
        })
    }

    /// Build a notification key for deduplication
    pub fn build_dedup_key(request: &NotificationRequest) -> String {
        format!(
            "{}_{}_{}",
            request.creator_bundle_name,
            request.notification_id,
            request.label
        )
    }
}
