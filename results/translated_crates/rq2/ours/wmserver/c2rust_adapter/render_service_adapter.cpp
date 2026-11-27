#include "render_service_adapter.h"

#include <chrono>
#include <condition_variable>
#include <cstring>
#include <mutex>

#include "pixel_map.h"
#include "surface_capture_future.h"
#include "transaction/rs_interfaces.h"

using namespace OHOS::Rosen;

static std::mutex g_capture_mutex;
static std::condition_variable g_capture_cv;
static std::shared_ptr<Media::PixelMap> g_captured_pixel_map;
static bool g_capture_done = false;

class CaptureCallback : public SurfaceCaptureCallback {
public:
    void OnSurfaceCapture(std::shared_ptr<Media::PixelMap> pixelmap) override {
        std::lock_guard<std::mutex> lock(g_capture_mutex);
        g_captured_pixel_map = pixelmap;
        g_capture_done = true;
        g_capture_cv.notify_one();
    }
};

int capture_surface_snapshot(uint64_t node_id,
                             unsigned char** out_pixels,
                             int* out_width,
                             int* out_height,
                             int* out_stride,
                             unsigned int timeout_ms) {
    auto callback = std::make_shared<CaptureCallback>();
    constexpr unsigned int SNAPSHOT_TIMEOUT_MS = 3000;

    unsigned int effective_timeout = timeout_ms > 0 ? timeout_ms : SNAPSHOT_TIMEOUT_MS;

    bool ret = RSInterfaces::GetInstance().TakeSurfaceCapture(
        static_cast<NodeId>(node_id), callback);
    if (!ret) {
        return -1;
    }

    std::unique_lock<std::mutex> lock(g_capture_mutex);
    if (!g_capture_cv.wait_for(lock, std::chrono::milliseconds(effective_timeout),
                              [] { return g_capture_done; })) {
        g_capture_done = false;
        g_captured_pixel_map = nullptr;
        return -1;
    }
    g_capture_done = false;

    if (!g_captured_pixel_map) {
        return -1;
    }

    auto& pixel_map = g_captured_pixel_map;
    *out_width = pixel_map->GetWidth();
    *out_height = pixel_map->GetHeight();
    *out_stride = pixel_map->GetRowBytes();

    int byte_count = pixel_map->GetByteCount();
    unsigned char* buffer = static_cast<unsigned char*>(malloc(byte_count));
    if (!buffer) {
        g_captured_pixel_map = nullptr;
        return -1;
    }
    std::memcpy(buffer, pixel_map->GetPixels(), byte_count);
    *out_pixels = buffer;
    g_captured_pixel_map = nullptr;

    return 0;
}

void free_pixel_data(unsigned char* pixels) {
    free(pixels);
}
