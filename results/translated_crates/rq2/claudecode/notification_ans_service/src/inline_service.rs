/// Advanced notification inline service
/// Matching OHOS Notification::AdvancedNotificationInline
pub struct InlineService;

impl InlineService {
    pub fn new() -> Self {
        InlineService
    }

    /// Check if inline reply is supported
    pub fn is_inline_reply_supported(&self) -> bool {
        true
    }

    /// Process inline reply
    pub fn process_inline_reply(
        &self,
        notification_key: &str,
        reply_text: &str,
    ) -> Result<(), String> {
        log::info!(
            "Inline reply processed: key={}, text={}",
            notification_key,
            reply_text
        );
        Ok(())
    }

    /// Process inline action
    pub fn process_inline_action(
        &self,
        notification_key: &str,
        action_name: &str,
    ) -> Result<(), String> {
        log::info!(
            "Inline action processed: key={}, action={}",
            notification_key,
            action_name
        );
        Ok(())
    }
}

impl Default for InlineService {
    fn default() -> Self {
        Self::new()
    }
}
