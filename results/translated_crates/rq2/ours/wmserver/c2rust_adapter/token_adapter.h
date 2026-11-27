#ifndef TOKEN_ADAPTER_H
#define TOKEN_ADAPTER_H

#include <cstdint>

#ifdef __cplusplus
extern "C" {
#endif

/// Register an IWindow proxy for a window id.
/// The adapter will store the raw pointer and manage lifetime.
void RsSetWindowToken(uint32_t window_id, void* token_ptr);

/// Unregister when window is destroyed.
void RsRemoveWindowToken(uint32_t window_id);

/// Call UpdateOccupiedAreaAndRect on the window's IWindow proxy.
/// Arguments match the IWindow interface:
///   - rect: the new calling window rect
///   - occupied: the occupied area (empty for restore)
///   - safe_height: safe area height from overlap
///   - rs_transaction: optional RS transaction (0 means none)
void RsWindowTokenUpdateOccupiedAreaAndRect(uint32_t window_id,
                                            int32_t rect_x, int32_t rect_y, uint32_t rect_w, uint32_t rect_h,
                                            int32_t occupied_x, int32_t occupied_y, uint32_t occupied_w, uint32_t occupied_h,
                                            uint32_t safe_height,
                                            void* rs_transaction);

/// Call UpdateZoomTransform on the window's IWindow proxy.
/// Passes the transform fields individually for FFI compatibility.
void RsTokenUpdateZoomTransform(uint32_t window_id,
                                 float pivot_x, float pivot_y,
                                 float scale_x, float scale_y, float scale_z,
                                 float rotation_x, float rotation_y, float rotation_z,
                                 float translate_x, float translate_y, float translate_z,
                                 bool is_on);

/// Call ConsumeKeyEvent on the window's IWindow proxy.
void RsTokenConsumeKeyEvent(uint32_t window_id,
                            int32_t key_code, int32_t action,
                            int32_t modifiers, int32_t device_id,
                            int64_t timestamp);

/// Call UpdateDisplayId on the window's IWindow proxy.
void RsTokenUpdateDisplayId(uint32_t window_id, uint64_t old_display_id, uint64_t new_display_id);

#ifdef __cplusplus
}
#endif

#endif // TOKEN_ADAPTER_H
