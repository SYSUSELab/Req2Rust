pub use crate::*;

// 实现通知发布流程（普通和实时视图），包含请求准备、过滤、流控和定时器设置。

use crate::flow_control::FlowControlService;
use crate::config::NotificationConfigParse;
use crate::timers::TimerManager;
use crate::preferences::NotificationPreferences;
use crate::subscriber::SubscriberManager;
use crate::access_token_helper::AccessTokenHelper;
use crate::bundle_manager;
use crate::ERR_ANS_NON_SYSTEM_APP;
use crate::ERR_ANS_PERMISSION_DENIED;
use crate::ERR_ANS_INVALID_UID;
use crate::ERR_ANS_PREFERENCES_NOTIFICATION_BUNDLE_NOT_EXIST;
use crate::ERR_ANS_PREFERENCES_NOTIFICATION_SLOT_TYPE_NOT_EXIST;
use crate::ERR_ANS_PREFERENCES_NOTIFICATION_SLOT_NOT_EXIST;
use crate::ERR_ANS_TASK_ERR;
use crate::ERR_ANS_OVER_MAX_ACTIVE_PERSECOND;
use crate::ERR_ANS_OVER_MAX_UPDATE_PERSECOND;

// unit_id: unit.rust.publish.process.struct
// description: 定义发布流程上下文，持有对所需服务的依赖引用，用于执行通知发布的各项检查和操作。
// BEGIN GENERATED BODY unit.rust.publish.process.struct
pub struct PublishProcess {
    pub(crate) access_token_helper: crate::access_token_helper::AccessTokenHelper,
    pub(crate) preferences: crate::preferences::NotificationPreferences,
    pub(crate) flow_control: crate::flow_control::FlowControlService,
    pub(crate) timer_manager: crate::timers::TimerManager,
    pub(crate) subscriber_manager: crate::subscriber::SubscriberManager,
    pub(crate) config: crate::config::NotificationConfigParse,
    pub(crate) local_live_view_subscriber_manager: crate::subscriber::LocalLiveViewSubscriberManager,
}
// END GENERATED BODY unit.rust.publish.process.struct

// unit_id: unit.rust.publish.process.impl_new
// description: 为 PublishProcess 提供构造函数，接收所有依赖项并组装实例。
// BEGIN GENERATED BODY unit.rust.publish.process.impl_new
impl PublishProcess {
    pub fn new(
        access_token_helper: AccessTokenHelper,
        preferences: NotificationPreferences,
        flow_control: FlowControlService,
        timer_manager: TimerManager,
        subscriber_manager: SubscriberManager,
        config: NotificationConfigParse,
        local_live_view_subscriber_manager: crate::subscriber::LocalLiveViewSubscriberManager,
    ) -> Self {
        PublishProcess {
            access_token_helper,
            preferences,
            flow_control,
            timer_manager,
            subscriber_manager,
            config,
            local_live_view_subscriber_manager,
        }
    }
}
// END GENERATED BODY unit.rust.publish.process.impl_new

