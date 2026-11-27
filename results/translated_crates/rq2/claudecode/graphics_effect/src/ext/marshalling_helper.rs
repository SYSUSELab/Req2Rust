// Copyright (c) 2025 Huawei Device Co., Ltd. Licensed under the Apache License, Version 2.0
use crate::common::*;
use crate::params::*;

/// Marshaling helper for serializing/deserializing GEX effect parameters.
pub struct GEXMarshallingHelper;

impl GEXMarshallingHelper {
    pub fn marshal(_params: &dyn std::any::Any) -> Vec<u8> { Vec::new() }
    pub fn unmarshal(_data: &[u8]) -> Option<Box<dyn std::any::Any>> { None }
}
