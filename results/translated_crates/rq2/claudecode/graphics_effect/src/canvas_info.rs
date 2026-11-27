// Copyright (c) 2025 Huawei Device Co., Ltd.
// Licensed under the Apache License, Version 2.0

use crate::common::Matrix;

/// Canvas geometry and transform information passed to shader filters.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CanvasInfo {
    pub geo_width: f32,
    pub geo_height: f32,
    pub tran_x: f32,
    pub tran_y: f32,
    pub mat: Matrix,
}
