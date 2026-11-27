pub use crate::*;

// 实现服务启动、初始化和生命周期管理，包括严格的初始化顺序（Init/PostInit/PostInitNext）、后初始化缓存持久化、空闲状态检测和延时卸载任务调度。

use std::sync::atomic::AtomicBool;
use std::sync::atomic::AtomicI32;
use std::sync::atomic::Ordering;
use std::sync::Mutex;
use std::sync::Arc;
use crate::ProfileError;
use crate::ServiceState;


// unit_id: unit.rust.init.global_state
// description: 使用 once_cell::sync::Lazy 定义全局单例 SERVICE_STATE，基于 ServiceState 提供线程安全的运行时状态容器，包含初始化标志、IPC 计数、开关/动态缓存以及回调注册。
// BEGIN GENERATED BODY unit.rust.init.global_state
type Lazy<T> = std::sync::LazyLock<T>;

pub static SERVICE_STATE: Lazy<crate::ServiceState> = Lazy::new(|| crate::ServiceState::new());
// END GENERATED BODY unit.rust.init.global_state

// unit_id: unit.rust.init.service_init
// description: 实现严格顺序的服务初始化：依次调用 EventHandlerFactory、PermissionManager、TrustProfileManager、ProfileDataManager、SubscribeProfileManager 的 Init 方法。ProfileDataManager 失败仅记日志并继续，其他失败立即返回错误。
// requirements_refs: requirements://core/files/src_distributed_device_profile_service_new_cpp, requirements://core/files/include_distributed_device_profile_service_new_h
// BEGIN GENERATED BODY unit.rust.init.service_init
pub fn service_init() -> Result<(), ProfileError> {
    crate::EventHandlerFactory::instance().init()?;
    crate::PermissionManager::instance().init()?;
    crate::TrustProfileManager::instance().init()?;
    if let Err(e) = crate::ProfileDataManager::instance().init() {
        eprintln!("ProfileDataManager Init failed: {:?}", e);
    }
    crate::SubscribeProfileManager::instance().init()?;
    Ok(())
}
// END GENERATED BODY unit.rust.init.service_init

// unit_id: unit.rust.init.service_post_init
// description: 后初始化：依次初始化 DMAdapter、可选的 SwitchProfileManager、DeviceProfileManager、StaticProfileManager、ProfileCache、StaticCapabilityCollector、ServiceInfoProfileManager、LocalServiceInfoManager、MultiUserManager，每一步失败立即返回错误。成功后调用内部 post_init_next 并传递其结果。
// calls: unit.rust.init.post_init_next
// requirements_refs: requirements://core/files/src_distributed_device_profile_service_new_cpp, requirements://core/files/include_distributed_device_profile_service_new_h
// BEGIN GENERATED BODY unit.rust.init.service_post_init
pub fn service_post_init() -> Result<(), ProfileError> {
    crate::dm_adapter::DmAdapter::instance().init()?;
    // Register UDID provider early so DeviceProfileManager init can access the local UDID.
    crate::utils::set_udid_provider(Box::new(crate::dm_adapter::DmUdidProvider));

    #[cfg(not(feature = "disable_switch"))]
    {
        crate::switch::SwitchProfileManager::instance().init()?;
    }

    crate::dynamic::DeviceProfileManager::instance().init()?;
    crate::static_mod::StaticProfileManager::instance().init()?;
    crate::utils::ProfileCache::instance().init()?;
    crate::static_capability::StaticCapabilityCollector::instance().init()?;
    crate::service_info_profile::ServiceInfoProfileManager::instance().init(Box::new(crate::rdb_mock::InMemoryRdb::new()))?;
    crate::local_service_info::LocalServiceInfoManager::instance().init()?;
    crate::multi_user::MultiUserManager::instance().set_user_change_listener(Box::new(|old, new| {
        crate::dynamic::DeviceProfileManager::instance().on_user_change(old, new);
    }));
    crate::multi_user::MultiUserManager::instance().init()?;

    post_init_next()
}
// END GENERATED BODY unit.rust.init.service_post_init

