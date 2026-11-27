pub use crate::*;

// 实现通知流控，执行全局和 per-app 速率限制。

use crate::config::NotificationConfigParse;
use std::ffi::CString;

// Declare the external analytics FFI function from OHOS analytics library.
// This call may not be available at link time; it is invoked inside unsafe {} and requires
// the OHOS analytics library to be linked.
extern "C" {
    fn ReportPublishFailedEvent(
        request: *const ::std::os::raw::c_void,
        scene_id: i32,
        branch_id: i32,
        error_code: i32,
        msg: *const ::std::os::raw::c_char,
    );
}


// unit_id: unit.rust.flow.control.flow_control_threshold
// description: 定义流控阈值数据结构，包含全局和 per-app 的 create/update 每秒最大数量。提供默认值常量。
// BEGIN GENERATED BODY unit.rust.flow.control.flow_control_threshold
pub struct FlowControlThreshold {
    pub max_create_num_per_second: i32,
    pub max_update_num_per_second: i32,
    pub max_create_num_per_second_per_app: i32,
    pub max_update_num_per_second_per_app: i32,
}

impl Default for FlowControlThreshold {
    fn default() -> Self {
        Self {
            max_create_num_per_second: 10,
            max_update_num_per_second: 20,
            max_create_num_per_second_per_app: 5,
            max_update_num_per_second_per_app: 10,
        }
    }
}
// END GENERATED BODY unit.rust.flow.control.flow_control_threshold

// unit_id: unit.rust.flow.control.flow_control_scene_type
// description: 枚举所有流控场景，共 16 种，由 scope（Global/Caller）、app origin（System/ThirdParty）、notification type（Normal/LiveView）、operation（Create/Update）组合而成。
// BEGIN GENERATED BODY unit.rust.flow.control.flow_control_scene_type
pub enum FlowControlSceneType {
    SystemNormalCreateGlobal,
    SystemNormalUpdateGlobal,
    SystemNormalCreateCaller,
    SystemNormalUpdateCaller,
    SystemLiveViewCreateGlobal,
    SystemLiveViewUpdateGlobal,
    SystemLiveViewCreateCaller,
    SystemLiveViewUpdateCaller,
    ThirdPartyNormalCreateGlobal,
    ThirdPartyNormalUpdateGlobal,
    ThirdPartyNormalCreateCaller,
    ThirdPartyNormalUpdateCaller,
    ThirdPartyLiveViewCreateGlobal,
    ThirdPartyLiveViewUpdateGlobal,
    ThirdPartyLiveViewCreateCaller,
    ThirdPartyLiveViewUpdateCaller,
}
// END GENERATED BODY unit.rust.flow.control.flow_control_scene_type

// unit_id: unit.rust.flow.control.global_flow_controller
// description: 全局流控控制器，维护一个受 Mutex 保护的时间戳双端队列和对应阈值；每个实例对应一个 FlowControlSceneType。
// BEGIN GENERATED BODY unit.rust.flow.control.global_flow_controller
pub struct GlobalFlowController {
    threshold: i32,
    error_code: crate::ErrCode,
    scene_id: i32,
    branch_id: i32,
    error_msg: String,
    timestamp_list: std::sync::Mutex<std::collections::VecDeque<std::time::Instant>>,
}
// END GENERATED BODY unit.rust.flow.control.global_flow_controller

// unit_id: unit.rust.flow.control.impl_global_flow_controller
// description: 为全局控制器提供构造和流控检查逻辑。检查时移除过期时间戳（超过1秒），若列表长度达到阈值则返回绑定错误码，否则记录当前时间戳。
// BEGIN GENERATED BODY unit.rust.flow.control.impl_global_flow_controller
impl GlobalFlowController {
    pub fn new(threshold: i32, error_code: ErrCode, scene_id: i32, branch_id: i32, error_msg: String) -> Self {
        Self {
            threshold,
            error_code,
            scene_id,
            branch_id,
            error_msg,
            timestamp_list: std::sync::Mutex::new(std::collections::VecDeque::new()),
        }
    }

    pub fn check_only(&self, now: std::time::Instant, request: Option<&crate::NotificationRequest>) -> Result<(), ErrCode> {
        let mut list = self.timestamp_list.lock().unwrap();
        while let Some(&timestamp) = list.front() {
            if now.duration_since(timestamp).as_secs() > 1 {
                list.pop_front();
            } else {
                break;
            }
        }
        if list.len() >= self.threshold as usize {
            eprintln!("Flow control limit reached: scene_id={}, branch_id={}, error_code={}, msg={}", self.scene_id, self.branch_id, self.error_code as i32, self.error_msg);
            if let Some(req) = request {
                let msg = CString::new(self.error_msg.as_str()).unwrap_or_else(|_| CString::new("flow control error").unwrap());
                let req_ptr = req as *const _ as *const ::std::os::raw::c_void;
                let msg_ptr = msg.as_ptr();
                unsafe { ReportPublishFailedEvent(req_ptr, self.scene_id, self.branch_id, self.error_code as i32, msg_ptr) };
            }
            Err(self.error_code)
        } else {
            Ok(())
        }
    }

