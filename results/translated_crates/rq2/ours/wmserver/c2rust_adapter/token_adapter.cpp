#include "token_adapter.h"

#include <cinttypes>
#include <cstdio>
#include <unordered_map>
#include <mutex>

#ifdef OHOS_BUILD
#include <iremote_object.h>
#include <window_agent.h>
#include <window_interface.h>
#include <key_event.h>
#include <input_event.h>
#endif

namespace {

struct TokenEntry {
    void* token_ptr;      // IWindow*
    // We do not manage lifetime; caller must unregister.
};

std::mutex g_token_mutex;
std::unordered_map<uint32_t, TokenEntry> g_token_map;

} // anonymous namespace

extern "C" {

void RsSetWindowToken(uint32_t window_id, void* token_ptr) {
    std::lock_guard<std::mutex> lock(g_token_mutex);
    TokenEntry entry;
    entry.token_ptr = token_ptr;
    g_token_map[window_id] = entry;
    std::fprintf(stderr, "[token_adapter] RsSetWindowToken window_id=%u token=%p\n", window_id, token_ptr);
}

void RsRemoveWindowToken(uint32_t window_id) {
    std::lock_guard<std::mutex> lock(g_token_mutex);
    g_token_map.erase(window_id);
    std::fprintf(stderr, "[token_adapter] RsRemoveWindowToken window_id=%u\n", window_id);
}

void RsWindowTokenUpdateOccupiedAreaAndRect(uint32_t window_id,
                                            int32_t rect_x, int32_t rect_y, uint32_t rect_w, uint32_t rect_h,
                                            int32_t occupied_x, int32_t occupied_y, uint32_t occupied_w, uint32_t occupied_h,
                                            uint32_t safe_height,
                                            void* rs_transaction) {
    TokenEntry entry;
    {
        std::lock_guard<std::mutex> lock(g_token_mutex);
        auto it = g_token_map.find(window_id);
        if (it == g_token_map.end()) {
            std::fprintf(stderr, "[token_adapter] RsWindowTokenUpdateOccupiedAreaAndRect window_id=%u no token registered\n", window_id);
            return;
        }
        entry = it->second;
    }

#ifdef OHOS_BUILD
    using namespace OHOS::Rosen;
    auto* window = static_cast<IWindow*>(entry.token_ptr);
    if (window == nullptr) {
        std::fprintf(stderr, "[token_adapter] RsWindowTokenUpdateOccupiedAreaAndRect window_id=%u token ptr null\n", window_id);
        return;
    }

    Rect rect = { rect_x, rect_y, rect_w, rect_h };
    Rect occupied = { occupied_x, occupied_y, occupied_w, occupied_h };
    sptr<OccupiedAreaChangeInfo> info = new OccupiedAreaChangeInfo(
        OccupiedAreaType::TYPE_INPUT, occupied, safe_height);

    if (rs_transaction != nullptr) {
        auto* transaction = static_cast<RSTransaction*>(rs_transaction);
        window->UpdateOccupiedAreaAndRect(info, rect, *transaction);
    } else {
        window->UpdateOccupiedAreaAndRect(info, rect);
    }
#else
    std::fprintf(stderr, "[token_adapter] RsWindowTokenUpdateOccupiedAreaAndRect window_id=%u rect=(%d,%d,%u,%u) occupied=(%d,%d,%u,%u) safe_height=%u (stub)\n",
                 window_id, rect_x, rect_y, rect_w, rect_h, occupied_x, occupied_y, occupied_w, occupied_h, safe_height);
#endif
}

void RsTokenUpdateZoomTransform(uint32_t window_id,
                                 float pivot_x, float pivot_y,
                                 float scale_x, float scale_y, float scale_z,
                                 float rotation_x, float rotation_y, float rotation_z,
                                 float translate_x, float translate_y, float translate_z,
                                 bool is_on) {
    TokenEntry entry;
    {
        std::lock_guard<std::mutex> lock(g_token_mutex);
        auto it = g_token_map.find(window_id);
        if (it == g_token_map.end()) {
            std::fprintf(stderr, "[token_adapter] RsTokenUpdateZoomTransform window_id=%u no token registered\n", window_id);
            return;
        }
        entry = it->second;
    }

#ifdef OHOS_BUILD
    using namespace OHOS::Rosen;
    auto* window = static_cast<IWindow*>(entry.token_ptr);
    if (window == nullptr) {
        std::fprintf(stderr, "[token_adapter] RsTokenUpdateZoomTransform window_id=%u token ptr null\n", window_id);
        return;
    }

    Rosen::Transform transform;
    transform.pivotX_ = pivot_x;
    transform.pivotY_ = pivot_y;
    transform.scaleX_ = scale_x;
    transform.scaleY_ = scale_y;
    transform.scaleZ_ = scale_z;
    transform.rotationX_ = rotation_x;
    transform.rotationY_ = rotation_y;
    transform.rotationZ_ = rotation_z;
    transform.translateX_ = translate_x;
    transform.translateY_ = translate_y;
    transform.translateZ_ = translate_z;
    window->UpdateZoomTransform(transform, is_on);
#else
    std::fprintf(stderr, "[token_adapter] RsTokenUpdateZoomTransform window_id=%u transform (pivot=(%f,%f) scale=(%f,%f,%f) rot=(%f,%f,%f) translate=(%f,%f,%f)) is_on=%d (stub)\n",
                 window_id, pivot_x, pivot_y, scale_x, scale_y, scale_z, rotation_x, rotation_y, rotation_z, translate_x, translate_y, translate_z, is_on);
#endif
}

void RsTokenConsumeKeyEvent(uint32_t window_id,
                            int32_t key_code, int32_t action,
                            int32_t modifiers, int32_t device_id,
                            int64_t timestamp) {
    TokenEntry entry;
    {
        std::lock_guard<std::mutex> lock(g_token_mutex);
        auto it = g_token_map.find(window_id);
        if (it == g_token_map.end()) {
            std::fprintf(stderr, "[token_adapter] RsTokenConsumeKeyEvent window_id=%u no token registered\n", window_id);
            return;
        }
        entry = it->second;
    }

#ifdef OHOS_BUILD
    using namespace OHOS::Rosen;
    auto* window = static_cast<IWindow*>(entry.token_ptr);
    if (window == nullptr) {
        std::fprintf(stderr, "[token_adapter] RsTokenConsumeKeyEvent window_id=%u token ptr null\n", window_id);
        return;
    }
    auto event = MMI::KeyEvent::Create();
    event->SetKeyCode(key_code);
    event->SetKeyAction(action);
    event->SetDeviceId(device_id);
    event->SetActionTime(timestamp);
    window->ConsumeKeyEvent(event);
#else
    std::fprintf(stderr, "[token_adapter] RsTokenConsumeKeyEvent window_id=%u key_code=%d action=%d modifiers=%d device_id=%d timestamp=%" PRId64 " (stub)\n",
                 window_id, key_code, action, modifiers, device_id, timestamp);
#endif
}

void RsTokenUpdateDisplayId(uint32_t window_id, uint64_t old_display_id, uint64_t new_display_id) {
    TokenEntry entry;
    {
        std::lock_guard<std::mutex> lock(g_token_mutex);
        auto it = g_token_map.find(window_id);
        if (it == g_token_map.end()) {
            std::fprintf(stderr, "[token_adapter] RsTokenUpdateDisplayId window_id=%u no token registered\n", window_id);
            return;
        }
        entry = it->second;
    }

#ifdef OHOS_BUILD
    using namespace OHOS::Rosen;
    auto* window = static_cast<IWindow*>(entry.token_ptr);
    if (window == nullptr) {
        std::fprintf(stderr, "[token_adapter] RsTokenUpdateDisplayId window_id=%u token ptr null\n", window_id);
        return;
    }
    window->UpdateDisplayId(old_display_id, new_display_id);
#else
    std::fprintf(stderr, "[token_adapter] RsTokenUpdateDisplayId window_id=%u old=%" PRIu64 " new=%" PRIu64 " (stub)\n",
                 window_id, old_display_id, new_display_id);
#endif
}

} // extern "C"