// unit_id: unit.rust.publish.process.common
// description: 实现非实时视图的通知发布流程。依次执行请求准备（代理通知权限、creator/owner 字段填充、代理关系）、权限过滤（bundle 启用状态、API 兼容性回退、slot forceControl）、槽位过滤（分配有效槽位并应用设置）、流控（全局和 per-app 每秒限制）、in-progress 标志清除（非系统应用的非 live view 强制为 false）、定时器设置（8h finish、4h update、auto-delete）。任何步骤失败立即返回相应 ErrCode。
// requirements_refs: requirements://ans/interfaces/if_include_advanced_notification_service_h_function_advancednotificationservice_publishinnotificationlist_1533
// BEGIN GENERATED BODY unit.rust.publish.process.common
impl PublishProcess {
    fn prepare_common(&self, record: &mut NotificationRecord) -> Result<(), ErrCode> {
        let bundle_opt = &record.bundle_option;
        if bundle_opt.uid < crate::DEFAULT_UID { return Err(ERR_ANS_INVALID_UID); }
        let calling_uid = self.access_token_helper.get_calling_uid();
        let calling_pid = self.access_token_helper.get_calling_pid();
        let calling_bundle_name = self.access_token_helper.get_client_bundle_name();

        let is_standard_system = self.access_token_helper.is_system_app()
            || self.access_token_helper.verify_native_token();
        record.is_thirdparty = !is_standard_system;

        if record.request.is_agent_notification {
            if !is_standard_system {
                return Err(crate::ERR_ANS_NON_SYSTEM_APP);
            }
            if !self.access_token_helper.check_permission("OHOS_PERMISSION_NOTIFICATION_CONTROLLER")
                || !self.access_token_helper.check_permission("OHOS_PERMISSION_NOTIFICATION_AGENT_CONTROLLER")
            {
                return Err(crate::ERR_ANS_PERMISSION_DENIED);
            }
        }

        let calling_uid = self.access_token_helper.get_calling_uid();
        let calling_pid = self.access_token_helper.get_calling_pid();
        let calling_bundle_name = self.access_token_helper.get_client_bundle_name();

        record.request.creator_uid = calling_uid;
        record.request.creator_pid = calling_pid;
        record.request.creator_bundle_name = calling_bundle_name.clone();

        record.request.creator_user_id = crate::os_account_helper::get_os_account_local_id_from_uid(calling_uid)?;

        if record.request.owner_uid == crate::DEFAULT_UID {
            record.request.owner_uid = calling_uid;
        }
        if record.request.owner_bundle_name.is_empty() {
            record.request.owner_bundle_name = calling_bundle_name.clone();
        }

        if !record.request.is_agent_notification {
            let source_bundle_name = &bundle_opt.bundle_name;
            if !source_bundle_name.is_empty() {
                match self.preferences.is_agent_relationship(&calling_bundle_name, source_bundle_name) {
                    Ok(true) => {
                        if bundle_opt.uid < crate::DEFAULT_UID {
                            return Err(ERR_ANS_INVALID_UID);
                        }
                        let owner_uid = if bundle_opt.uid == crate::DEFAULT_UID {
                            let user_id = if record.request.owner_user_id != crate::SUBSCRIBE_USER_INIT {
                                record.request.owner_user_id
                            } else {
                                crate::os_account_helper::get_current_active_user_id()?
                            };
                            crate::bundle_manager::get_default_uid_by_bundle_and_user(source_bundle_name, user_id)?
                        } else {
                            bundle_opt.uid
                        };
                        if owner_uid < 0 {
                            return Err(ERR_ANS_INVALID_UID);
                        }
                        record.request.owner_uid = owner_uid;
                        let agent_bundle = NotificationBundleOption {
                            bundle_name: calling_bundle_name.clone(),
                            uid: calling_uid,
                            instance_key: String::new(),
                        };
                        record.request.agent_bundle = Some(agent_bundle);
                    }
                    Ok(false) => {}
                    Err(e) => return Err(e),
                }
                // Move owner_bundle_name assignment inside non-agent branch (C++ alignment).
                record.request.owner_bundle_name = source_bundle_name.clone();
            }
        }

        if record.request.owner_user_id == crate::SUBSCRIBE_USER_INIT {
            let owner_user_id = crate::os_account_helper::get_os_account_local_id_from_uid(record.request.owner_uid)?;
            record.request.owner_user_id = owner_user_id;
            if self.access_token_helper.check_permission("OHOS_PERMISSION_NOTIFICATION_CONTROLLER")
                && self.access_token_helper.check_permission("OHOS_PERMISSION_NOTIFICATION_AGENT_CONTROLLER")
                && record.request.is_anco_notification()
            {
                record.request.owner_user_id = 0;
            }
        }

        let is_thirdparty = !self.access_token_helper.is_system_app() && !self.access_token_helper.verify_native_token();
        record.is_thirdparty = is_thirdparty;

        let slot = self.preferences.get_notification_slot(bundle_opt, record.request.slot_type)
            .map_err(|e| if e == crate::ERR_ANS_PREFERENCES_NOTIFICATION_SLOT_TYPE_NOT_EXIST {
                crate::ERR_ANS_PREFERENCES_NOTIFICATION_SLOT_NOT_EXIST
            } else { e })?;
        record.slot = Some(slot);

        record.is_atomic_service = record.request.is_atomic_service_notification();

        Ok(())
    }

    fn permission_filter_check(&self, record: &NotificationRecord) -> Result<(), ErrCode> {
        let bundle_opt = &record.bundle_option;
        if !record.request.is_system_live_view() {
            let enable = match self.preferences.get_notifications_enabled_for_bundle(bundle_opt) {
                Ok(state) => {
                    state == crate::preferences::SwitchState::SystemDefaultOn
                        || state == crate::preferences::SwitchState::UserModifiedOn
                }
                Err(e) => {
                    if e == crate::ERR_ANS_PREFERENCES_NOTIFICATION_BUNDLE_NOT_EXIST {
                        self.preferences.check_api_compatibility(bundle_opt).unwrap_or(false)
                    } else {
                        return Err(e);
                    }
                }
            };
            let slot = record.slot.as_ref().unwrap();
            if !enable && !slot.force_control {
                return Err(crate::ERR_ANS_NOT_ALLOWED);
            }
        }
        Ok(())
    }

    fn slot_filter_apply(&self, record: &mut NotificationRecord) -> Result<(), ErrCode> {
        if let Some(ref slot) = record.slot {
            slot.apply_to_request(&mut record.request);
        }
        Ok(())
    }

