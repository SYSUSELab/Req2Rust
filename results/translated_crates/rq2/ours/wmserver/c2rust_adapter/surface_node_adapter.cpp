#include "surface_node_adapter.h"

#include <cstring>
#include <mutex>
#include <unordered_map>

#include "pixel_map.h"
#include "surface.h"
#include "ui/rs_surface_extractor.h"
#include "ui/rs_surface_node.h"
#include "transaction/rs_interfaces.h"

using namespace OHOS::Rosen;

static std::mutex g_node_map_mutex;
static std::unordered_map<uint64_t, std::shared_ptr<RSSurfaceNode>> g_node_map;

int init_surface_node(uint64_t node_id) {
    std::lock_guard<std::mutex> lock(g_node_map_mutex);
    if (g_node_map.find(node_id) != g_node_map.end()) {
        return 0; // already exists
    }
    RSSurfaceNodeConfig config;
    config.SurfaceNodeName = "cover_window_" + std::to_string(node_id);
    auto node = RSSurfaceNode::Create(config);
    if (!node) {
        return -1;
    }
    g_node_map[node_id] = node;
    return 0;
}

static sptr<OHOS::Surface> GetLayer(const std::shared_ptr<RSSurfaceNode>& surfaceNode) {
    if (surfaceNode == nullptr) {
        return nullptr;
    }
    return RSSurfaceExtractor::ExtractRSSurface(surfaceNode);
}

static sptr<OHOS::SurfaceBuffer> GetSurfaceBuffer(sptr<OHOS::Surface> layer,
                                                   int32_t bufferWidth,
                                                   int32_t bufferHeight) {
    if (layer == nullptr) {
        return nullptr;
    }
    sptr<OHOS::SurfaceBuffer> buffer;
    int32_t releaseFence = 0;
    OHOS::BufferRequestConfig requestConfig = {
        .width = bufferWidth,
        .height = bufferHeight,
        .strideAlignment = 0x8,
        .format = OHOS::PIXEL_FMT_RGBA_8888,
        .usage = BUFFER_USAGE_CPU_READ | BUFFER_USAGE_CPU_WRITE | BUFFER_USAGE_MEM_DMA,
        .timeout = 0,
    };
    OHOS::SurfaceError ret = layer->RequestBuffer(buffer, releaseFence, requestConfig);
    if (ret != OHOS::SurfaceError::SURFACE_ERROR_OK) {
        return nullptr;
    }
    return buffer;
}

int draw_surface_pixel_map(uint64_t node_id,
                           int width,
                           int height,
                           const unsigned char* pixels,
                           int pixel_byte_count) {
    std::shared_ptr<RSSurfaceNode> surfaceNode;
    {
        std::lock_guard<std::mutex> lock(g_node_map_mutex);
        auto it = g_node_map.find(node_id);
        if (it == g_node_map.end()) {
            return -1;
        }
        surfaceNode = it->second;
    }

    sptr<OHOS::Surface> layer = GetLayer(surfaceNode);
    if (layer == nullptr) {
        return -1;
    }
    sptr<OHOS::SurfaceBuffer> buffer = GetSurfaceBuffer(layer, width, height);
    if (buffer == nullptr || buffer->GetVirAddr() == nullptr) {
        return -1;
    }

    auto addr = static_cast<uint8_t*>(buffer->GetVirAddr());
    int32_t bufferStride = buffer->GetStride();
    int32_t alignWidth = bufferStride / 4; // RGBA8888

    // Clear to black background
    std::memset(addr, 0, bufferStride * height);

    // Copy pixel data: each row must be aligned to bufferStride
    const int src_stride = width * 4;
    for (int y = 0; y < height; ++y) {
        std::memcpy(addr + y * bufferStride, pixels + y * src_stride,
                    src_stride);
    }

    OHOS::BufferFlushConfig flushConfig = {
        .damage = {
            .w = static_cast<int32_t>(width),
            .h = static_cast<int32_t>(height),
        },
    };
    OHOS::SurfaceError surfaceRet = layer->FlushBuffer(buffer, -1, flushConfig);
    if (surfaceRet != OHOS::SurfaceError::SURFACE_ERROR_OK) {
        return -1;
    }
    return 0;
}

int set_surface_background_color(uint64_t node_id, uint32_t color) {
    std::shared_ptr<RSSurfaceNode> surfaceNode;
    {
        std::lock_guard<std::mutex> lock(g_node_map_mutex);
        auto it = g_node_map.find(node_id);
        if (it == g_node_map.end()) {
            return -1;
        }
        surfaceNode = it->second;
    }

    #ifdef OHOS_BUILD
    {
        auto rsNode = OHOS::Rosen::RSSurfaceNode::GetSurfaceNodeById(node_id);
        if (rsNode) {
            rsNode->SetBackgroundColor(color);
            return 0;
        }
    }
    #endif
    return -1;
}
