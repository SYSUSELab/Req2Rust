#ifndef POWER_MGR_ADAPTER_H
#define POWER_MGR_ADAPTER_H

#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

int OverrideDisplayBrightness(uint32_t displayId, uint32_t value);
int RestoreDisplayBrightness(uint32_t displayId);

#ifdef __cplusplus
}
#endif

#endif
