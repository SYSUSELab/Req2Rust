/*
 * Copyright (c) 2025 Huawei Device Co., Ltd.
 * Licensed under the Apache License, Version 2.0 (the "License");
 * you may not use this file except in compliance with the License.
 * You may obtain a copy of the License at
 *
 *     http://www.apache.org/licenses/LICENSE-2.0
 *
 * Unless required by applicable law or agreed to in writing, software
 * distributed under the License is distributed on an "AS IS" BASIS,
 * WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
 * See the License for the specific language governing permissions and
 * limitations under the License.
 */

#include "ohos_adapter.h"

#include <cstring>
#include <mutex>

#include "distributed_kv_data_manager.h"
#include "kvstore_observer.h"
#include "kvstore_sync_callback.h"
#include "kvstore_death_recipient.h"
#include "single_kv_store.h"

using namespace OHOS::DistributedKv;

namespace {

struct StoreHandle {
    std::shared_ptr<SingleKvStore> store;
    std::shared_ptr<KvStoreObserver> observer;
    std::shared_ptr<KvStoreSyncCallback> syncCallback;
    std::shared_ptr<KvStoreDeathRecipient> deathRecipient;
    std::mutex mtx;
};

// Minimal C++ observer that bridges callbacks to C.
class CObserver : public KvStoreObserver {
public:
    using CDataCallback = void (*)(const char* key, const char* value, void* context);
    CObserver(CDataCallback cb, void* ctx) : callback_(cb), context_(ctx) {}

    void OnChange(const KvStoreObserver::ChangeNotification& changeNotification) override
    {
        if (callback_ == nullptr) {
            return;
        }
        // Notify each inserted/updated/deleted entry.
        auto notify = [this](const Entry& entry) {
            std::string key = entry.key.ToString();
            std::string value = entry.value.ToString();
            callback_(key.c_str(), value.c_str(), context_);
        };
        for (const auto& e : changeNotification.GetInsertEntries()) {
            notify(e);
        }
        for (const auto& e : changeNotification.GetUpdateEntries()) {
            notify(e);
        }
        for (const auto& e : changeNotification.GetDeleteEntries()) {
            // Still notify with an empty value so Rust side can handle deletion.
            std::string key = e.key.ToString();
            callback_(key.c_str(), "", context_);
        }
    }

private:
    CDataCallback callback_;
    void* context_;
};

class CSyncCallback : public KvStoreSyncCallback {
public:
    using CSyncCompleted = void (*)(void* context);
    CSyncCallback(CSyncCompleted cb, void* ctx) : callback_(cb), context_(ctx) {}

    void SyncCompleted(const std::map<std::string, Status>& /* results */) override
    {
        if (callback_) {
            callback_(context_);
        }
    }

private:
    CSyncCompleted callback_;
    void* context_;
};

class CDeathRecipient : public KvStoreDeathRecipient {
public:
    using CDeathCallback = void (*)(void* context);
    CDeathRecipient(CDeathCallback cb, void* ctx) : callback_(cb), context_(ctx) {}

    void OnRemoteDied() override
    {
        if (callback_) {
            callback_(context_);
        }
    }

private:
    CDeathCallback callback_;
    void* context_;
};

} // unnamed namespace