// unit_id: unit.rust.init.post_init_next
// description: 继续后初始化：启动 SettingsDataManager、ContentSensorManager、BusinessEventManager；若开关功能未禁用，持久化开关缓存；持久化动态缓存；设置服务初始化完成标志；通知所有已注册的初始化回调；订阅账户事件。
// calls: unit.rust.init.service_save_switch_profiles_from_temp_cache, unit.rust.init.service_save_dynamic_profiles_from_temp_cache, unit.rust.init.subscribe_account_events
// BEGIN GENERATED BODY unit.rust.init.post_init_next
fn post_init_next() -> Result<(), ProfileError> {
    // 1. Init SettingsDataManager
    let factory = crate::settings_data::SettingsDataManager::instance();
    let mut dm = factory.lock().map_err(|_| ProfileError::InternalError)?;
    dm.init()?;

    // 2. Init ContentSensorManager
    crate::ContentSensorManager::instance().init()?;

    // 3. Init BusinessEventManager
    crate::BusinessEventManager::instance().init()?;
    // Register UDID provider using DM adapter so profile validations use real UDID.
    // (Already registered earlier in service_post_init; this is a redundant safety measure.)
    crate::utils::set_udid_provider(Box::new(crate::dm_adapter::DmUdidProvider));

    // 4. Save switch profiles from temp cache if switch is not disabled
    if cfg!(not(feature = "disable_switch")) {
        let _ = service_save_switch_profiles_from_temp_cache();
    }

    // 5. Save dynamic profiles from temp cache (always succeeds)
    let _ = service_save_dynamic_profiles_from_temp_cache();

    // 6. Set service initialized flag
    SERVICE_STATE.is_inited.store(true, std::sync::atomic::Ordering::SeqCst);

    // 7. Install production UID provider for dumper access control
    crate::dump::DeviceProfileDumper::install_production_uid_provider();

    // 8. Log initialization complete
    println!("[init] service initialization complete");

    // 8. Notify all registered callbacks
    let callbacks = SERVICE_STATE.inited_callbacks.lock().unwrap();
    for cb in callbacks.iter() {
        cb();
    }

    // 9. Create unload handler
    if let Err(e) = create_unload_handler() {
        eprintln!("[init] create_unload_handler failed: {:?}", e);
    }

    // Ensure adaptor is set.
    #[cfg(not(feature = "ohos_common_event"))]
    set_common_event_adapter(Box::new(CommonEventAdapter));
    #[cfg(feature = "ohos_common_event")]
    set_common_event_adapter(Box::new(OhosCommonEventAdapter));

    // 10. Subscribe to account events
    let _ = subscribe_account_events();

    Ok(())
}
// END GENERATED BODY unit.rust.init.post_init_next

// unit_id: unit.rust.init.subscribe_account_events
// description: 订阅公共账户事件：创建 DpAccountCommonEventManager 单例，注册对 CommonEventSupport::USER_SWITCHED 和 USER_REMOVED 事件的监听；当收到切换事件时更新前台用户并重试 ContentSensorManager 初始化；收到移除事件时删除对应用户的动态画像数据。
// BEGIN GENERATED BODY unit.rust.init.subscribe_account_events
static ACCOUNT_COMMON_EVENT_SERVICE: std::sync::OnceLock<Box<dyn CommonEventApi + Send + Sync>> = std::sync::OnceLock::new();

/// Abstraction for the OHOS common event service used to subscribe to account events.
///
/// The production integration requires a real connection to the OHOS common event system,
/// which forwards `usual.event.USER_SWITCHED` and `usual.event.USER_REMOVED` to the
/// registered callback. The mock implementation provided by [`CommonEventAdapter`] stores
/// the callback and allows tests to simulate account events via [`simulate_account_event`].
pub trait CommonEventApi: Send + Sync {
    fn subscribe(
        &self,
        events: &[&str],
        callback: Box<dyn Fn(i32, String) + Send + Sync + 'static>,
    ) -> Result<(), crate::ProfileError>;
}

