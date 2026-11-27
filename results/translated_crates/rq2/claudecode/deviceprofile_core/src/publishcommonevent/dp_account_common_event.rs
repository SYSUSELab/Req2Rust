// Copyright (c) 2024-2025 Huawei Device Co., Ltd.
// Translated from: publishcommonevent/dp_account_common_event.h / dp_account_common_event.cpp

use log::info;

pub struct DpAccountCommonEventManager;

impl DpAccountCommonEventManager {
    pub fn new() -> Self {
        DpAccountCommonEventManager
    }

    pub fn subscribe_account_common_event(
        &self,
        event_types: &[String],
        _callback: Box<dyn Fn(i32, &str) + Send + Sync>,
    ) -> bool {
        info!("SubscribeAccountCommonEvent: {:?}", event_types);
        true
    }
}
