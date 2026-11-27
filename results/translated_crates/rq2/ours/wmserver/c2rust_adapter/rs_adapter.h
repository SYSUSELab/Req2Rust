#ifndef RS_ADAPTER_H
#define RS_ADAPTER_H

#include <cstdint>

#ifdef __cplusplus
extern "C" {
#endif

// Flush pending RS transactions so that surface node changes become visible.
void RsFlushImplicitTransaction();

// Set the bounds of the surface node identified by `node_id`.
void RsSurfaceNodeSetBounds(uint64_t node_id, int32_t x, int32_t y, uint32_t w, uint32_t h);

// Commit the surface node changes.
void RsSurfaceNodeCommit(uint64_t node_id);

// Request a single vsync callback for the surface node.
// `callback` will be invoked on the RS render thread with the vsync timestamp and the
// provided `user_data` pointer.  `user_data` is passed through transparently.
// Returns a vsync handle (non-zero on success).
uint64_t RsRequestVsync(uint64_t surface_node_id, void (*callback)(int64_t, void*), void* user_data);

// Cancel a previously requested vsync.
void RsCancelVsync(uint64_t vsync_id);

#ifdef __cplusplus
}
#endif

#endif // RS_ADAPTER_H
