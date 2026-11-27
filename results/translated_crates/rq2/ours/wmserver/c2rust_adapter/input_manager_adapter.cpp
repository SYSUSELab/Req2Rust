#include "input_manager_adapter.h"

#include <memory>
#include <mutex>

// In OHOS builds these headers are available.
#ifdef OHOS_BUILD
#include <input_manager.h>
#include <pointer_event.h>
#include <key_event.h>
#include <axis_event.h>
#include <event_runner.h>
#include <event_handler.h>
#include <watchdog.h>
#endif

namespace {

PointerEventCallback g_callback = nullptr;
void* g_user_data = nullptr;
std::shared_ptr<MMI::IInputEventConsumer> g_listener;
std::mutex g_mutex;

// Simple wrapper that forwards pointer events to the Rust callback.
// Key and Axis events are just marked processed.
class RustInputEventListener : public MMI::IInputEventConsumer {
public:
    RustInputEventListener(PointerEventCallback cb, void* data)
        : cb_(cb), data_(data) {}
    ~RustInputEventListener() = default;

    void OnInputEvent(std::shared_ptr<MMI::PointerEvent> pointerEvent) const override {
        if (cb_) {
            cb_(static_cast<int32_t>(pointerEvent->GetAgentWindowId()), data_);
        }
        pointerEvent->MarkProcessed();
    }

    void OnInputEvent(std::shared_ptr<MMI::KeyEvent> keyEvent) const override {
        keyEvent->MarkProcessed();
    }

    void OnInputEvent(std::shared_ptr<MMI::AxisEvent> axisEvent) const override {
        axisEvent->MarkProcessed();
    }

private:
    PointerEventCallback cb_;
    void* data_;
};

} // anonymous namespace

extern "C" {

void StartInputEventListener(PointerEventCallback callback, void* user_data) {
    std::lock_guard<std::mutex> lock(g_mutex);
    g_callback = callback;
    g_user_data = user_data;
    g_listener.reset(new RustInputEventListener(callback, user_data));

#ifdef OHOS_BUILD
    // Create a global event handler for the input consumer if not yet created.
    // This mirrors the MoveDragController::Init() logic.
    static std::shared_ptr<AppExecFwk::EventHandler> g_handler = nullptr;
    if (!g_handler) {
        auto runner = AppExecFwk::EventRunner::Create("InnerInputManager");
        g_handler = std::make_shared<AppExecFwk::EventHandler>(runner);
        int ret = HiviewDFX::Watchdog::GetInstance().AddThread("InnerInputManager", g_handler);
        (void)ret;
    }

    MMI::InputManager::GetInstance()->SetWindowInputEventConsumer(g_listener, g_handler);
#else
    // Stub: no-op in non-OHOS builds.
    (void)callback; (void)user_data;
#endif
}

void StopInputEventListener() {
    std::lock_guard<std::mutex> lock(g_mutex);
    g_callback = nullptr;
    g_user_data = nullptr;
    g_listener.reset();

#ifdef OHOS_BUILD
    static std::shared_ptr<AppExecFwk::EventHandler> g_handler = nullptr;
    if (g_handler) {
        MMI::InputManager::GetInstance()->SetWindowInputEventConsumer(nullptr, nullptr);
    }
#endif
}

} // extern "C"
