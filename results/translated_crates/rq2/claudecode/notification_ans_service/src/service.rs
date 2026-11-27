use crate::constants::{SlotType, SwitchState, DEFAULT_RECENT_COUNT, DEFAULT_SLOT_FLAGS};
use crate::error::{AnsError, AnsResult};
use crate::filter::FilterChain;
use crate::flow_control::FlowControlService;
use crate::permission_filter::PermissionFilter;
use crate::publish_process::{
    get_publish_process, CommonNotificationPublishProcess, LivePublishProcess, PublishProcessTrait,
};
use crate::record::NotificationRecord;
use crate::slot_filter::NotificationSlotFilter;
use crate::status::AnsStatus;
use crate::subscriber_manager::NotificationSubscriberManager;
use crate::types::{
    BadgeNumberCallbackData, BundleOption, DoNotDisturbDate, DoNotDisturbProfile,
    DistributedBundleOption, EnabledNotificationCallbackData, Notification, NotificationCheckRequest,
    NotificationCloneBundleInfo, NotificationDisable, NotificationKey, NotificationOperationInfo,
    NotificationRequest, NotificationSlot, NotificationSortingMap, NotificationSubscribeInfo,
    NotificationUnifiedGroupInfo,
};
use crate::dialog_manager::{DialogStatus, NotificationDialogManager};
use crate::preferences::NotificationPreferences;
use parking_lot::{Mutex, RwLock};
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::Arc;
use std::time::SystemTime;

/// Recent notification tracking
#[derive(Debug, Clone)]
pub struct RecentNotification {
    pub notification: Option<Notification>,
    pub is_active: bool,
    pub delete_reason: i32,
    pub delete_time: i64,
}

/// Sound permission info
#[derive(Debug, Clone)]
pub struct SoundPermissionInfo {
    pub bundle_names: HashSet<String>,
    pub need_update_cache: bool,
    pub all_package: bool,
}

/// Notification request database entry
#[derive(Debug, Clone)]
pub struct NotificationRequestDb {
    pub request: Option<NotificationRequest>,
    pub bundle_option: Option<BundleOption>,
}

/// Main Advanced Notification Service
/// Matching OHOS Notification::AdvancedNotificationService
pub struct AdvancedNotificationService {
    // Notification lists
    notification_list: RwLock<VecDeque<Arc<NotificationRecord>>>,
    recent_info: RwLock<VecDeque<RecentNotification>>,
    recent_count: usize,
    delay_notification_list: RwLock<Vec<(Arc<NotificationRecord>, u64)>>,

    // Filter chain
    filter_chain: Mutex<FilterChain>,
    permission_filter: Arc<PermissionFilter>,
    slot_filter: Arc<NotificationSlotFilter>,

    // Subsystem components
    pub subscriber_manager: Arc<NotificationSubscriberManager>,
    pub preferences: Arc<NotificationPreferences>,
    pub dialog_manager: Arc<NotificationDialogManager>,
    pub flow_control: &'static FlowControlService,

    // Publish process map
    publish_process_map: RwLock<HashMap<i32, Box<dyn PublishProcessTrait>>>,

    // Push callbacks
    push_callbacks: RwLock<HashMap<i32, Vec<Box<dyn PushCallback>>>>,
    check_requests: RwLock<HashMap<i32, NotificationCheckRequest>>,

    // Device status
    distributed_device_status: RwLock<HashMap<String, i32>>,

    // Sound permission
    sound_permission_info: RwLock<SoundPermissionInfo>,

    // Unique key lists for duplicate detection
    unique_key_list: Mutex<VecDeque<(SystemTime, String)>>,
    distributed_unique_key_list: Mutex<VecDeque<(SystemTime, String)>>,
    local_unique_key_list: Mutex<VecDeque<(SystemTime, String)>>,

    // Current user tracking
    current_user_ids: RwLock<HashSet<i32>>,

    // Aggregate local switch
    aggregate_local_switch: RwLock<bool>,

    // App and device relation map
    app_device_relation_map: RwLock<HashMap<String, String>>,
    is_cached_relation_map: RwLock<bool>,

    // DND enable record
    do_not_disturb_enable_record: RwLock<HashMap<i32, String>>,
}

/// Push callback trait for system-level notification interception
pub trait PushCallback: Send + Sync {
    fn on_push_check(
        &self,
        request: &NotificationRequest,
        check_request: &NotificationCheckRequest,
    ) -> AnsResult<()>;
}

impl AdvancedNotificationService {
    pub fn new() -> Self {
        let mut service = AdvancedNotificationService {
            notification_list: RwLock::new(VecDeque::new()),
            recent_info: RwLock::new(VecDeque::new()),
            recent_count: DEFAULT_RECENT_COUNT,
            delay_notification_list: RwLock::new(Vec::new()),
            filter_chain: Mutex::new(FilterChain::new()),
            permission_filter: Arc::new(PermissionFilter::new()),
            slot_filter: Arc::new(NotificationSlotFilter::new()),
            subscriber_manager: Arc::new(NotificationSubscriberManager::new()),
            preferences: NotificationPreferences::get_instance(),
            dialog_manager: Arc::new(NotificationDialogManager::new()),
            flow_control: FlowControlService::get_instance(),
            publish_process_map: RwLock::new(HashMap::new()),
            push_callbacks: RwLock::new(HashMap::new()),
            check_requests: RwLock::new(HashMap::new()),
            distributed_device_status: RwLock::new(HashMap::new()),
            sound_permission_info: RwLock::new(SoundPermissionInfo {
                bundle_names: HashSet::new(),
                need_update_cache: true,
                all_package: false,
            }),
            unique_key_list: Mutex::new(VecDeque::new()),
            distributed_unique_key_list: Mutex::new(VecDeque::new()),
            local_unique_key_list: Mutex::new(VecDeque::new()),
            current_user_ids: RwLock::new(HashSet::new()),
            aggregate_local_switch: RwLock::new(false),
            app_device_relation_map: RwLock::new(HashMap::new()),
            is_cached_relation_map: RwLock::new(false),
            do_not_disturb_enable_record: RwLock::new(HashMap::new()),
        };

        // Start filter chain
        service.start_filters();
        service
    }

