#include "rs_ui_director.h"

#ifdef OHOS_BUILD
// Real OHOS headers would be included here when building in the OHOS tree,
// e.g. #include <rs_ui_director.h>
// The actual creation would be:
//   return reinterpret_cast<void*>(new RSUIDirector());
#endif

extern "C" {

void* RSUIDirectorCreate() {
#ifdef OHOS_BUILD
    // TODO: return real RSUIDirector pointer when OHOS_BUILD is available
    return nullptr;
#else
    // In non-OHOS builds (e.g. cargo check), return a dummy non-null
    // pointer so that the Rust side can store it and the service logic
    // proceeds without early abort.  The pointer will NEVER be
    // dereferenced from Rust side; it is only passed back to C++ via
    // other adapter calls when the real OHOS stack is linked.
    static int dummy = 0;
    return &dummy;
#endif
}

void RSUIDirectorSetUITaskRunner(
    void* director,
    void (*task_runner)(void* context),
    void* context,
    int32_t instance_id,
    bool use_multi_instance)
{
    (void)director;
    (void)task_runner;
    (void)context;
    (void)instance_id;
    (void)use_multi_instance;
#ifdef OHOS_BUILD
    // TODO: cast director to RSUIDirector* and call
    //   director->SetUITaskRunner([task_runner,context](const std::function<void()>& task, uint32_t delay) {
    //       task_runner(context);
    //   }, instance_id, use_multi_instance);
#endif
}

void RSUIDirectorInit(
    void* director,
    bool is_cold_start,
    bool use_multi_instance)
{
    (void)director;
    (void)is_cold_start;
    (void)use_multi_instance;
#ifdef OHOS_BUILD
    // TODO: cast director to RSUIDirector* and call
    //   director->Init(is_cold_start, use_multi_instance);
#endif
}

} // extern "C"