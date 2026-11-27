#ifndef RENDER_SERVICE_ADAPTER_H
#define RENDER_SERVICE_ADAPTER_H

#ifdef __cplusplus
extern "C" {
#endif

#include <stdint.h>

/// Capture the surface snapshot for the given node_id.
/// Returns 0 on success, -1 on failure.
/// On success, out_pixels is allocated with malloc and must be freed with free_pixel_data.
/// out_width, out_height, out_stride are set to the pixel map dimensions.
/// format currently RGBA8888 (stride = width*4).
int capture_surface_snapshot(
    uint64_t node_id,
    unsigned char** out_pixels,
    int* out_width,
    int* out_height,
    int* out_stride,
    unsigned int timeout_ms);

/// Free the pixel data allocated by capture_surface_snapshot.
void free_pixel_data(unsigned char* pixels);

#ifdef __cplusplus
}
#endif

#endif