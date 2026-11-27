#ifndef OHOS_ADAPTER_H
#define OHOS_ADAPTER_H

#ifdef __cplusplus
extern "C" {
#endif

#include <stdint.h>

typedef void (*OhosKV_EntryCallback)(const char* key, const char* value, void* context);

/**
 * Get or open a distributed KV store.
 * Returns an opaque handle on success, NULL on failure.
 * *errorCode is set to 0 on success, or a non-zero error code on failure.
 */
void* OhosKV_GetKVStore(const char* appId, const char* storeId, int32_t type, int32_t* errorCode);

int32_t OhosKV_Put(void* store, const char* key, const char* value);
int32_t OhosKV_Get(void* store, const char* key, char* value, uint32_t maxLen);
int32_t OhosKV_Delete(void* store, const char* key);

/**
 * Iterate over all entries with the given key prefix.
 * The callback is called for each matching entry.
 */
int32_t OhosKV_GetByPrefix(void* store, const char* prefix, OhosKV_EntryCallback callback, void* context);

/**
 * Delete all entries with the given key prefix.
 */
int32_t OhosKV_DeleteByPrefix(void* store, const char* prefix);

/**
 * Register a data change listener.
 */
int32_t OhosKV_RegisterDataChangeListener(void* store, void (*callback)(const char* key, const char* value, void* context), void* context);

/**
 * Register a sync completed listener.
 */
int32_t OhosKV_RegisterSyncCompletedListener(void* store, void (*callback)(void* context), void* context);

/**
 * Register a death (disconnect) listener.
 */
int32_t OhosKV_RegisterDeathListener(void* store, void (*callback)(void* context), void* context);

/**
 * Sync data with listed devices.
 */
int32_t OhosKV_Sync(void* store, const char** devices, uint32_t devCount, int32_t mode);

/**
 * Close the store and free resources.
 */
void OhosKV_CloseStore(void* store);

#ifdef __cplusplus
}
#endif

#endif // OHOS_ADAPTER_H
