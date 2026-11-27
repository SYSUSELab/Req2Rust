#ifndef RS_UI_DIRECTOR_H
#define RS_UI_DIRECTOR_H

#include <cstdint>

#ifdef __cplusplus
extern "C" {
#endif

// Create an RSUIDirector instance and return an opaque pointer.
// Ownership is transferred to the caller; the pointer should eventually
// be deleted via C++ delete (or managed by WindowInnerManager).
// Returns nullptr on failure.
void* RSUIDirectorCreate();

// Set the UI task runner callback and multi-instance configuration.
// director: opaque pointer returned by RSUIDirectorCreate
// task_runner: C function pointer called by the director when a task
//              should be posted to the main event loop.  The `context`
//              parameter is currently unused.
// instance_id: instance ID; pass -1 for undefined.
// use_multi_instance: whether to enable multi-instance mode.
void RSUIDirectorSetUITaskRunner(
    void* director,
    void (*task_runner)(void* context),
    void* context,
    int32_t instance_id,
    bool use_multi_instance);

// Initialize the RSUIDirector.
// director: opaque pointer returned by RSUIDirectorCreate
// is_cold_start: true if this is a cold start
// use_multi_instance: whether to enable multi-instance mode.
void RSUIDirectorInit(
    void* director,
    bool is_cold_start,
    bool use_multi_instance);

#ifdef __cplusplus
}
#endif

#endif // RS_UI_DIRECTOR_H