extern "C" {

void* OhosKV_GetKVStore(const char* appId, const char* storeId, int32_t type, int32_t* errorCode)
{
    if (!appId || !storeId || !errorCode) {
        if (errorCode) *errorCode = -1;
        return nullptr;
    }

    auto handle = std::make_unique<StoreHandle>();
    Options options = {
        .createIfMissing = true,
        .encrypt = false,
        .isPublic = true,
        .securityLevel = SecurityLevel::S1,
        .area = 1,
        .kvStoreType = KvStoreType::SINGLE_VERSION,
        .baseDir = "/data/service/el1/public/database/distributed_device_profile_service/",
        .dataType = static_cast<DataType>(type),
    };

    DistributedKvDataManager mgr;
    auto& instance = DistributedKvDataManager::GetInstance();
    AppId app{appId};
    StoreId sid{storeId};
    Status status = instance.GetSingleKvStore(options, app, sid, handle->store);
    if (status != Status::SUCCESS || handle->store == nullptr) {
        *errorCode = static_cast<int32_t>(status);
        return nullptr;
    }
    *errorCode = 0;
    return static_cast<void*>(handle.release());
}

int32_t OhosKV_Put(void* store, const char* key, const char* value)
{
    if (store == nullptr || key == nullptr || value == nullptr) return -1;
    auto* h = static_cast<StoreHandle*>(store);
    std::lock_guard<std::mutex> lock(h->mtx);
    if (h->store == nullptr) return -1;
    Key kvKey(key);
    Value kvValue(value);
    Status status = h->store->Put(kvKey, kvValue);
    return (status == Status::SUCCESS) ? 0 : static_cast<int32_t>(status);
}

int32_t OhosKV_Get(void* store, const char* key, char* value, uint32_t maxLen)
{
    if (store == nullptr || key == nullptr || value == nullptr) return -1;
    auto* h = static_cast<StoreHandle*>(store);
    std::lock_guard<std::mutex> lock(h->mtx);
    if (h->store == nullptr) return -1;
    Key kvKey(key);
    Value kvValue;
    Status status = h->store->Get(kvKey, kvValue);
    if (status != Status::SUCCESS) return static_cast<int32_t>(status);
    std::string str = kvValue.ToString();
    if (str.size() >= maxLen) return -2; // buffer too small
    std::strncpy(value, str.c_str(), maxLen);
    value[maxLen - 1] = '\0';
    return 0;
}

int32_t OhosKV_Delete(void* store, const char* key)
{
    if (store == nullptr || key == nullptr) return -1;
    auto* h = static_cast<StoreHandle*>(store);
    std::lock_guard<std::mutex> lock(h->mtx);
    if (h->store == nullptr) return -1;
    Key kvKey(key);
    Status status = h->store->Delete(kvKey);
    return (status == Status::SUCCESS) ? 0 : static_cast<int32_t>(status);
}

int32_t OhosKV_RegisterDataChangeListener(void* store, void (*callback)(const char* key, const char* value, void* context), void* context)
{
    if (store == nullptr) return -1;
    auto* h = static_cast<StoreHandle*>(store);
    std::lock_guard<std::mutex> lock(h->mtx);
    if (h->store == nullptr) return -1;
    if (h->observer) {
        h->store->UnSubscribeKvStore(SubscribeType::SUBSCRIBE_TYPE_ALL, h->observer);
        h->observer.reset();
    }
    auto obs = std::make_shared<CObserver>(callback, context);
    Status status = h->store->SubscribeKvStore(SubscribeType::SUBSCRIBE_TYPE_ALL, obs);
    if (status != Status::SUCCESS) return static_cast<int32_t>(status);
    h->observer = obs;
    return 0;
}

int32_t OhosKV_RegisterSyncCompletedListener(void* store, void (*callback)(void* context), void* context)
{
    if (store == nullptr) return -1;
    auto* h = static_cast<StoreHandle*>(store);
    std::lock_guard<std::mutex> lock(h->mtx);
    if (h->store == nullptr) return -1;
    if (h->syncCallback) {
        h->store->UnRegisterSyncCallback();
        h->syncCallback.reset();
    }
    auto cb = std::make_shared<CSyncCallback>(callback, context);
    Status status = h->store->RegisterSyncCallback(cb);
    if (status != Status::SUCCESS) return static_cast<int32_t>(status);
    h->syncCallback = cb;
    return 0;
}

int32_t OhosKV_RegisterDeathListener(void* store, void (*callback)(void* context), void* context)
{
    if (store == nullptr) return -1;
    auto* h = static_cast<StoreHandle*>(store);
    std::lock_guard<std::mutex> lock(h->mtx);
    if (h->store == nullptr) return -1;
    if (h->deathRecipient) {
        // Unregister previous first
        DistributedKvDataManager::GetInstance().UnRegisterKvStoreServiceDeathRecipient(h->deathRecipient);
        h->deathRecipient.reset();
    }
    auto dr = std::make_shared<CDeathRecipient>(callback, context);
    DistributedKvDataManager::GetInstance().RegisterKvStoreServiceDeathRecipient(dr);
    h->deathRecipient = dr;
    return 0;
}

int32_t OhosKV_Sync(void* store, const char** devices, uint32_t devCount, int32_t mode)
{
    if (store == nullptr || devices == nullptr || devCount == 0) return -1;
    auto* h = static_cast<StoreHandle*>(store);
    std::lock_guard<std::mutex> lock(h->mtx);
    if (h->store == nullptr) return -1;
    std::vector<std::string> deviceList;
    for (uint32_t i = 0; i < devCount; ++i) {
        if (devices[i] != nullptr) {
            deviceList.push_back(devices[i]);
        }
    }
    if (deviceList.empty()) return -1;
    Status status = h->store->Sync(deviceList, static_cast<DistributedKv::SyncMode>(mode));
    return (status == Status::SUCCESS) ? 0 : static_cast<int32_t>(status);
}

void OhosKV_CloseStore(void* store)
{
    if (store == nullptr) return;
    auto* h = static_cast<StoreHandle*>(store);
    delete h;
}

} // extern "C"

int32_t OhosKV_GetByPrefix(void* store, const char* prefix, OhosKV_EntryCallback callback, void* context)
{
    if (store == nullptr || prefix == nullptr || callback == nullptr) return -1;
    auto* h = static_cast<StoreHandle*>(store);
    std::lock_guard<std::mutex> lock(h->mtx);
    if (h->store == nullptr) return -1;
    Key keyPrefix(prefix);
    std::vector<Entry> entries;
    Status status = h->store->GetEntries(keyPrefix, entries);
    if (status != Status::SUCCESS) return static_cast<int32_t>(status);
    for (const auto& e : entries) {
        std::string key = e.key.ToString();
        std::string value = e.value.ToString();
        callback(key.c_str(), value.c_str(), context);
    }
    return 0;
}

int32_t OhosKV_DeleteByPrefix(void* store, const char* prefix)
{
    if (store == nullptr || prefix == nullptr) return -1;
    auto* h = static_cast<StoreHandle*>(store);
    std::lock_guard<std::mutex> lock(h->mtx);
    if (h->store == nullptr) return -1;
    Key keyPrefix(prefix);
    std::vector<Entry> entries;
    Status status = h->store->GetEntries(keyPrefix, entries);
    if (status != Status::SUCCESS) return static_cast<int32_t>(status);
    std::vector<Key> keys;
    for (auto& e : entries) {
        keys.push_back(e.key);
    }
    if (keys.empty()) return 0;
    status = h->store->DeleteBatch(keys);
    return (status == Status::SUCCESS) ? 0 : static_cast<int32_t>(status);
}