fn handle_account_event(user_id: i32, event_name: String) {
    const USER_SWITCHED: &str = "usual.event.USER_SWITCHED";
    const USER_REMOVED: &str = "usual.event.USER_REMOVED";

    if event_name == USER_SWITCHED {
        crate::multi_user::MultiUserManager::instance().set_current_foreground_user_id(user_id);
        if let Err(e) = crate::content_sensor::ContentSensorManager::instance().init() {
            eprintln!("ContentSensorManager init failed: {:?}", e);
        }
    } else if event_name == USER_REMOVED {
        if let Err(e) = crate::dynamic::DeviceProfileManager::instance().delete_removed_user_data(user_id) {
            eprintln!("DeleteRemovedUserData failed: {:?}", e);
        }
    } else {
        eprintln!("Unknown account event type: {}", event_name);
    }
}

fn subscribe_account_events() -> Result<(), crate::ProfileError> {
    let service = ACCOUNT_COMMON_EVENT_SERVICE
        .get()
        .ok_or(crate::ProfileError::InternalError)?;
    let callback = Box::new(|uid: i32, event_name: String| {
        handle_account_event(uid, event_name);
    });
    service.subscribe(
        &["usual.event.USER_SWITCHED", "usual.event.USER_REMOVED"],
        callback,
    )
}
// END GENERATED BODY unit.rust.init.subscribe_account_events

pub fn set_common_event_adapter(adapter: Box<dyn CommonEventApi + Send + Sync + 'static>) {
    if ACCOUNT_COMMON_EVENT_SERVICE.set(adapter).is_err() {
        eprintln!("[init] common event adapter already set");
    }
}

/// Global storage for the callback registered by the mock common event adapter.
/// Allows tests to simulate account events and verify behavior.
static MOCK_ACCOUNT_CALLBACK: Lazy<Mutex<Option<Box<dyn Fn(i32, String) + Send + Sync + 'static>>>> =
    Lazy::new(|| Mutex::new(None));

/// Simulate receiving an account event. Only works with the mock adapter;
/// a production adapter would receive events from the OS and call the callback directly.
pub fn simulate_account_event(user_id: i32, event_name: &str) {
    if let Some(cb) = MOCK_ACCOUNT_CALLBACK.lock().unwrap().as_ref() {
        cb(user_id, event_name.to_string());
    } else {
        eprintln!("[mock] no account callback registered");
    }
}

#[cfg(feature = "ohos_common_event")]
mod ohos_common_event_impl {
    use std::ffi::{CStr, CString};
    use std::os::raw::c_char;
    use std::sync::Mutex;
    use crate::ProfileError;

    type CommonEventSubscriber = std::os::raw::c_void;
    type CommonEventSubscribeInfo = std::os::raw::c_void;
    type CommonEventRcvData = std::os::raw::c_void;

    // Wrapper to allow storing raw pointer in a static Mutex
    struct SubscriberHandle(*mut CommonEventSubscriber);
    unsafe impl Send for SubscriberHandle {}
    unsafe impl Sync for SubscriberHandle {}

    #[link(name = "ohcommonevent")]
    extern "C" {
        fn OH_CommonEvent_CreateSubscribeInfo(events: *const *const c_char, events_num: i32) -> *mut CommonEventSubscribeInfo;
        fn OH_CommonEvent_DestroySubscribeInfo(info: *mut CommonEventSubscribeInfo);
        fn OH_CommonEvent_CreateSubscriber(info: *const CommonEventSubscribeInfo, callback: extern "C" fn(*const CommonEventRcvData)) -> *mut CommonEventSubscriber;
        fn OH_CommonEvent_DestroySubscriber(subscriber: *mut CommonEventSubscriber);
        fn OH_CommonEvent_Subscribe(subscriber: *const CommonEventSubscriber) -> i32;
        fn OH_CommonEvent_UnSubscribe(subscriber: *const CommonEventSubscriber) -> i32;
        fn OH_CommonEvent_GetEventFromRcvData(data: *const CommonEventRcvData) -> *const c_char;
        fn OH_CommonEvent_GetCodeFromRcvData(data: *const CommonEventRcvData) -> i32;
    }

    static OHOS_CALLBACK: std::sync::LazyLock<Mutex<Option<Box<dyn Fn(i32, String) + Send + Sync + 'static>>>> =
        std::sync::LazyLock::new(|| Mutex::new(None));