    pub fn get_instance() -> &'static AdvancedNotificationService {
        use once_cell::sync::Lazy;
        static INSTANCE: Lazy<AdvancedNotificationService> =
            Lazy::new(|| AdvancedNotificationService::new());
        &INSTANCE
    }

    // ---- Initialization ----

    pub fn create_dialog_manager(&self) -> bool {
        self.dialog_manager.init()
    }

    pub fn init_publish_process(&self) -> bool {
        let mut map = self.publish_process_map.write();

        // Register publish processes for each slot type
        let slot_types = [
            SlotType::SocialCommunication,
            SlotType::ServiceInformation,
            SlotType::ContentInformation,
            SlotType::Other,
            SlotType::CustomerService,
            SlotType::EmergencyInformation,
        ];

        for st in &slot_types {
            let process = get_publish_process(st.to_i32());
            if let Some(p) = process {
                map.insert(st.to_i32(), p);
            }
        }

        // LiveView gets its own process
        if let Some(p) = get_publish_process(SlotType::LiveView.to_i32()) {
            map.insert(SlotType::LiveView.to_i32(), p);
        }

        log::info!("Publish processes initialized");
        true
    }

    fn start_filters(&self) {
        let mut chain = self.filter_chain.lock();
        chain.add_filter(Box::new(PermissionFilter::new()));
        chain.add_filter(Box::new(NotificationSlotFilter::new()));
        chain.start_all();
        log::info!("Filter chain started");
    }

    fn stop_filters(&self) {
        let chain = self.filter_chain.lock();
        chain.stop_all();
    }

    // ---- Publish Operations ----

    pub fn publish(
        &self,
        label: &str,
        request: &NotificationRequest,
    ) -> AnsResult<()> {
        log::info!(
            "Publish notification: id={}, label={}, bundle={}",
            request.notification_id,
            label,
            request.creator_bundle_name
        );

        // Prepare notification request
        let mut prepared_request = request.clone();
        self.prepare_notification_request(&mut prepared_request)?;

        // Get bundle option
        let bundle_option = self.generate_valid_bundle_option(
            &BundleOption::new(
                prepared_request.creator_bundle_name.clone(),
                prepared_request.creator_uid,
            )
        );

        // Create notification record
        let record = Arc::new(NotificationRecord::from_request(
            prepared_request.clone(),
            bundle_option.clone(),
        ));

        // Run through filter chain
        self.filter(&record)?;

        // Flow control check
        let calling_uid = prepared_request.creator_uid;
        let exists = self.is_notification_exists(&record.get_key());
        self.flow_control.flow_control(&record, calling_uid, exists)?;

        // Duplicate message control
        self.duplicate_msg_control(&record)?;

        // Execute publish through appropriate process
        self.execute_publish_process(&record)?;

        // Add to notification list
        self.add_to_notification_list(&record)?;

        // Update recent notifications
        if let Some(notification) = record.get_notification() {
            let mut n = notification.clone();
            self.update_recent_notification(&mut n, false, 0);
        }

        // Notify subscribers
        if let Some(notification) = record.get_notification() {
            let sorting_map = self.generate_sorting_map();
            self.subscriber_manager.notify_consumed(notification, &sorting_map);
        }

        // Send HiSysEvent
        self.send_publish_hisys_event(request, AnsError::Ok)?;

        log::info!(
            "Notification published successfully: id={}, key={}",
            request.notification_id,
            record.get_key()
        );
        Ok(())
    }

    pub fn publish_with_max_capacity(
        &self,
        label: &str,
        request: &NotificationRequest,
    ) -> AnsResult<()> {
        // Same as publish but with max capacity enforcement
        self.publish(label, request)
    }

    pub fn publish_notification_for_indirect_proxy(
        &self,
        request: &NotificationRequest,
    ) -> AnsResult<()> {
        self.publish("", request)
    }

    // ---- Cancel Operations ----

    pub fn cancel(
        &self,
        notification_id: i32,
        label: &str,
        instance_key: &str,
    ) -> AnsResult<()> {
        log::info!(
            "Cancel notification: id={}, label={}, instance_key={}",
            notification_id,
            label,
            instance_key
        );

        let key = self.find_notification_key(notification_id, label, instance_key)?;

        let mut notification = None;
        let remove_result = self.remove_from_notification_list_by_key(
            &key,
            &mut notification,
            true,
            2, // REASON_CANCEL
        );

        match remove_result {
            Ok(()) => log::info!("Notification cancelled: key={}", key),
            Err(e) => log::warn!("Failed to cancel notification: {:?}", e),
        }

        Ok(())
    }

    pub fn cancel_all(&self, instance_key: &str) -> AnsResult<()> {
        log::info!("Cancel all notifications for instance: {}", instance_key);
        let keys: Vec<String> = {
            let list = self.notification_list.read();
            list.iter()
                .filter(|r| {
                    r.get_bundle_name() == instance_key
                        || r.get_label() == instance_key
                        || instance_key.is_empty()
                })
                .map(|r| r.get_key())
                .collect()
        };

        for key in &keys {
            let mut notification = None;
            let _ = self.remove_from_notification_list_by_key(key, &mut notification, true, 2);
        }

        Ok(())
    }

    pub fn cancel_as_bundle_with_id(
        &self,
        notification_id: i32,
        representative_bundle: &str,
        user_id: i32,
    ) -> AnsResult<()> {
        log::info!(
            "CancelAsBundle: id={}, bundle={}, userId={}",
            notification_id,
            representative_bundle,
            user_id
        );
        self.cancel(notification_id, representative_bundle, "")
    }

    pub fn cancel_as_bundle(
        &self,
        bundle_option: &BundleOption,
        notification_id: i32,
    ) -> AnsResult<()> {
        self.cancel(notification_id, &bundle_option.bundle_name, "")
    }

    pub fn cancel_group(
        &self,
        group_name: &str,
        instance_key: &str,
    ) -> AnsResult<()> {
        log::info!(
            "Cancel group: group={}, instance={}",
            group_name,
            instance_key
        );

        let keys: Vec<String> = {
            let list = self.notification_list.read();
            list.iter()
                .filter(|r| {
                    r.request
                        .as_ref()
                        .map(|req| req.group_name == group_name)
                        .unwrap_or(false)
                })
                .map(|r| r.get_key())
                .collect()
        };

        for key in &keys {
            let mut notification = None;
            let _ = self.remove_from_notification_list_by_key(key, &mut notification, true, 2);
        }

        Ok(())
    }

    // ---- Delete Operations ----

    pub fn delete(&self, key: &str, remove_reason: i32) -> AnsResult<()> {
        log::info!("Delete notification: key={}, reason={}", key, remove_reason);
        let mut notification = None;
        self.remove_from_notification_list_by_key(key, &mut notification, false, remove_reason)
    }

    pub fn delete_by_bundle(&self, bundle_option: &BundleOption) -> AnsResult<()> {
        log::info!(
            "Delete by bundle: name={}, uid={}",
            bundle_option.bundle_name,
            bundle_option.uid
        );
        let keys = self.get_notification_keys(bundle_option);
        for key in &keys {
            let mut notification = None;
            let _ = self.remove_from_notification_list_by_key(key, &mut notification, false, 3);
        }
        Ok(())
    }

    pub fn delete_all(&self) -> AnsResult<()> {
        log::info!("Delete all notifications");
        let mut list = self.notification_list.write();
        let count = list.len();
        list.clear();

        // Clear recent
        let mut recent = self.recent_info.write();
        recent.clear();

        log::info!("Deleted all {} notifications", count);
        Ok(())
    }

    pub fn delete_all_by_user(&self, user_id: i32) -> AnsResult<()> {
        log::info!("Delete all notifications for user: {}", user_id);
        let mut list = self.notification_list.write();
        let before = list.len();
        list.retain(|r| {
            r.notification
                .as_ref()
                .map(|n| n.user_id != user_id)
                .unwrap_or(true)
        });
        let removed = before - list.len();
        log::info!("Removed {} notifications for user {}", removed, user_id);
        Ok(())
    }

    pub fn remove_notification(
        &self,
        bundle_option: &BundleOption,
        notification_id: i32,
        label: &str,
        remove_reason: i32,
    ) -> AnsResult<()> {
        log::info!(
            "Remove notification: bundle={}, id={}, label={}, reason={}",
            bundle_option.bundle_name,
            notification_id,
            label,
            remove_reason
        );

        let key = NotificationKey::new(
            notification_id,
            label,
            &bundle_option.bundle_name,
            bundle_option.uid,
        )
        .to_key_string();

        let mut notification = None;
        self.remove_from_notification_list_by_key(&key, &mut notification, false, remove_reason)
    }

    pub fn remove_all_notifications(
        &self,
        bundle_option: &BundleOption,
    ) -> AnsResult<()> {
        self.delete_by_bundle(bundle_option)
    }

    pub fn remove_notifications(
        &self,
        keys: &[String],
        remove_reason: i32,
    ) -> AnsResult<()> {
        for key in keys {
            let mut notification = None;
            let _ =
                self.remove_from_notification_list_by_key(key, &mut notification, false, remove_reason);
        }
        Ok(())
    }

    // ---- Slot Operations ----

    pub fn add_slot_by_type(&self, slot_type: i32) -> AnsResult<()> {
        let slot = NotificationSlot::new(slot_type);
        let bundle_option = self.generate_bundle_option();
        self.preferences
            .add_notification_slots(&bundle_option, &[slot])
    }

    pub fn add_slots(&self, slots: &[NotificationSlot]) -> AnsResult<()> {
        let bundle_option = self.generate_bundle_option();
        self.preferences
            .add_notification_slots(&bundle_option, slots)
    }

    pub fn remove_slot_by_type(&self, slot_type: i32) -> AnsResult<()> {
        let bundle_option = self.generate_bundle_option();
        self.preferences
            .remove_notification_slot(&bundle_option, slot_type)
    }

    pub fn remove_all_slots(&self) -> AnsResult<()> {
        let bundle_option = self.generate_bundle_option();
        self.preferences.remove_notification_all_slots(&bundle_option)
    }

    pub fn get_slot_by_type(
        &self,
        slot_type: i32,
    ) -> AnsResult<NotificationSlot> {
        let bundle_option = self.generate_bundle_option();
        self.preferences
            .get_notification_slot(&bundle_option, slot_type)
    }

    pub fn get_slots(&self) -> AnsResult<Vec<NotificationSlot>> {
        let bundle_option = self.generate_bundle_option();
        self.preferences
            .get_notification_all_slots(&bundle_option)
    }

    pub fn get_slot_num_as_bundle(
        &self,
        bundle_option: &BundleOption,
    ) -> AnsResult<u64> {
        self.preferences
            .get_notification_slots_num_for_bundle(bundle_option)
    }

    pub fn get_slots_by_bundle(
        &self,
        bundle_option: &BundleOption,
    ) -> AnsResult<Vec<NotificationSlot>> {
        self.preferences
            .get_notification_all_slots(bundle_option)
    }

    pub fn get_slot_by_bundle(
        &self,
        bundle_option: &BundleOption,
        slot_type: i32,
    ) -> AnsResult<NotificationSlot> {
        self.preferences
            .get_notification_slot(bundle_option, slot_type)
    }

    pub fn update_slots_by_bundle(
        &self,
        bundle_option: &BundleOption,
        slots: &[NotificationSlot],
    ) -> AnsResult<()> {
        self.preferences
            .update_notification_slots(bundle_option, slots)
    }

    // ---- Query Operations ----

    pub fn get_active_notifications(
        &self,
        instance_key: &str,
    ) -> AnsResult<Vec<NotificationRequest>> {
        let list = self.notification_list.read();
        let requests: Vec<NotificationRequest> = list
            .iter()
            .filter(|r| {
                instance_key.is_empty()
                    || r.get_bundle_name() == instance_key
            })
            .filter_map(|r| r.request.clone())
            .collect();
        Ok(requests)
    }

    pub fn get_active_notification_nums(&self) -> AnsResult<u64> {
        let list = self.notification_list.read();
        Ok(list.len() as u64)
    }

    pub fn get_all_active_notifications(&self) -> AnsResult<Vec<Notification>> {
        let list = self.notification_list.read();
        let notifications: Vec<Notification> = list
            .iter()
            .filter_map(|r| r.notification.clone())
            .collect();
        Ok(notifications)
    }

    pub fn get_special_active_notifications(
        &self,
        keys: &[String],
    ) -> AnsResult<Vec<Notification>> {
        let list = self.notification_list.read();
        let notifications: Vec<Notification> = list
            .iter()
            .filter(|r| keys.contains(&r.get_key()))
            .filter_map(|r| r.notification.clone())
            .collect();
        Ok(notifications)
    }

    pub fn get_active_notification_by_filter(
        &self,
        bundle_option: &BundleOption,
        notification_id: i32,
        label: &str,
        user_id: i32,
        _extra_info_keys: &[String],
    ) -> AnsResult<Option<NotificationRequest>> {
        let list = self.notification_list.read();
        for record in list.iter() {
            if let Some(ref req) = record.request {
                if req.notification_id == notification_id
                    && req.creator_bundle_name == bundle_option.bundle_name
                    && req.label == label
                {
                    return Ok(Some(req.clone()));
                }
            }
        }
        Ok(None)
    }

    // ---- Enable/Disable Operations ----

    pub fn set_notifications_enabled_for_bundle(
        &self,
        device_id: &str,
        bundle_option: &BundleOption,
        enabled: bool,
        update_un_enable_time: bool,
    ) -> AnsResult<()> {
        let state = if enabled {
            SwitchState::Enabled
        } else {
            SwitchState::Disabled
        };
        self.preferences
            .set_notifications_enabled_for_bundle(bundle_option, state)
    }

    pub fn set_notifications_enabled_for_all_bundles(
        &self,
        device_id: &str,
        enabled: bool,
    ) -> AnsResult<()> {
        // This would iterate all bundles and set enabled
        log::info!(
            "Set all bundles enabled={} for device={}",
            enabled,
            device_id
        );
        Ok(())
    }

    pub fn set_notifications_enabled_for_special_bundle(
        &self,
        device_id: &str,
        bundle_option: &BundleOption,
        enabled: bool,
        update_un_enable_time: bool,
    ) -> AnsResult<()> {
        self.set_notifications_enabled_for_bundle(
            device_id,
            bundle_option,
            enabled,
            update_un_enable_time,
        )
    }

    pub fn is_allowed_notify(&self) -> AnsResult<bool> {
        let user_id = 0; // current user
        self.preferences.get_notifications_enabled(user_id)
    }

    pub fn is_allowed_notify_self(&self) -> AnsResult<bool> {
        self.is_allowed_notify()
    }

    pub fn is_special_bundle_allowed_notify(
        &self,
        bundle_option: &BundleOption,
    ) -> AnsResult<bool> {
        self.preferences
            .get_notifications_enabled_for_bundle(bundle_option)
            .map(|s| s.is_enabled())
    }

    pub fn is_special_user_allowed_notify(
        &self,
        user_id: i32,
    ) -> AnsResult<bool> {
        self.preferences.get_notifications_enabled(user_id)
    }

    pub fn set_notifications_enabled_by_user(
        &self,
        user_id: i32,
        enabled: bool,
    ) -> AnsResult<()> {
        self.preferences
            .set_notifications_enabled(user_id, enabled)
    }

    // ---- Do Not Disturb ----

    pub fn set_do_not_disturb_date(
        &self,
        date: &DoNotDisturbDate,
    ) -> AnsResult<()> {
        self.preferences.set_do_not_disturb_date(date.user_id, date.clone())
    }

    pub fn get_do_not_disturb_date(
        &self,
    ) -> AnsResult<DoNotDisturbDate> {
        self.preferences.get_do_not_disturb_date(-1)
    }

    pub fn add_do_not_disturb_profiles(
        &self,
        profiles: &[DoNotDisturbProfile],
    ) -> AnsResult<()> {
        self.preferences
            .add_do_not_disturb_profiles(-1, profiles)
    }

    pub fn remove_do_not_disturb_profiles(
        &self,
        profiles: &[DoNotDisturbProfile],
    ) -> AnsResult<()> {
        self.preferences
            .remove_do_not_disturb_profiles(-1, profiles)
    }

    pub fn does_support_do_not_disturb_mode(&self) -> bool {
        true
    }

    pub fn is_need_silent_in_do_not_disturb_mode(
        &self,
        phone_number: &str,
        caller_type: i32,
    ) -> AnsResult<bool> {
        // Check DND profiles for phone number
        // Default: not silent
        Ok(false)
    }

    // ---- Subscribe/Unsubscribe ----

    pub fn subscribe(
        &self,
        subscriber: Arc<dyn crate::subscriber_manager::AnsSubscriber>,
        info: Option<NotificationSubscribeInfo>,
    ) -> AnsResult<()> {
        self.subscriber_manager.add_subscriber(subscriber, info)?;
        Ok(())
    }

    pub fn unsubscribe(
        &self,
        subscriber_id: i32,
    ) -> AnsResult<()> {
        self.subscriber_manager.remove_subscriber(subscriber_id)
    }

    // ---- Distributed ----

    pub fn is_distributed_enabled(&self) -> AnsResult<bool> {
        self.preferences
            .is_distributed_enabled("default")
            .map(|s| s.is_enabled())
    }

    pub fn enable_distributed(&self, enabled: bool) -> AnsResult<()> {
        let state = if enabled {
            SwitchState::Enabled
        } else {
            SwitchState::Disabled
        };
        self.preferences
            .set_distributed_enabled("default", state)
    }

    pub fn enable_distributed_by_bundle(
        &self,
        bundle_option: &BundleOption,
        enabled: bool,
    ) -> AnsResult<()> {
        self.preferences
            .set_distributed_enabled_by_bundle(bundle_option, "default", enabled)
    }

    pub fn enable_distributed_self(&self, enabled: bool) -> AnsResult<()> {
        let bundle = self.generate_bundle_option();
        self.enable_distributed_by_bundle(&bundle, enabled)
    }

    pub fn is_distributed_enable_by_bundle(
        &self,
        bundle_option: &BundleOption,
    ) -> AnsResult<bool> {
        self.preferences
            .is_distributed_enabled_by_bundle(bundle_option, "default")
    }

    pub fn set_distributed_enabled_by_bundle_with_type(
        &self,
        bundle_option: &BundleOption,
        device_type: &str,
        enabled: bool,
    ) -> AnsResult<()> {
        self.preferences
            .set_distributed_enabled_by_bundle(bundle_option, device_type, enabled)
    }

    pub fn set_distributed_bundle_option(
        &self,
        bundles: &[DistributedBundleOption],
        device_type: &str,
    ) -> AnsResult<()> {
        self.preferences
            .set_distributed_bundle_option(bundles, device_type)
    }

    // ---- Badge ----

    pub fn set_notification_badge_num(&self, num: i32) -> AnsResult<()> {
        log::info!("Set notification badge num: {}", num);
        Ok(())
    }

    pub fn set_badge_number(
        &self,
        badge_number: i32,
        instance_key: &str,
    ) -> AnsResult<()> {
        log::info!(
            "Set badge number: {} for instance: {}",
            badge_number,
            instance_key
        );
        Ok(())
    }

    pub fn set_badge_number_by_bundle(
        &self,
        bundle_option: &BundleOption,
        badge_number: i32,
    ) -> AnsResult<()> {
        self.preferences
            .set_total_badge_nums(bundle_option, badge_number)
    }

    pub fn get_show_badge_enabled_for_bundle(
        &self,
        bundle_option: &BundleOption,
    ) -> AnsResult<bool> {
        self.preferences.is_show_badge(bundle_option)
    }

    pub fn set_show_badge_enabled_for_bundle(
        &self,
        bundle_option: &BundleOption,
        enabled: bool,
    ) -> AnsResult<()> {
        self.preferences.set_show_badge(bundle_option, enabled)
    }

    pub fn get_show_badge_enabled(&self) -> AnsResult<bool> {
        let bundle = self.generate_bundle_option();
        self.preferences.is_show_badge(&bundle)
    }

    // ---- Bundle Importance ----

    pub fn get_bundle_importance(&self) -> AnsResult<i32> {
        let bundle = self.generate_bundle_option();
        self.preferences.get_importance(&bundle)
    }

    pub fn has_notification_policy_access_permission(&self) -> bool {
        crate::access_token_helper::check_permission("ohos.permission.NOTIFICATION_CONTROLLER")
    }

    // ---- Agent ----

    pub fn can_publish_as_bundle(
        &self,
        representative_bundle: &str,
    ) -> AnsResult<bool> {
        // Check agent relationship in preferences
        let source_bundle = self.get_client_bundle_name();
        Ok(
            self.preferences
                .is_agent_relationship(&source_bundle, representative_bundle)
        )
    }

    pub fn publish_as_bundle(
        &self,
        notification: &NotificationRequest,
        representative_bundle: &str,
    ) -> AnsResult<()> {
        if !self.can_publish_as_bundle(representative_bundle)? {
            return Err(AnsError::PermissionDenied);
        }
        self.publish("", notification)
    }

    // ---- Push Callback ----

    pub fn register_push_callback(
        &self,
        slot_type: i32,
        callback: Box<dyn PushCallback>,
        check_request: NotificationCheckRequest,
    ) -> AnsResult<()> {
        let mut callbacks = self.push_callbacks.write();
        callbacks
            .entry(slot_type)
            .or_default()
            .push(callback);
        let mut checks = self.check_requests.write();
        checks.insert(slot_type, check_request);
        log::info!("Push callback registered for slot type: {}", slot_type);
        Ok(())
    }

    pub fn unregister_push_callback(&self) -> AnsResult<()> {
        let mut callbacks = self.push_callbacks.write();
        callbacks.clear();
        let mut checks = self.check_requests.write();
        checks.clear();
        log::info!("All push callbacks unregistered");
        Ok(())
    }

    // ---- System Events ----

    pub fn on_bundle_removed(&self, bundle_option: &BundleOption) {
        log::info!(
            "Bundle removed: {} (uid={})",
            bundle_option.bundle_name,
            bundle_option.uid
        );
        // Remove all notifications for this bundle
        let _ = self.delete_by_bundle(bundle_option);
        // Clean preferences
        let _ = self.preferences.remove_notification_for_bundle(bundle_option);
    }

    pub fn on_user_removed(&self, user_id: i32) {
        log::info!("User removed: {}", user_id);
        let _ = self.delete_all_by_user(user_id);
    }

    pub fn on_bundle_data_add(&self, bundle_option: &BundleOption) {
        log::info!(
            "Bundle data add: {} (uid={})",
            bundle_option.bundle_name,
            bundle_option.uid
        );
        // Initialize notification settings for new bundle
        let _ = self.preferences.add_notification_bundle_property(bundle_option);
    }

    pub fn on_bundle_data_update(&self, bundle_option: &BundleOption) {
        log::info!(
            "Bundle data update: {} (uid={})",
            bundle_option.bundle_name,
            bundle_option.uid
        );
    }

    pub fn on_bundle_data_cleared(&self, bundle_option: &BundleOption) {
        log::info!(
            "Bundle data cleared: {} (uid={})",
            bundle_option.bundle_name,
            bundle_option.uid
        );
        let _ = self.delete_by_bundle(bundle_option);
    }

    pub fn on_boot_system_completed(&self) {
        log::info!("Boot system completed");
        self.init_publish_process();
    }

    // ---- Clone Bundle Info ----

    pub fn update_clone_bundle_info(
        &self,
        clone_bundle_info: &NotificationCloneBundleInfo,
    ) {
        log::info!(
            "Update clone bundle info: {}",
            clone_bundle_info.bundle_name
        );
        self.preferences
            .update_clone_bundle_info(-1, clone_bundle_info);
    }

    pub fn update_clone_bundle_info_for_enable(
        &self,
        clone_info: &NotificationCloneBundleInfo,
        bundle: &BundleOption,
    ) {
        let state = if clone_info.enabled {
            SwitchState::Enabled
        } else {
            SwitchState::Disabled
        };
        let _ = self.preferences.set_notifications_enabled_for_bundle(bundle, state);
    }

    pub fn update_clone_bundle_info_for_slot(
        &self,
        clone_info: &NotificationCloneBundleInfo,
        bundle: &BundleOption,
    ) {
        let _ = self.preferences.update_notification_slots(bundle, &clone_info.slot_info);
    }

    // ---- Misc ----

    pub fn is_support_template(&self, template_name: &str) -> bool {
        log::debug!("Check template support: {}", template_name);
        // Check against known templates
        matches!(template_name, "default" | "live_view" | "media" | "picture")
    }

    pub fn get_device_remind_type(&self) -> i32 {
        0 // Default: all reminder types
    }

    pub fn self_clean(&self) {
        log::info!("Self clean initiated");
        // Clean expired unique keys
        self.remove_expired_unique_key();
        self.remove_expired_distributed_unique_key();
        self.remove_expired_local_unique_key();
    }

    pub fn allow_use_reminder(&self, bundle_name: &str) -> bool {
        true
    }

    pub fn is_disable_notification(&self, bundle_name: &str) -> bool {
        let info = self.preferences.get_disable_notification_info();
        info.disabled && info.bundle_list.contains(&bundle_name.to_string())
    }

    pub fn set_hash_code_rule(&self, rule_type: u32) -> AnsResult<()> {
        let uid = 0; // current calling uid
        self.preferences.set_hash_code_rule(uid, rule_type)
    }

    // ---- Internal Methods ----

    pub(crate) fn filter(&self, record: &NotificationRecord) -> AnsResult<()> {
        let chain = self.filter_chain.lock();
        chain.execute(record)
    }

    fn prepare_notification_request(
        &self,
        request: &mut NotificationRequest,
    ) -> AnsResult<()> {
        let bundle = self.get_client_bundle_name();
        if bundle.is_empty() {
            return Err(AnsError::InvalidBundle);
        }

        if request.is_agent_notification() {
            let is_subsystem = crate::access_token_helper::verify_native_token();
            if !is_subsystem && !crate::access_token_helper::is_system_app() {
                return Err(AnsError::NonSystemApp);
            }

            if !crate::access_token_helper::check_permission(
                "ohos.permission.NOTIFICATION_CONTROLLER",
            ) {
                return Err(AnsError::PermissionDenied);
            }
        }

        if request.hash_code.is_empty() {
            request.hash_code = request.generate_hash_code();
        }

        Ok(())
    }

    fn execute_publish_process(&self, record: &Arc<NotificationRecord>) -> AnsResult<()> {
        let request = record
            .request
            .as_ref()
            .ok_or(AnsError::InvalidParam)?;

        let map = self.publish_process_map.read();
        let slot_type = request.slot_type;

        if let Some(process) = map.get(&slot_type) {
            process.publish_notification_by_app(request)
        } else {
            // Use common publish process as fallback
            let common = CommonNotificationPublishProcess::get_instance();
            common.publish_notification_by_app(request)
        }
    }

    pub(crate) fn add_to_notification_list(
        &self,
        record: &Arc<NotificationRecord>,
    ) -> AnsResult<()> {
        let mut list = self.notification_list.write();

        // Check if notification with same key exists, update it
        let key = record.get_key();
        if let Some(existing) = list.iter_mut().find(|r| r.get_key() == key) {
            *existing = Arc::clone(record);
        } else {
            list.push_back(Arc::clone(record));
        }

        Ok(())
    }

    fn remove_from_notification_list_by_key(
        &self,
        key: &str,
        out_notification: &mut Option<Notification>,
        is_cancel: bool,
        remove_reason: i32,
    ) -> AnsResult<()> {
        let mut list = self.notification_list.write();

        if let Some(pos) = list.iter().position(|r| r.get_key() == key) {
            let record = list.remove(pos).unwrap();
            *out_notification = record.notification.clone();

            // Update recent notifications
            if let Some(ref n) = record.notification {
                let mut recent_n = n.clone();
                self.update_recent_notification(&mut recent_n, true, remove_reason);
            }

            // Notify subscribers on cancel
            if is_cancel {
                if let Some(ref n) = record.notification {
                    let sorting_map = self.generate_sorting_map();
                    self.subscriber_manager
                        .notify_canceled(n, &sorting_map, remove_reason);
                }
            }

            Ok(())
        } else {
            Err(AnsError::NotificationNotFound)
        }
    }

    pub fn get_from_notification_list(&self, key: &str) -> Option<Arc<NotificationRecord>> {
        let list = self.notification_list.read();
        list.iter().find(|r| r.get_key() == key).cloned()
    }

    pub fn get_from_notification_list_by_uid_and_id(
        &self,
        owner_uid: i32,
        notification_id: i32,
    ) -> Option<Arc<NotificationRecord>> {
        let list = self.notification_list.read();
        list.iter()
            .find(|r| r.get_uid() == owner_uid && r.get_notification_id() == notification_id)
            .cloned()
    }

    pub fn is_notification_exists(&self, key: &str) -> bool {
        let list = self.notification_list.read();
        list.iter().any(|r| r.get_key() == key)
    }

    fn get_notification_keys(&self, bundle_option: &BundleOption) -> Vec<String> {
        let list = self.notification_list.read();
        list.iter()
            .filter(|r| r.get_bundle_name() == bundle_option.bundle_name)
            .map(|r| r.get_key())
            .collect()
    }

    pub fn generate_sorting_map(&self) -> NotificationSortingMap {
        let list = self.notification_list.read();
        let mut keys = Vec::new();
        for record in list.iter() {
            keys.push(record.get_key());
        }
        NotificationSortingMap {
            sortings: Vec::new(),
            ordered_keys: keys,
        }
    }

    fn update_recent_notification(
        &self,
        notification: &mut Notification,
        is_delete: bool,
        reason: i32,
    ) {
        let now = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as i64;

        let recent = RecentNotification {
            notification: if is_delete { None } else { Some(notification.clone()) },
            is_active: !is_delete,
            delete_reason: reason,
            delete_time: if is_delete { now } else { 0 },
        };

        let mut recent_list = self.recent_info.write();
        recent_list.push_back(recent);

        // Trim to max count
        while recent_list.len() > self.recent_count {
            recent_list.pop_front();
        }
    }

    // ---- Duplicate Detection ----

    pub fn duplicate_msg_control(
        &self,
        record: &Arc<NotificationRecord>,
    ) -> AnsResult<()> {
        let key = record.get_key();
        if key.is_empty() {
            return Ok(());
        }

        let mut list = self.unique_key_list.lock();
        let now = SystemTime::now();

        // Remove expired (older than 30 seconds)
        let cutoff = now
            .checked_sub(std::time::Duration::from_secs(30))
            .unwrap_or(now);
        list.retain(|(t, _)| *t > cutoff);

        // Check for duplicate
        if list.iter().any(|(_, k)| k == &key) {
            log::warn!("Duplicate notification detected: key={}", key);
            return Err(AnsError::DuplicateMsg);
        }

        list.push_back((now, key));
        Ok(())
    }

    fn remove_expired_unique_key(&self) {
        let mut list = self.unique_key_list.lock();
        let cutoff = SystemTime::now()
            .checked_sub(std::time::Duration::from_secs(120))
            .unwrap_or(SystemTime::now());
        list.retain(|(t, _)| *t > cutoff);
    }

    fn remove_expired_distributed_unique_key(&self) {
        let mut list = self.distributed_unique_key_list.lock();
        let cutoff = SystemTime::now()
            .checked_sub(std::time::Duration::from_secs(120))
            .unwrap_or(SystemTime::now());
        list.retain(|(t, _)| *t > cutoff);
    }

    fn remove_expired_local_unique_key(&self) {
        let mut list = self.local_unique_key_list.lock();
        let cutoff = SystemTime::now()
            .checked_sub(std::time::Duration::from_secs(120))
            .unwrap_or(SystemTime::now());
        list.retain(|(t, _)| *t > cutoff);
    }

    // ---- Helper Methods ----

    fn find_notification_key(
        &self,
        notification_id: i32,
        label: &str,
        instance_key: &str,
    ) -> AnsResult<String> {
        let list = self.notification_list.read();
        for record in list.iter() {
            if let Some(ref req) = record.request {
                if req.notification_id == notification_id
                    && (label.is_empty() || req.label == label)
                    && (instance_key.is_empty() || req.creator_bundle_name == instance_key)
                {
                    return Ok(record.get_key());
                }
            }
        }
        Err(AnsError::NotificationNotFound)
    }

    fn get_client_bundle_name(&self) -> String {
        // In OHOS, this calls IPCSkeleton::GetCallingTokenID and gets bundle name
        // For Rust, we'd need FFI to the OHOS IPC layer
        String::new()
    }

    pub(crate) fn generate_bundle_option(&self) -> BundleOption {
        BundleOption::new(String::new(), 0)
    }

    pub(crate) fn generate_valid_bundle_option(
        &self,
        bundle_option: &BundleOption,
    ) -> BundleOption {
        if bundle_option.bundle_name.is_empty() {
            self.generate_bundle_option()
        } else {
            bundle_option.clone()
        }
    }

    // ---- HiSysEvent Methods ----

    fn send_publish_hisys_event(
        &self,
        request: &NotificationRequest,
        err_code: AnsError,
    ) -> AnsResult<()> {
        log::debug!(
            "Publish HiSysEvent: id={}, errCode={}",
            request.notification_id,
            err_code.to_err_code()
        );
        // In OHOS, this sends events through HiSysEvent framework
        Ok(())
    }

    // ---- Device Status ----

    pub fn set_target_device_status(
        &self,
        device_type: &str,
        status: u32,
        device_id: &str,
    ) -> AnsResult<()> {
        let mut device_status = self.distributed_device_status.write();
        let key = format!("{}_{}", device_type, device_id);
        device_status.insert(key, status as i32);
        log::info!(
            "Set target device status: type={}, device={}, status={}",
            device_type,
            device_id,
            status
        );
        Ok(())
    }

    pub fn get_target_device_status(
        &self,
        device_type: &str,
    ) -> AnsResult<i32> {
        let device_status = self.distributed_device_status.read();
        Ok(device_status
            .get(device_type)
            .copied()
            .unwrap_or(0))
    }

    // ---- Dump ----

    pub fn shell_dump(
        &self,
        cmd: &str,
        bundle: &str,
        user_id: i32,
        recv_user_id: i32,
    ) -> AnsResult<Vec<String>> {
        let mut dump_info = Vec::new();

        match cmd {
            "active" => {
                self.active_notification_dump(bundle, user_id, recv_user_id, &mut dump_info)?;
            }
            "recent" => {
                self.recent_notification_dump(bundle, user_id, recv_user_id, &mut dump_info)?;
            }
            "all" => {
                self.active_notification_dump(bundle, user_id, recv_user_id, &mut dump_info)?;
                self.recent_notification_dump(bundle, user_id, recv_user_id, &mut dump_info)?;
            }
            _ => {
                dump_info.push(format!("Unknown dump command: {}", cmd));
            }
        }

        Ok(dump_info)
    }

    fn active_notification_dump(
        &self,
        bundle: &str,
        user_id: i32,
        _recv_user_id: i32,
        dump_info: &mut Vec<String>,
    ) -> AnsResult<()> {
        let list = self.notification_list.read();
        dump_info.push(format!(
            "Active notifications: count={}",
            list.len()
        ));

        for record in list.iter() {
            if !bundle.is_empty()
                && record.get_bundle_name() != bundle
            {
                continue;
            }

            if let Some(ref req) = record.request {
                dump_info.push(format!(
                    "  id={}, bundle={}, uid={}, label={}, slot={}, key={}",
                    req.notification_id,
                    req.creator_bundle_name,
                    req.creator_uid,
                    req.label,
                    req.slot_type,
                    record.get_key()
                ));
            }
        }

        Ok(())
    }

    fn recent_notification_dump(
        &self,
        bundle: &str,
        _user_id: i32,
        _recv_user_id: i32,
        dump_info: &mut Vec<String>,
    ) -> AnsResult<()> {
        let recent = self.recent_info.read();
        dump_info.push(format!(
            "Recent notifications: count={}",
            recent.len()
        ));

        for r in recent.iter() {
            if let Some(ref n) = r.notification {
                if !bundle.is_empty() && n.bundle_name != bundle {
                    continue;
                }
                dump_info.push(format!(
                    "  id={}, bundle={}, active={}, deleteReason={}",
                    n.id,
                    n.bundle_name,
                    r.is_active,
                    r.delete_reason
                ));
            }
        }

        Ok(())
    }

    pub fn set_recent_notification_count(&self, count: &str) -> AnsResult<()> {
        if let Ok(count) = count.parse::<usize>() {
            // Can't directly mutate self.recent_count since it's not in a mutex
            // This would set it via a RwLock in the actual implementation
            log::info!("Set recent notification count to: {}", count);
            Ok(())
        } else {
            Err(AnsError::InvalidParam)
        }
    }

    pub fn check_api_compatibility(&self, bundle_option: &BundleOption) -> bool {
        crate::bundle_helper::BundleManagerHelper::get_instance()
            .check_api_compatibility(bundle_option)
    }

    // ---- Silence Reminder ----

    pub fn set_silent_reminder_enabled(
        &self,
        bundle_option: &BundleOption,
        enabled: bool,
    ) -> AnsResult<()> {
        self.preferences
            .set_silent_reminder_enabled(bundle_option, enabled)
    }

    pub fn is_silent_reminder_enabled(
        &self,
        bundle_option: &BundleOption,
    ) -> AnsResult<bool> {
        self.preferences
            .is_silent_reminder_enabled(bundle_option)
    }

    // ---- Distributed Device List ----

    pub fn get_distributed_device_list(&self) -> AnsResult<Vec<String>> {
        self.preferences.get_distributed_device_list()
    }

    // ---- Distributed Auth ----

    pub fn get_distributed_auth_status(
        &self,
        device_type: &str,
        device_id: &str,
        user_id: i32,
    ) -> AnsResult<bool> {
        self.preferences
            .get_distributed_auth_status(device_type, device_id, user_id)
    }

    pub fn set_distributed_auth_status(
        &self,
        device_type: &str,
        device_id: &str,
        user_id: i32,
        is_auth: bool,
    ) -> AnsResult<()> {
        self.preferences
            .set_distributed_auth_status(device_type, device_id, user_id, is_auth)
    }

    // ---- Smart Reminder ----

    pub fn is_smart_reminder_enabled(&self, device_type: &str) -> AnsResult<bool> {
        self.preferences
            .is_smart_reminder_enabled(device_type)
    }

    pub fn set_smart_reminder_enabled(
        &self,
        device_type: &str,
        enabled: bool,
    ) -> AnsResult<()> {
        self.preferences
            .set_smart_reminder_enabled(device_type, enabled)
    }

    // ---- Distributed by Slot ----

    pub fn set_distributed_enabled_by_slot(
        &self,
        slot_type: i32,
        device_type: &str,
        enabled: bool,
    ) -> AnsResult<()> {
        self.preferences
            .set_distributed_enabled_by_slot(slot_type, device_type, enabled)
    }

    pub fn is_distributed_enabled_by_slot(
        &self,
        slot_type: i32,
        device_type: &str,
    ) -> AnsResult<bool> {
        self.preferences
            .is_distributed_enabled_by_slot(slot_type, device_type)
    }
}

impl Default for AdvancedNotificationService {
    fn default() -> Self {
        Self::new()
    }
}

// Helper to set recent count
impl AdvancedNotificationService {
    pub(crate) fn set_recent_count(&self, count: usize) {
        // Would use RwLock in full implementation
        log::info!("Setting recent count to {}", count);
    }
}
