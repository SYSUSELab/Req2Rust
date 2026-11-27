use crate::types::NotificationCloneBundleInfo;

/// Clone utility functions
/// Matching OHOS Notification::NotificationCloneUtil
pub struct NotificationCloneUtil;

impl NotificationCloneUtil {
    /// Clone a bundle info
    pub fn clone_bundle_info(
        source: &NotificationCloneBundleInfo,
    ) -> NotificationCloneBundleInfo {
        NotificationCloneBundleInfo {
            bundle_name: source.bundle_name.clone(),
            uid: source.uid,
            enabled: source.enabled,
            slot_info: source.slot_info.clone(),
            silent_reminder_enabled: source.silent_reminder_enabled,
        }
    }

    /// Merge two clone bundle infos
    pub fn merge_clone_bundle_info(
        target: &mut NotificationCloneBundleInfo,
        source: &NotificationCloneBundleInfo,
    ) {
        target.enabled = source.enabled;
        target.silent_reminder_enabled = source.silent_reminder_enabled;

        // Merge slots
        for source_slot in &source.slot_info {
            if let Some(target_slot) = target
                .slot_info
                .iter_mut()
                .find(|s| s.slot_type == source_slot.slot_type)
            {
                *target_slot = source_slot.clone();
            } else {
                target.slot_info.push(source_slot.clone());
            }
        }
    }

    /// Check if two clone infos are different
    pub fn is_clone_info_changed(
        old: &NotificationCloneBundleInfo,
        new: &NotificationCloneBundleInfo,
    ) -> bool {
        old.enabled != new.enabled
            || old.silent_reminder_enabled != new.silent_reminder_enabled
            || old.slot_info.len() != new.slot_info.len()
            || !old.slot_info.iter().zip(new.slot_info.iter()).all(|(a, b)| a.slot_type == b.slot_type)
    }
}
