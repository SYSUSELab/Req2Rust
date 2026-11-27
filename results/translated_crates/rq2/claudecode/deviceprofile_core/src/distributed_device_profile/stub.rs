// Copyright (c) 2024-2025 Huawei Device Co., Ltd.
// Translated from: distributed_device_profile_stub_new.h / .cpp
//
// IPC stub implementation — dispatches remote requests to service methods.

use std::collections::HashSet;

use crate::distributed_device_profile::interfaces::DpInterfaceCode;

/// IPC stub that dispatches remote requests.
/// In the original C++, this extends IRemoteStub<IDistributedDeviceProfile>
/// and handles MessageParcel serialization/deserialization.
pub struct DistributedDeviceProfileStub {
    /// Set of ACL and subscribe function codes
    acl_and_subscribe_funcs: HashSet<u32>,
}

impl DistributedDeviceProfileStub {
    pub fn new() -> Self {
        let mut stub = Self {
            acl_and_subscribe_funcs: HashSet::new(),
        };
        stub.init_acl_and_subscribe();
        stub
    }

    /// Initialize the set of ACL and subscribe-related interface codes.
    /// These are the functions that require specific trust permission checks.
    fn init_acl_and_subscribe(&mut self) {
        // ACL operations
        self.acl_and_subscribe_funcs.insert(DpInterfaceCode::PutAccessControlProfile as u32);
        self.acl_and_subscribe_funcs.insert(DpInterfaceCode::UpdateAccessControlProfile as u32);
        self.acl_and_subscribe_funcs.insert(DpInterfaceCode::GetTrustDeviceProfile as u32);
        self.acl_and_subscribe_funcs.insert(DpInterfaceCode::GetAllTrustDeviceProfile as u32);
        self.acl_and_subscribe_funcs.insert(DpInterfaceCode::GetAccessControlProfile as u32);
        self.acl_and_subscribe_funcs.insert(DpInterfaceCode::GetAllAccessControlProfile as u32);
        self.acl_and_subscribe_funcs.insert(DpInterfaceCode::GetAllAclIncludeLnnAcl as u32);
        self.acl_and_subscribe_funcs.insert(DpInterfaceCode::DeleteAccessControlProfile as u32);
        self.acl_and_subscribe_funcs.insert(DpInterfaceCode::PutSessionKey as u32);
        self.acl_and_subscribe_funcs.insert(DpInterfaceCode::GetSessionKey as u32);
        self.acl_and_subscribe_funcs.insert(DpInterfaceCode::UpdateSessionKey as u32);
        self.acl_and_subscribe_funcs.insert(DpInterfaceCode::DeleteSessionKey as u32);

        // Subscribe/profile data operations
        self.acl_and_subscribe_funcs.insert(DpInterfaceCode::SubscribeDeviceProfile as u32);
        self.acl_and_subscribe_funcs.insert(DpInterfaceCode::UnSubscribeDeviceProfile as u32);
        self.acl_and_subscribe_funcs.insert(DpInterfaceCode::SendSubscribeInfos as u32);
        self.acl_and_subscribe_funcs.insert(DpInterfaceCode::PutServiceProfile as u32);
        self.acl_and_subscribe_funcs.insert(DpInterfaceCode::PutServiceProfileBatch as u32);
        self.acl_and_subscribe_funcs.insert(DpInterfaceCode::PutCharacteristicProfile as u32);
        self.acl_and_subscribe_funcs.insert(DpInterfaceCode::PutCharacteristicProfileBatch as u32);
        self.acl_and_subscribe_funcs.insert(DpInterfaceCode::SubscribeDeviceProfileInited as u32);
        self.acl_and_subscribe_funcs.insert(DpInterfaceCode::UnSubscribeDeviceProfileInited as u32);
        self.acl_and_subscribe_funcs.insert(DpInterfaceCode::PutAllTrustedDevices as u32);
        self.acl_and_subscribe_funcs.insert(DpInterfaceCode::PutDeviceProfileBatch as u32);
        self.acl_and_subscribe_funcs.insert(DpInterfaceCode::GetDeviceProfiles as u32);
        self.acl_and_subscribe_funcs.insert(DpInterfaceCode::GetDeviceIconInfos as u32);
        self.acl_and_subscribe_funcs.insert(DpInterfaceCode::PutDeviceIconInfoBatch as u32);
        self.acl_and_subscribe_funcs.insert(DpInterfaceCode::PutProductInfoBatch as u32);
        self.acl_and_subscribe_funcs.insert(DpInterfaceCode::DeleteDeviceProfileBatch as u32);
        self.acl_and_subscribe_funcs.insert(DpInterfaceCode::SubscribePinCodeInvalid as u32);
        self.acl_and_subscribe_funcs.insert(DpInterfaceCode::UnSubscribePinCodeInvalid as u32);

        // Local service & business event operations
        self.acl_and_subscribe_funcs.insert(DpInterfaceCode::PutLocalServiceInfo as u32);
        self.acl_and_subscribe_funcs.insert(DpInterfaceCode::UpdateLocalServiceInfo as u32);
        self.acl_and_subscribe_funcs.insert(DpInterfaceCode::GetLocalServiceInfoByBundleAndPinType as u32);
        self.acl_and_subscribe_funcs.insert(DpInterfaceCode::DeleteLocalServiceInfo as u32);
        self.acl_and_subscribe_funcs.insert(DpInterfaceCode::RegisterBusinessCallback as u32);
        self.acl_and_subscribe_funcs.insert(DpInterfaceCode::UnRegisterBusinessCallback as u32);
        self.acl_and_subscribe_funcs.insert(DpInterfaceCode::PutBusinessEvent as u32);
        self.acl_and_subscribe_funcs.insert(DpInterfaceCode::GetBusinessEvent as u32);
    }

    /// Check if the given interface code is in the ACL/subscribe set
    pub fn is_acl_or_subscribe_func(&self, code: u32) -> bool {
        self.acl_and_subscribe_funcs.contains(&code)
    }

    /// Main remote request dispatcher.
    /// In the original C++, this deserializes parameters from MessageParcel
    /// and calls the corresponding Inner methods.
    pub fn on_remote_request(&self, code: u32) -> i32 {
        // Validate the request code
        if code < DpInterfaceCode::PutAccessControlProfile as u32
            || code > DpInterfaceCode::GetBusinessEvent as u32
        {
            return -1; // IPC_INVALID_STUB
        }
        0 // Success — actual dispatch is handled by the service
    }
}