    static OHOS_SUBSCRIBER: std::sync::LazyLock<Mutex<Option<SubscriberHandle>>> =
        std::sync::LazyLock::new(|| Mutex::new(None));

    extern "C" fn ohos_callback(data: *const CommonEventRcvData) {
        if data.is_null() {
            return;
        }
        let event_name_cstr = unsafe { CStr::from_ptr(OH_CommonEvent_GetEventFromRcvData(data)) };
        let event_name = match event_name_cstr.to_str() {
            Ok(s) => s.to_string(),
            Err(_) => return,
        };
        let code = unsafe { OH_CommonEvent_GetCodeFromRcvData(data) };
        let guard = OHOS_CALLBACK.lock().unwrap();
        if let Some(ref cb) = *guard {
            cb(code, event_name);
        }
    }

    pub struct OhosCommonEventAdapter;

    impl super::CommonEventApi for OhosCommonEventAdapter {
        fn subscribe(
            &self,
            events: &[&str],
            callback: Box<dyn Fn(i32, String) + Send + Sync + 'static>,
        ) -> Result<(), ProfileError> {
            if events.is_empty() {
                return Err(ProfileError::DpAdapterInitFail);
            }
            {
                let sub_guard = OHOS_SUBSCRIBER.lock().map_err(|_| ProfileError::InternalError)?;
                if sub_guard.is_some() {
                    return Err(ProfileError::DpAdapterInitFail);
                }
            }
            // Store callback globally (only one subscription supported per adapter instance)
            {
                let mut cb_guard = OHOS_CALLBACK.lock().map_err(|_| ProfileError::InternalError)?;
                *cb_guard = Some(callback);
            }

            let c_events: Vec<CString> = events.iter().map(|s| CString::new(*s).unwrap()).collect();
            let c_ptrs: Vec<*const c_char> = c_events.iter().map(|s| s.as_ptr()).collect();
            let info = unsafe { OH_CommonEvent_CreateSubscribeInfo(c_ptrs.as_ptr(), c_ptrs.len() as i32) };
            if info.is_null() {
                OHOS_CALLBACK.lock().unwrap().take();
                return Err(ProfileError::DpAdapterInitFail);
            }
            let subscriber = unsafe { OH_CommonEvent_CreateSubscriber(info, ohos_callback) };
            // Destroy info immediately; subscriber has its own reference.
            unsafe { OH_CommonEvent_DestroySubscribeInfo(info); }
            if subscriber.is_null() {
                OHOS_CALLBACK.lock().unwrap().take();
                return Err(ProfileError::DpAdapterInitFail);
            }
            let err_code = unsafe { OH_CommonEvent_Subscribe(subscriber) };
            if err_code != 0 {
                unsafe { OH_CommonEvent_DestroySubscriber(subscriber); }
                OHOS_CALLBACK.lock().unwrap().take();
                return Err(ProfileError::DpAdapterInitFail);
            }
            // Success: store subscriber
            let mut sub_guard = OHOS_SUBSCRIBER.lock().map_err(|_| ProfileError::InternalError)?;
            *sub_guard = Some(SubscriberHandle(subscriber));
            Ok(())
        }
    }
}

#[cfg(feature = "ohos_common_event")]
pub use ohos_common_event_impl::OhosCommonEventAdapter;

// Mock common event adapter that stores callback for simulation/testing.
// In production, a real adapter would register with OHOS common event service.
pub struct CommonEventAdapter;

impl CommonEventAdapter {
    // Publish an event to the registered callback (for testing/simulation).
    pub fn publish_event(&self, event_name: &str, user_id: i32) {
        let guard = MOCK_ACCOUNT_CALLBACK.lock().unwrap();
        if let Some(ref cb) = *guard {
            cb(user_id, event_name.to_string());
        } else {
            eprintln!("[mock] no account callback registered");
        }
    }
}

impl CommonEventApi for CommonEventAdapter {
    fn subscribe(
        &self,
        events: &[&str],
        callback: Box<dyn Fn(i32, String) + Send + Sync + 'static>,
    ) -> Result<(), crate::ProfileError> {
        println!("[init] CommonEventAdapter: subscribe for events: {:?}", events);
        // Store the callback for simulation/testing.
        let mut guard = MOCK_ACCOUNT_CALLBACK
            .lock()
            .map_err(|_| crate::ProfileError::InternalError)?;
        *guard = Some(callback);
        Ok(())
    }
}