    pub fn common_publish(&self, record: &mut NotificationRecord) -> Result<(), ErrCode> {
        self.prepare_common(record)?;
        self.permission_filter_check(record)?;
        // Clear in-progress flag for non-system common notifications
        if record.request.is_in_progress() && !self.access_token_helper.is_system_app() {
            record.request.set_in_progress(false);
        }
        self.slot_filter_apply(record)?;
        let is_live_view = record.request.slot_type == SlotType::LIVE_VIEW || record.request.is_system_live_view();
        self.flow_control.check(record.request.creator_uid, record.is_thirdparty, is_live_view, record.is_started(), Some(&record.request))?;
        self.setup_timers(record)?;
        crate::system_event::SystemEventHandler::record_duplicate_key(
            &record.request,
            record.request.is_distributed_collaborate(),
        );
        let _ = self.update_slot_auth_info(record);
        Ok(())
    }

    pub fn setup_timers(&self, record: &mut NotificationRecord) -> Result<(), ErrCode> {
        self.timer_manager.set_finish_timer(record)?;
        self.timer_manager.set_update_timer(record)?;
        if record.request.auto_deleted_time > 0 {
            self.timer_manager.start_auto_deleted_timer(record)?;
        }
        Ok(())
    }

}
// END GENERATED BODY unit.rust.publish.process.common

// unit_id: unit.rust.publish.process.live_view
// description: 实现实时视图通知发布流程。在普通发布流程基础上，增加本地实时视图和普通实时视图特有的订阅者、权限、模板检查。覆盖 source_semantic_docs 中 live view 的所有语义点。
// requirements_refs: requirements://ans/interfaces/if_include_advanced_notification_service_h_function_advancednotificationservice_publishinnotificationlist_1533
// BEGIN GENERATED BODY unit.rust.publish.process.live_view
impl PublishProcess {
    pub fn live_view_publish(&self, record: &mut NotificationRecord) -> Result<(), ErrCode> {
        self.prepare_common(record)?;
        let uid = record.request.creator_uid;
        let mgr = &self.local_live_view_subscriber_manager;
        if record.request.is_local_live_view() {
            let is_update_by_owner_allowed = record.request.is_update_by_owner();
            if !mgr.check_local_live_view_subscribed(&record.request, is_update_by_owner_allowed, uid) {
                return Err(crate::ERR_ANS_LOCAL_SUBSCRIBE_CHECK_FAILED);
            }
            let is_system_app = self.access_token_helper.is_system_app();
            let is_native_token = self.access_token_helper.verify_native_token_with_uid(uid);
            if !is_system_app && !is_native_token {
                if !is_update_by_owner_allowed {
                    return Err(crate::ERR_ANS_NON_SYSTEM_APP);
                }
            }
            let is_hap = self.access_token_helper.is_hap();
            if is_update_by_owner_allowed && is_hap {
                if record.request.get_template().is_none() {
                    return Err(crate::ERR_ANS_INVALID_PARAM);
                }
            }
        } else if record.request.is_common_live_view() {
            if record.request.is_only_local_update() && !mgr.get_live_view_subscribe_state(uid) {
                return Err(crate::ERR_ANS_LOCAL_SUBSCRIBE_CHECK_FAILED);
            }
        }
        if !record.request.is_remove_allowed() {
            let has_perm = self.access_token_helper.check_permission(
                crate::OHOS_PERMISSION_SET_UNREMOVABLE_NOTIFICATION,
            );
            if !has_perm {
                record.request.set_remove_allowed(true);
            }
        }
        self.permission_filter_check(record)?;
        self.slot_filter_apply(record)?;
        self.flow_control.check_live_view(record)?;
        if record.request.is_in_progress() {
            let is_system_app = self.access_token_helper.is_system_app();
            if !is_system_app && !record.request.is_common_live_view() {
                record.request.set_in_progress(false);
            }
        }
        self.setup_timers(record)?;
        crate::system_event::SystemEventHandler::record_duplicate_key(
            &record.request,
            record.request.is_distributed_collaborate(),
        );
        let _ = self.update_slot_auth_info(record);
        Ok(())
    }

    fn update_slot_auth_info(&self, record: &NotificationRecord) -> Result<(), ErrCode> {
        if record.request.is_system_live_view() || record.is_atomic_service {
            return Ok(());
        }
        let slot = record.slot.as_ref()
            .ok_or(ERR_ANS_PREFERENCES_NOTIFICATION_SLOT_NOT_EXIST)?;
        self.preferences.add_slot(&record.bundle_option, slot.clone())
    }
}
// END GENERATED BODY unit.rust.publish.process.live_view
