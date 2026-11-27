#ifndef SURFACE_NODE_ADAPTER_H
#define SURFACE_NODE_ADAPTER_H

#ifdef __cplusplus
extern "C" {
#endif

#include <stdint.h>

/// Create a real RS surface node and map it to the given node_id.
/// Returns 0 on success, -1 on failure.
int init_surface_node(uint64_t node_id);

/// Draw pixel data onto the surface node identified by node_id.
/// width, height: dimensions of the target drawing area.
/// pixels: raw RGBA pixel data, size must be width * height * 4 bytes.
/// Returns 0 on success, -1 on failure.
int draw_surface_pixel_map(uint64_t node_id,
                           int width,
                           int height,
                           const unsigned char* pixels,
                           int pixel_byte_count);

/// Set the background color of the surface node.
/// color: RGBA8888 color value.
/// Returns 0 on success, -1 on failure.
int set_surface_background_color(uint64_t node_id, uint32_t color);

#ifdef __cplusplus
}
#endif

#endif // SURFACE_NODE_ADAPTER_H