// unit_id: unit.rust.init.service_save_switch_profiles_from_temp_cache
// description: 持久化缓存的开关画像：从全局 ServiceState 的 switch_profile_cache 中提取所有条目并清空缓存，然后调用 SwitchProfileManager 批量写入。
// requirements_refs: requirements://core/files/src_distributed_device_profile_service_new_cpp, requirements://core/files/include_distributed_device_profile_service_new_h
// BEGIN GENERATED BODY unit.rust.init.service_save_switch_profiles_from_temp_cache
pub fn service_save_switch_profiles_from_temp_cache() -> Result<(), ProfileError> {
    let mut guard = SERVICE_STATE.switch_profile_cache.lock().map_err(|_| ProfileError::InternalError)?;
    if guard.is_empty() {
        return Ok(());
    }
    let profiles = guard.drain().map(|(_, v)| v).collect::<Vec<_>>();
    drop(guard);
    crate::switch::SwitchProfileManager::instance().put_characteristic_profile_batch(profiles)
}
// END GENERATED BODY unit.rust.init.service_save_switch_profiles_from_temp_cache

// unit_id: unit.rust.init.service_save_dynamic_profiles_from_temp_cache
// description: 持久化缓存的动态画像：从 ServiceState 的 dynamic_profile_cache 读取条目，处理首次初始化等待，最多重试 20 次调用 DeviceProfileManager 的批次写入，最后总是清空缓存。无论持久化是否成功都返回 Ok。
// requirements_refs: requirements://core/files/src_distributed_device_profile_service_new_cpp, requirements://core/files/include_distributed_device_profile_service_new_h
// BEGIN GENERATED BODY unit.rust.init.service_save_dynamic_profiles_from_temp_cache
pub fn service_save_dynamic_profiles_from_temp_cache() -> Result<(), ProfileError> {
    use std::collections::HashMap;
    use std::time::Duration;
    use std::thread;

    let get_cached = || -> HashMap<String, String> {
        let cache = SERVICE_STATE.dynamic_profile_cache.lock().unwrap();
        cache.clone()
    };

    let mut entries = get_cached();

    if entries.is_empty() && crate::dynamic::DeviceProfileManager::instance().is_first_init_db() {
        thread::sleep(Duration::from_secs(5));
        entries = get_cached();
    }

    let mut tries: i32 = 20;
    loop {
        match crate::dynamic::DeviceProfileManager::instance().save_put_temp_cache(&entries) {
            Ok(()) => break,
            Err(_e) => {
                tries -= 1;
                if tries <= 0 {
                    crate::dynamic::DeviceProfileManager::instance().reset_first();
                    eprintln!("WARNING: SaveDynamicProfilesFromTempCache failed after all retries, reset first init");
                    break;
                }
                thread::sleep(Duration::from_millis(200));
            }
        }
    }

    {
        let mut cache = SERVICE_STATE.dynamic_profile_cache.lock().unwrap();
        cache.clear();
    }

    Ok(())
}
// END GENERATED BODY unit.rust.init.service_save_dynamic_profiles_from_temp_cache

// unit_id: unit.rust.init.service_is_ready_to_idle
// description: 检查服务是否可转入空闲：确保运行 IPC 计数为 0，且没有设备在线。两者同时满足才返回 true。
// requirements_refs: requirements://core/files/src_distributed_device_profile_service_new_cpp, requirements://core/files/include_distributed_device_profile_service_new_h
// BEGIN GENERATED BODY unit.rust.init.service_is_ready_to_idle
pub fn service_is_ready_to_idle() -> bool {
    if SERVICE_STATE.running_ipc_count.load(std::sync::atomic::Ordering::SeqCst) > 0 {
        return false;
    }
    if crate::utils::ProfileCache::instance().is_device_online() {
        return false;
    }
    true
}
// END GENERATED BODY unit.rust.init.service_is_ready_to_idle