    pub fn record(&self, now: std::time::Instant) {
        let mut list = self.timestamp_list.lock().unwrap();
        list.push_back(now);
    }
}
// END GENERATED BODY unit.rust.flow.control.impl_global_flow_controller

// unit_id: unit.rust.flow.control.caller_flow_controller
// description: per-UID 流控控制器，维护一个受 Mutex 保护的从 UID 到时间戳列表的映射和阈值；每个实例对应一个 FlowControlSceneType。
// BEGIN GENERATED BODY unit.rust.flow.control.caller_flow_controller
pub struct CallerFlowController {
    threshold: i32,
    error_code: crate::ErrCode,
    scene_id: i32,
    branch_id: i32,
    error_msg: String,
    caller_map: std::sync::Mutex<std::collections::HashMap<i32, std::collections::VecDeque<std::time::Instant>>>,
}
// END GENERATED BODY unit.rust.flow.control.caller_flow_controller

// unit_id: unit.rust.flow.control.impl_caller_flow_controller
// description: 为 per-UID 控制器提供构造、流控检查和过期记录清理逻辑。流控检查按 UID 分列表执行，同全局移除过期时间戳；超限返回绑定错误码。额外提供 remove_expired 清理长期不活跃的 UID 条目，防止内存泄漏。
// BEGIN GENERATED BODY unit.rust.flow.control.impl_caller_flow_controller
impl CallerFlowController {
    pub fn new(threshold: i32, error_code: crate::ErrCode, scene_id: i32, branch_id: i32, error_msg: String) -> Self {
        CallerFlowController {
            threshold,
            error_code,
            scene_id,
            branch_id,
            error_msg,
            caller_map: std::sync::Mutex::new(std::collections::HashMap::new()),
        }
    }

    pub fn check_only(&self, uid: i32, now: std::time::Instant, request: Option<&crate::NotificationRequest>) -> Result<(), crate::ErrCode> {
        let mut map = self.caller_map.lock().unwrap();
        let queue = match map.get_mut(&uid) {
            Some(q) => q,
            None => return Ok(()),
        };
        while let Some(front) = queue.front() {
            if now.duration_since(*front).as_secs() > 1 {
                queue.pop_front();
            } else {
                break;
            }
        }
        if queue.len() >= self.threshold as usize {
            eprintln!("Flow control limit reached: scene_id={}, branch_id={}, error_code={}, msg={}", self.scene_id, self.branch_id, self.error_code as i32, self.error_msg);
            if let Some(req) = request {
                let msg = CString::new(self.error_msg.as_str()).unwrap_or_else(|_| CString::new("flow control error").unwrap());
                let req_ptr = req as *const _ as *const ::std::os::raw::c_void;
                let msg_ptr = msg.as_ptr();
                unsafe { ReportPublishFailedEvent(req_ptr, self.scene_id, self.branch_id, self.error_code as i32, msg_ptr) };
            }
            Err(self.error_code)
        } else {
            Ok(())
        }
    }

    pub fn record(&self, uid: i32, now: std::time::Instant) {
        let mut map = self.caller_map.lock().unwrap();
        let queue = map.entry(uid).or_insert_with(|| std::collections::VecDeque::new());
        queue.push_back(now);
    }

    pub fn remove_expired(&self, expire_time: std::time::Instant) {
        let mut map = self.caller_map.lock().unwrap();
        map.retain(|_, queue| {
            while let Some(front) = queue.front() {
                if expire_time > *front {
                    queue.pop_front();
                } else {
                    break;
                }
            }
            !queue.is_empty()
        });
    }
}
// END GENERATED BODY unit.rust.flow.control.impl_caller_flow_controller

// unit_id: unit.rust.flow.control.flow_control_service
// description: 流控服务结构体，持有全局和 per-UID 控制器的集合（每个 FlowControlSceneType 一个），是速率限制的统一入口。
// BEGIN GENERATED BODY unit.rust.flow.control.flow_control_service
pub struct FlowControlService {
    global_controllers: Vec<GlobalFlowController>,
    caller_controllers: Vec<CallerFlowController>,
}
// END GENERATED BODY unit.rust.flow.control.flow_control_service

