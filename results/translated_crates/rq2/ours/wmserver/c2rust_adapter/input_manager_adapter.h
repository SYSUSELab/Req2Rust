#ifndef INPUT_MANAGER_ADAPTER_H
#define INPUT_MANAGER_ADAPTER_H

#include <cstdint>

#ifdef __cplusplus
extern "C" {
#endif

// Callback type for pointer events. The callback receives the window id and a
// user-data pointer set when starting the listener.
typedef void (*PointerEventCallback)(int32_t window_id, void* user_data);

// Start listening for pointer events. The given callback will be invoked
// on each received pointer event (on the input handler thread).
void StartInputEventListener(PointerEventCallback callback, void* user_data);

// Stop listening and clear the registered consumer.
void StopInputEventListener();

#ifdef __cplusplus
}
#endif

#endif // INPUT_MANAGER_ADAPTER_H