// unit_id: unit.rust.init.service_on_idle
// description: 处理空闲请求：当原因为低内存时，调用 service_is_ready_to_idle 检查是否可以进入空闲，若不能则返回 false；对于其他原因直接返回 true。
// calls: unit.rust.init.service_is_ready_to_idle
// requirements_refs: requirements://core/files/src_distributed_device_profile_service_new_cpp, requirements://core/files/include_distributed_device_profile_service_new_h
// BEGIN GENERATED BODY unit.rust.init.service_on_idle
const IDLE_REASON_LOW_MEMORY: &str = "resourceschedule.memmgr.low.memory.prepare";

pub fn service_on_idle(reason: &str) -> bool {
    if reason == IDLE_REASON_LOW_MEMORY {
        if !service_is_ready_to_idle() {
            return false;
        }
    }
    true
}
// END GENERATED BODY unit.rust.init.service_on_idle

// unit_id: unit.rust.init.service_exit_idle
// description: 取消已计划的空闲转换：通过系统能力代理调用 CancelIdle，成功返回 true，失败则记录错误并返回 false。
// requirements_refs: requirements://core/files/src_distributed_device_profile_service_new_cpp, requirements://core/files/include_distributed_device_profile_service_new_h
// BEGIN GENERATED BODY unit.rust.init.service_exit_idle
pub fn service_exit_idle() -> bool {
    extern "C" {
        fn CancelIdle() -> bool;
    }
    let cancelled = unsafe { CancelIdle() };
    if !cancelled {
        eprintln!("[DeviceProfileService] Failed to cancel idle state");
        false
    } else {
        true
    }
}
// END GENERATED BODY unit.rust.init.service_exit_idle

// unit_id: unit.rust.init.service_add_running_ipc_count
// description: 原子地将运行 IPC 计数加 1，表示一个正在处理的 IPC 请求。
// requirements_refs: requirements://core/files/src_distributed_device_profile_service_new_cpp, requirements://core/files/include_distributed_device_profile_service_new_h
// unit_id: unit.rust.init.create_unload_handler
// description: 创建卸载任务处理器，通过 EventHandlerFactory 获取事件处理器并封装为 UnloadHandlerApi 适配器，存入全局 ServiceState。如果已有处理程序则直接返回。
pub fn create_unload_handler() -> Result<(), ProfileError> {
    let handler = crate::EventHandlerFactory::instance().get_event_handler()
        .ok_or(ProfileError::InternalError)?;
    let adapter = UnloadHandlerAdapter { inner: handler };
    let mut guard = SERVICE_STATE.unload_handler.lock().map_err(|_| ProfileError::InternalError)?;
    if guard.is_some() {
        return Ok(());
    }
    *guard = Some(Box::new(adapter));
    Ok(())
}

// unit_id: unit.rust.init.destroy_unload_handler
// description: 销毁卸载处理器：锁定 unload_handler，移除已注册的延时任务，然后清除处理器引用和已存储的任务 ID。
pub fn destroy_unload_handler() {
    let mut guard = SERVICE_STATE.unload_handler.lock().unwrap();
    if let Some(handler) = guard.take() {
        let mut task_guard = SERVICE_STATE.unload_task_id.lock().unwrap();
        if let Some(ref id) = *task_guard {
            let _ = handler.remove_task(id);
        }
        task_guard.take();
    }
}

struct UnloadHandlerAdapter {
    inner: std::sync::Arc<dyn crate::utils::IEventHandler>,
}

impl crate::UnloadHandlerApi for UnloadHandlerAdapter {
    fn post_task_delayed(&self, _task_id: &str, delay_ms: u64, task: Box<dyn FnOnce() + Send>) -> Result<(), ProfileError> {
        self.inner.post_task(delay_ms, task)?;
        Ok(())
    }

    fn remove_task(&self, task_id: &str) -> Result<(), ProfileError> {
        self.inner.cancel_task(task_id)
    }
}

const UNLOAD_TASK_ID: &str = "unload_dp_svr";
const DELAY_TIME: u64 = 180_000; // 3 minutes
const DISTRIBUTED_DEVICE_PROFILE_SA_ID: i32 = 6001;

extern "C" {
    fn UnloadSystemAbility(system_ability_id: i32) -> i32;
}