// unit_id: unit.rust.flow.control.impl_flow_control_service
// description: 实现流控服务的初始化（从 NotificationConfigParse 加载配置并创建所有控制器）和 check 方法（执行全局和 per-UID 流控），同时提供内部辅助函数 get_scene_type_pair 确定场景类型。承接速率限制逻辑。
// calls: unit.rust.flow.control.impl_global_flow_controller, unit.rust.flow.control.impl_caller_flow_controller
// requirements_refs: requirements://ans/files/include_advanced_notification_flow_control_service_h, requirements://ans/files/src_advanced_notification_flow_control_service_cpp
// BEGIN GENERATED BODY unit.rust.flow.control.impl_flow_control_service
impl FlowControlService {
    const DEFAULT_MAX_CREATE_PER_SECOND: i32 = 10;
    const DEFAULT_MAX_UPDATE_PER_SECOND: i32 = 5;
    const DEFAULT_MAX_CREATE_PER_SECOND_PER_APP: i32 = 2;
    const DEFAULT_MAX_UPDATE_PER_SECOND_PER_APP: i32 = 1;
    const CALLER_FLOW_CONTRL_EXPIRE_TIME: std::time::Duration = std::time::Duration::from_secs(1);

    pub fn new(config: &NotificationConfigParse) -> Result<Self, ErrCode> {
        let threshold = config.get_flow_ctrl_config();

        let mut global_controllers = Vec::with_capacity(8);
        let mut caller_controllers = Vec::with_capacity(8);

        // Mapping of each scene to its controller type (Global or Caller) and associated metadata.
        // Each tuple: (scene, threshold, error_code, scene_id: i32, branch_id: i32, error_msg: &str)
        let scene_configs: [(FlowControlSceneType, i32, ErrCode, i32, i32, &str); 16] = [
            (FlowControlSceneType::SystemNormalCreateGlobal, threshold.max_create_num_per_second, crate::ERR_ANS_OVER_MAX_ACTIVE_PERSECOND, 4, 0, "GLOBAL_SYSTEM_NORMAL_CREATE flow control"),
            (FlowControlSceneType::SystemNormalUpdateGlobal, threshold.max_update_num_per_second, crate::ERR_ANS_OVER_MAX_UPDATE_PERSECOND, 4, 1, "GLOBAL_SYSTEM_NORMAL_UPDATE flow control"),
            (FlowControlSceneType::SystemLiveViewCreateGlobal, threshold.max_create_num_per_second, crate::ERR_ANS_OVER_MAX_ACTIVE_PERSECOND, 4, 2, "GLOBAL_SYSTEM_LIVEVIEW_CREATE flow control"),
            (FlowControlSceneType::SystemLiveViewUpdateGlobal, threshold.max_update_num_per_second, crate::ERR_ANS_OVER_MAX_UPDATE_PERSECOND, 4, 3, "GLOBAL_SYSTEM_LIVEVIEW_UPDATE flow control"),
            (FlowControlSceneType::ThirdPartyNormalCreateGlobal, threshold.max_create_num_per_second, crate::ERR_ANS_OVER_MAX_ACTIVE_PERSECOND, 4, 4, "GLOBAL_THIRD_PART_NORMAL_CREATE flow control"),
            (FlowControlSceneType::ThirdPartyNormalUpdateGlobal, threshold.max_update_num_per_second, crate::ERR_ANS_OVER_MAX_UPDATE_PERSECOND, 4, 5, "GLOBAL_THIRD_PART_NORMAL_UPDATE flow control"),
            (FlowControlSceneType::ThirdPartyLiveViewCreateGlobal, threshold.max_create_num_per_second, crate::ERR_ANS_OVER_MAX_ACTIVE_PERSECOND, 4, 6, "GLOBAL_THIRD_PART_LIVEVIEW_CREATE flow control"),
            (FlowControlSceneType::ThirdPartyLiveViewUpdateGlobal, threshold.max_update_num_per_second, crate::ERR_ANS_OVER_MAX_UPDATE_PERSECOND, 4, 7, "GLOBAL_THIRD_PART_LIVEVIEW_UPDATE flow control"),
            (FlowControlSceneType::SystemNormalCreateCaller, threshold.max_create_num_per_second_per_app, crate::ERR_ANS_OVER_MAX_ACTIVE_PERSECOND, 4, 8, "CALLER_SYSTEM_NORMAL_CREATE flow control"),
            (FlowControlSceneType::SystemNormalUpdateCaller, threshold.max_update_num_per_second_per_app, crate::ERR_ANS_OVER_MAX_UPDATE_PERSECOND, 4, 9, "CALLER_SYSTEM_NORMAL_UPDATE flow control"),
            (FlowControlSceneType::SystemLiveViewCreateCaller, threshold.max_create_num_per_second_per_app, crate::ERR_ANS_OVER_MAX_ACTIVE_PERSECOND, 4, 10, "CALLER_SYSTEM_LIVEVIEW_CREATE flow control"),
            (FlowControlSceneType::SystemLiveViewUpdateCaller, threshold.max_update_num_per_second_per_app, crate::ERR_ANS_OVER_MAX_UPDATE_PERSECOND, 4, 11, "CALLER_SYSTEM_LIVEVIEW_UPDATE flow control"),
            (FlowControlSceneType::ThirdPartyNormalCreateCaller, threshold.max_create_num_per_second_per_app, crate::ERR_ANS_OVER_MAX_ACTIVE_PERSECOND, 4, 12, "CALLER_THIRD_PART_NORMAL_CREATE flow control"),
            (FlowControlSceneType::ThirdPartyNormalUpdateCaller, threshold.max_update_num_per_second_per_app, crate::ERR_ANS_OVER_MAX_UPDATE_PERSECOND, 4, 13, "CALLER_THIRD_PART_NORMAL_UPDATE flow control"),
            (FlowControlSceneType::ThirdPartyLiveViewCreateCaller, threshold.max_create_num_per_second_per_app, crate::ERR_ANS_OVER_MAX_ACTIVE_PERSECOND, 4, 14, "CALLER_THIRD_PART_LIVEVIEW_CREATE flow control"),
            (FlowControlSceneType::ThirdPartyLiveViewUpdateCaller, threshold.max_update_num_per_second_per_app, crate::ERR_ANS_OVER_MAX_UPDATE_PERSECOND, 4, 15, "CALLER_THIRD_PART_LIVEVIEW_UPDATE flow control"),
        ];

        for (scene, max_num, err_code, scene_id, branch_id, error_msg) in scene_configs.iter() {
            match scene {
                FlowControlSceneType::SystemNormalCreateGlobal |
                FlowControlSceneType::SystemNormalUpdateGlobal |
                FlowControlSceneType::SystemLiveViewCreateGlobal |
                FlowControlSceneType::SystemLiveViewUpdateGlobal |
                FlowControlSceneType::ThirdPartyNormalCreateGlobal |
                FlowControlSceneType::ThirdPartyNormalUpdateGlobal |
                FlowControlSceneType::ThirdPartyLiveViewCreateGlobal |
                FlowControlSceneType::ThirdPartyLiveViewUpdateGlobal => {
                    global_controllers.push(GlobalFlowController::new(*max_num, *err_code, *scene_id, *branch_id, error_msg.to_string()));
                }
                _ => {
                    caller_controllers.push(CallerFlowController::new(*max_num, *err_code, *scene_id, *branch_id, error_msg.to_string()));
                }
            }
        }

        Ok(FlowControlService {
            global_controllers,
            caller_controllers,
        })
    }

