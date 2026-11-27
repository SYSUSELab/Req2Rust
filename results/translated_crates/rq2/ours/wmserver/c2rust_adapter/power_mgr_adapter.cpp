#include "power_mgr_adapter.h"

// Real OHOS implementation would include <display_power_mgr_client.h> and call:
// DisplayPowerMgr::DisplayPowerMgrClient::GetInstance().OverrideBrightness(value, displayId);

int OverrideDisplayBrightness(uint32_t displayId, uint32_t value) {
    // TODO: call OHOS PowerMgr client
    return 0;
}

int RestoreDisplayBrightness(uint32_t displayId) {
    // TODO: call OHOS PowerMgr client
    return 0;
}
