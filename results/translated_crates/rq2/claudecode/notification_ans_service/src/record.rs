use crate::types::{BundleOption, Notification, NotificationRequest, NotificationSlot};

/// Notification record - internal representation of a notification
/// Matching OHOS Notification::NotificationRecord
#[derive(Debug, Clone)]
pub struct NotificationRecord {
    pub bundle_option: Option<BundleOption>,
    pub request: Option<NotificationRequest>,
    pub notification: Option<Notification>,
    pub slot: Option<NotificationSlot>,
    pub finish_status: i32,
    pub is_third_party: bool,
    pub is_need_flow_ctrl: bool,
    pub is_atomic_service: bool,
    #[cfg(feature = "distributed_notification_supported")]
    pub device_id: String,
    #[cfg(feature = "distributed_notification_supported")]
    pub bundle_name: String,
}

impl NotificationRecord {
    pub fn new() -> Self {
        NotificationRecord {
            bundle_option: None,
            request: None,
            notification: None,
            slot: None,
            finish_status: -1,
            is_third_party: true,
            is_need_flow_ctrl: true,
            is_atomic_service: false,
            #[cfg(feature = "distributed_notification_supported")]
            device_id: String::new(),
            #[cfg(feature = "distributed_notification_supported")]
            bundle_name: String::new(),
        }
    }

    pub fn from_request(request: NotificationRequest, bundle_option: BundleOption) -> Self {
        let notification = Notification::new(request.notification_id, request.clone());
        NotificationRecord {
            bundle_option: Some(bundle_option),
            request: Some(request),
            notification: Some(notification),
            slot: None,
            finish_status: -1,
            is_third_party: true,
            is_need_flow_ctrl: true,
            is_atomic_service: false,
            #[cfg(feature = "distributed_notification_supported")]
            device_id: String::new(),
            #[cfg(feature = "distributed_notification_supported")]
            bundle_name: String::new(),
        }
    }

    pub fn get_notification(&self) -> Option<&Notification> {
        self.notification.as_ref()
    }

    pub fn get_request(&self) -> Option<&NotificationRequest> {
        self.request.as_ref()
    }

    pub fn get_bundle_option(&self) -> Option<&BundleOption> {
        self.bundle_option.as_ref()
    }

    pub fn get_slot(&self) -> Option<&NotificationSlot> {
        self.slot.as_ref()
    }

    pub fn set_slot(&mut self, slot: NotificationSlot) {
        self.slot = Some(slot);
    }

    pub fn set_bundle_option(&mut self, option: BundleOption) {
        self.bundle_option = Some(option);
    }

    pub fn set_request(&mut self, request: NotificationRequest) {
        let notification_id = request.notification_id;
        let notification = Notification::new(notification_id, request.clone());
        self.notification = Some(notification);
        self.request = Some(request);
    }

    pub fn get_key(&self) -> String {
        if let Some(ref n) = self.notification {
            n.key.clone()
        } else if let Some(ref r) = self.request {
            r.generate_hash_code()
        } else {
            String::new()
        }
    }

    pub fn get_uid(&self) -> i32 {
        self.bundle_option
            .as_ref()
            .map(|b| b.uid)
            .unwrap_or(0)
    }

    pub fn get_notification_id(&self) -> i32 {
        self.request
            .as_ref()
            .map(|r| r.notification_id)
            .unwrap_or(0)
    }

    pub fn get_label(&self) -> String {
        self.request
            .as_ref()
            .map(|r| r.label.clone())
            .unwrap_or_default()
    }

    pub fn get_bundle_name(&self) -> String {
        self.bundle_option
            .as_ref()
            .map(|b| b.bundle_name.clone())
            .unwrap_or_default()
    }

    pub fn is_system_app(&self) -> bool {
        // System apps have uid < 10000 in OHOS
        self.get_uid() < 10000
    }
}

impl Default for NotificationRecord {
    fn default() -> Self {
        Self::new()
    }
}
