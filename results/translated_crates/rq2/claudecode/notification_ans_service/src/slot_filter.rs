use crate::error::{AnsError, AnsResult};
use crate::filter::Filter;
use crate::record::NotificationRecord;

/// Slot filter - validates notification slots during publish
/// Matching OHOS Notification::NotificationSlotFilter
pub struct NotificationSlotFilter {
    started: parking_lot::Mutex<bool>,
}

impl NotificationSlotFilter {
    pub fn new() -> Self {
        NotificationSlotFilter {
            started: parking_lot::Mutex::new(false),
        }
    }

    fn validate_slot(&self, slot_type: i32) -> bool {
        use crate::constants::SlotType;
        let slot = SlotType::from_i32(slot_type);
        slot != SlotType::Unknown
    }
}

impl Filter for NotificationSlotFilter {
    fn on_start(&self) {
        let mut started = self.started.lock();
        *started = true;
        log::info!("NotificationSlotFilter started");
    }

    fn on_stop(&self) {
        let mut started = self.started.lock();
        *started = false;
        log::info!("NotificationSlotFilter stopped");
    }

    fn on_publish(&self, record: &NotificationRecord) -> AnsResult<()> {
        if let Some(ref request) = record.request {
            let slot_type = request.slot_type;

            // Validate slot type
            if !self.validate_slot(slot_type) {
                log::warn!("Invalid slot type: {}", slot_type);
                return Err(AnsError::SlotNotFound);
            }

            // Slot type is valid, proceed
        }

        Ok(())
    }
}

impl Default for NotificationSlotFilter {
    fn default() -> Self {
        Self::new()
    }
}
