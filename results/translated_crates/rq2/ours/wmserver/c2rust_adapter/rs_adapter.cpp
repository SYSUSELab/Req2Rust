#include "rs_adapter.h"

#include <cstdint>
#include <memory>
#include <mutex>
#include <unordered_map>

// These headers would be available in the OHOS build environment.
#ifdef OHOS_BUILD
#include <transaction/rs_interfaces.h>
#include <transaction/rs_render_service_client.h>
#include <surface.h>
#endif

namespace {

struct VsyncCallbackEntry {
    void (*user_callback)(int64_t, void*);
    void* user_data;
};

std::mutex g_vsync_mutex;
std::unordered_map<uint64_t, VsyncCallbackEntry> g_vsync_callbacks;
uint64_t g_next_vsync_id = 1;

} // anonymous namespace

extern "C" {

// ---------------------------------------------------------------------------
// RS transaction helpers
// ---------------------------------------------------------------------------

void RsFlushImplicitTransaction() {
#ifdef OHOS_BUILD
    OHOS::Rosen::RSTransaction::FlushImplicitTransaction();
#endif
}

void RsSurfaceNodeSetBounds(uint64_t node_id, int32_t x, int32_t y, uint32_t w, uint32_t h) {
#ifdef OHOS_BUILD
    auto node = OHOS::Rosen::RSSurfaceNode::GetSurfaceNodeById(node_id);
    if (node) {
        node->SetBounds(x, y, w, h);
    }
#endif
}

void RsSurfaceNodeCommit(uint64_t node_id) {
#ifdef OHOS_BUILD
    auto node = OHOS::Rosen::RSSurfaceNode::GetSurfaceNodeById(node_id);
    if (node) {
        node->Commit();
    }
#endif
}

// ---------------------------------------------------------------------------
// VSync subscription
// ---------------------------------------------------------------------------

uint64_t RsRequestVsync(uint64_t surface_node_id, void (*callback)(int64_t, void*), void* user_data) {
#ifdef OHOS_BUILD
    auto& client = OHOS::Rosen::RSInterfaces::GetInstance();
    if (!client.IsValid()) {
        return 0;
    }

    uint64_t id = 0;
    {
        std::lock_guard<std::mutex> lock(g_vsync_mutex);
        id = g_next_vsync_id++;
        VsyncCallbackEntry entry;
        entry.user_callback = callback;
        entry.user_data = user_data;
        g_vsync_callbacks[id] = entry;
    }

    auto vsyncCallback = [id](int64_t timestamp, void* data) {
        std::lock_guard<std::mutex> lock(g_vsync_mutex);
        auto it = g_vsync_callbacks.find(id);
        if (it != g_vsync_callbacks.end()) {
            if (it->second.user_callback) {
                it->second.user_callback(timestamp, it->second.user_data);
            }
            g_vsync_callbacks.erase(it);
        }
    };

    client.RequestNextVSync(surface_node_id, vsyncCallback, nullptr);
    return id;
#else
    if (callback) {
        callback(0, user_data);
    }
    return 0;
#endif
}

void RsCancelVsync(uint64_t vsync_id) {
#ifdef OHOS_BUILD
    std::lock_guard<std::mutex> lock(g_vsync_mutex);
    g_vsync_callbacks.erase(vsync_id);
#endif
}

} // extern "C"