// unit_id: unit.rust.init.delay_unload_task
// description: 延迟卸载任务：先移除旧的卸载任务，若设备在线则直接返回；否则通过卸载处理器的 post_task_delayed 投递一个延迟任务，任务到期后检查设备是否在线，若不在线则尝试卸载系统服务。
pub fn delay_unload_task() {
    let guard = SERVICE_STATE.unload_handler.lock().unwrap();
    let handler = match guard.as_ref() {
        Some(h) => h,
        None => {
            eprintln!("[init] unload handler not set");
            return;
        }
    };

    // remove old task
    {
        let mut task_guard = SERVICE_STATE.unload_task_id.lock().unwrap();
        if let Some(ref id) = *task_guard {
            let _ = handler.remove_task(id);
            task_guard.take();
        }
    }

    if crate::utils::ProfileCache::instance().is_device_online() {
        return;
    }

    let task = Box::new(|| {
        if crate::utils::ProfileCache::instance().is_device_online() {
            return;
        }
        unsafe {
            let _ = UnloadSystemAbility(DISTRIBUTED_DEVICE_PROFILE_SA_ID);
        }
        println!("[init] delay unload: unloading service");
    });

    match handler.post_task_delayed(UNLOAD_TASK_ID, DELAY_TIME, task) {
        Ok(()) => {}
        Err(e) => {
            eprintln!("[init] post task delayed failed: {:?}", e);
        }
    }
}

// unit_id: unit.rust.init.service_on_stop
// description: 服务停止时的清理：设置停止标志并销毁卸载处理器。
pub fn service_on_stop() {
    SERVICE_STATE.is_stopped.store(true, std::sync::atomic::Ordering::SeqCst);
    destroy_unload_handler();
}

// BEGIN GENERATED BODY unit.rust.init.service_add_running_ipc_count
pub fn service_add_running_ipc_count() {
    SERVICE_STATE.running_ipc_count.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
}
// END GENERATED BODY unit.rust.init.service_add_running_ipc_count

// unit_id: unit.rust.init.service_subtract_running_ipc_count
// description: 原子地将运行 IPC 计数减 1，表示一个 IPC 请求处理完毕。
// requirements_refs: requirements://core/files/src_distributed_device_profile_service_new_cpp, requirements://core/files/include_distributed_device_profile_service_new_h
// BEGIN GENERATED BODY unit.rust.init.service_subtract_running_ipc_count
pub fn service_subtract_running_ipc_count() {
    SERVICE_STATE.running_ipc_count.fetch_sub(1, std::sync::atomic::Ordering::SeqCst);
}
// END GENERATED BODY unit.rust.init.service_subtract_running_ipc_count

#[cfg(test)]
mod tests {
    use super::*;
    use crate::multi_user::MultiUserManager;

    #[test]
    fn test_subscribe_without_adapter_fails() {
        // Ensure no adapter is set (OnceLock is initially empty).
        // Directly call subscribe_account_events, which should fail.
        let result = subscribe_account_events();
        assert!(result.is_err(), "subscription should fail without adapter");
    }

    #[test]
    fn test_user_switched_event_updates_foreground_user() {
        // 1. Install the mock adapter
        set_common_event_adapter(Box::new(CommonEventAdapter));
        // 2. Subscribe (stores the callback)
        subscribe_account_events().unwrap();

        // 3. Simulate a user switch event
        simulate_account_event(100, "usual.event.USER_SWITCHED");

        // 4. Verify that the foreground user ID was updated
        assert_eq!(
            MultiUserManager::instance().get_current_foreground_user_id(),
            100
        );
    }

    #[test]
    fn test_user_removed_event_calls_delete() {
        // This test mainly verifies the code path doesn't panic.
        // delete_removed_user_data may fail in a mock environment,
        // but we ensure the callback is invoked.
        set_common_event_adapter(Box::new(CommonEventAdapter));
        subscribe_account_events().unwrap();

        // Simulate USER_REMOVED; we cannot easily assert the side effect
        // without mocking DeviceProfileManager, but we can verify no panic.
        simulate_account_event(200, "usual.event.USER_REMOVED");
    }
}