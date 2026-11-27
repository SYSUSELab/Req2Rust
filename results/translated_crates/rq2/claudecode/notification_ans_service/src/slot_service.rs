use crate::error::AnsResult;
use crate::types::{BundleOption, NotificationSlot};
use crate::preferences::NotificationPreferences;

/// Slot service - manages notification slots (channels)
/// Matching OHOS Notification::AdvancedNotificationSlotService
pub struct SlotService;

impl SlotService {
    pub fn new() -> Self {
        SlotService
    }

    /// Add a slot for the current bundle
    pub fn add_slot(&self, slot: &NotificationSlot) -> AnsResult<()> {
        let bundle = BundleOption::default_uid(String::new());
        NotificationPreferences::get_instance()
            .add_notification_slots(&bundle, &[slot.clone()])
    }

    /// Add multiple slots
    pub fn add_slots(&self, slots: &[NotificationSlot]) -> AnsResult<()> {
        let bundle = BundleOption::default_uid(String::new());
        NotificationPreferences::get_instance()
            .add_notification_slots(&bundle, slots)
    }

    /// Get a slot by type
    pub fn get_slot_by_type(
        &self,
        slot_type: i32,
        bundle: &BundleOption,
    ) -> AnsResult<NotificationSlot> {
        NotificationPreferences::get_instance()
            .get_notification_slot(bundle, slot_type)
    }

    /// Get all slots for a bundle
    pub fn get_slots_for_bundle(
        &self,
        bundle: &BundleOption,
    ) -> AnsResult<Vec<NotificationSlot>> {
        NotificationPreferences::get_instance()
            .get_notification_all_slots(bundle)
    }

    /// Remove a slot by type
    pub fn remove_slot_by_type(
        &self,
        slot_type: i32,
        bundle: &BundleOption,
    ) -> AnsResult<()> {
        NotificationPreferences::get_instance()
            .remove_notification_slot(bundle, slot_type)
    }

    /// Update slots for a bundle
    pub fn update_slots(
        &self,
        bundle: &BundleOption,
        slots: &[NotificationSlot],
    ) -> AnsResult<()> {
        NotificationPreferences::get_instance()
            .update_notification_slots(bundle, slots)
    }

    /// Get slot count for a bundle
    pub fn get_slot_count(&self, bundle: &BundleOption) -> AnsResult<u64> {
        NotificationPreferences::get_instance()
            .get_notification_slots_num_for_bundle(bundle)
    }

    /// Check if slot exists
    pub fn has_slot(&self, bundle: &BundleOption, slot_type: i32) -> bool {
        NotificationPreferences::get_instance()
            .get_notification_slot(bundle, slot_type)
            .is_ok()
    }
}

impl Default for SlotService {
    fn default() -> Self {
        Self::new()
    }
}