    pub fn check(&self, uid: i32, is_thirdparty: bool, is_live_view: bool, is_update: bool, request: Option<&crate::NotificationRequest>) -> Result<(), ErrCode> {
        let (g_idx, c_idx) = Self::get_scene_type_pair(is_thirdparty, is_live_view, is_update);
        let now = std::time::Instant::now();

        // Phase 1: check both controllers without recording
        self.global_controllers[g_idx].check_only(now, request)?;
        self.caller_controllers[c_idx].check_only(uid, now, request)?;

        // Phase 2: both checks passed, record timestamps
        self.global_controllers[g_idx].record(now);
        self.caller_controllers[c_idx].record(uid, now);

        let expire_time = now - Self::CALLER_FLOW_CONTRL_EXPIRE_TIME;
        for controller in &self.caller_controllers {
            controller.remove_expired(expire_time);
        }

        Ok(())
    }

    fn get_scene_type_pair(is_thirdparty: bool, is_live_view: bool, is_update: bool) -> (usize, usize) {
        let idx = (is_thirdparty as usize) * 4 + (is_live_view as usize) * 2 + (is_update as usize);
        (idx, idx)
    }

    pub(crate) fn check_live_view(&self, record: &crate::NotificationRecord) -> Result<(), crate::ErrCode> {
        let uid = record.request.creator_uid;
        let is_thirdparty = record.is_thirdparty;
        let is_update = record.is_started();
        self.check(uid, is_thirdparty, true, is_update, Some(&record.request))
    }
}
// END GENERATED BODY unit.rust.flow.control.impl_flow_control_service
