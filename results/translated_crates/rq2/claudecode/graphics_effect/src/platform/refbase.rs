// Copyright (c) 2025 Huawei Device Co., Ltd. Licensed under the Apache License, Version 2.0
// RefBase-like reference counting support.
use std::sync::atomic::{AtomicI32, Ordering};

pub struct RefBase { ref_count: AtomicI32 }
impl RefBase {
    pub fn new() -> Self { Self { ref_count: AtomicI32::new(1) } }
    pub fn inc_ref(&self) { self.ref_count.fetch_add(1, Ordering::Relaxed); }
    pub fn dec_ref(&self) -> bool { self.ref_count.fetch_sub(1, Ordering::Release) == 1 }
    pub fn ref_count(&self) -> i32 { self.ref_count.load(Ordering::Acquire) }
}
