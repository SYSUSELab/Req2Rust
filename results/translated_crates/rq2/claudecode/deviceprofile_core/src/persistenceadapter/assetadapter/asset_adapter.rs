// Copyright (c) 2024-2025 Huawei Device Co., Ltd.
// Translated from: persistenceadapter/assetadapter/asset_adapter.h / asset_adapter.cpp
//
// AssetAdapter singleton wrapping Huawei Asset (secure storage) C API for
// credential and sensitive data storage.

use std::sync::Mutex;

use log::{info, warn, error, debug};
use once_cell::sync::OnceCell;

use crate::common::errors::{DpError, DpResult};

/// Constants matching the OHOS Asset API return codes.
const SEC_ASSET_SUCCESS: i32 = 0;
const SEC_ASSET_DUPLICATED: i32 = -2;
const SEC_ASSET_NOT_FOUND: i32 = -3;

/// AssetAdapter singleton wrapping Huawei Asset (secure storage) C API.
pub struct AssetAdapter {
    _lock: Mutex<()>,
}

static INSTANCE: OnceCell<AssetAdapter> = OnceCell::new();

impl AssetAdapter {
    pub fn instance() -> &'static AssetAdapter {
        INSTANCE.get_or_init(|| AssetAdapter::new())
    }

    pub fn new() -> Self {
        AssetAdapter {
            _lock: Mutex::new(()),
        }
    }

    /// Put an asset into secure storage.
    /// In OHOS: calls AssetAdd(attr, attrCnt).
    /// Returns Ok(()) on success, Err(AssetDuplicate) if already exists.
    pub fn put_asset(&self, alias: &str, value: &[u8]) -> DpResult<()> {
        debug!("put_asset: alias={}", alias);
        if alias.is_empty() || value.is_empty() {
            error!("put_asset: alias or value is empty");
            return Err(DpError::InvalidParams);
        }
        // In OHOS: AssetAdd(attr, attrCnt)
        // For Rust, this is a placeholder abstraction.
        let ret: i32 = Self::asset_add(alias, value);
        match ret {
            SEC_ASSET_SUCCESS => {
                info!("put_asset: success for alias={}", alias);
                Ok(())
            }
            SEC_ASSET_DUPLICATED => {
                error!("add duplicated: alias={}", alias);
                Err(DpError::AssetDuplicate)
            }
            _ => {
                error!("asset add fail, error code is {}", ret);
                Err(DpError::AssetPutFail)
            }
        }
    }

    /// Update an existing asset in secure storage.
    /// In OHOS: calls AssetUpdate(query, queryCnt, attrToUpdate, updateCnt).
    pub fn update_asset(&self, alias: &str, value: &[u8]) -> DpResult<()> {
        debug!("update_asset: alias={}", alias);
        if alias.is_empty() || value.is_empty() {
            error!("update_asset: alias or value is empty");
            return Err(DpError::InvalidParams);
        }
        // In OHOS: AssetUpdate(query, queryCnt, attrToUpdate, updateCnt)
        let ret: i32 = Self::asset_update(alias, value);
        match ret {
            SEC_ASSET_SUCCESS => {
                info!("update_asset: success for alias={}", alias);
                Ok(())
            }
            SEC_ASSET_NOT_FOUND => {
                error!("not find asset: alias={}", alias);
                Err(DpError::AssetNotFound)
            }
            _ => {
                error!("asset update fail, error code is {}", ret);
                Err(DpError::AssetUpdateFail)
            }
        }
    }

    /// Get an asset from secure storage.
    /// In OHOS: calls AssetQuery(query, queryCnt, resultSet) then parses results.
    /// Returns Option<Vec<u8>> with the asset value, or None if not found.
    pub fn get_asset(&self, alias: &str) -> DpResult<Option<Vec<u8>>> {
        debug!("get_asset: alias={}", alias);
        if alias.is_empty() {
            error!("get_asset: alias is empty");
            return Err(DpError::InvalidParams);
        }
        // In OHOS: AssetQuery(query, queryCnt, resultSet)
        let result = Self::asset_query(alias);
        match result {
            Some(data) => {
                info!("get_asset: success for alias={}", alias);
                Ok(Some(data))
            }
            None => {
                debug!("get_asset: not found for alias={}", alias);
                Ok(None)
            }
        }
    }

    /// Delete an asset from secure storage.
    /// In OHOS: calls AssetRemove(query, queryCnt).
    pub fn delete_asset(&self, alias: &str) -> DpResult<()> {
        debug!("delete_asset: alias={}", alias);
        if alias.is_empty() {
            error!("delete_asset: alias is empty");
            return Err(DpError::InvalidParams);
        }
        // In OHOS: AssetRemove(query, queryCnt)
        let ret: i32 = Self::asset_remove(alias);
        match ret {
            SEC_ASSET_SUCCESS => {
                info!("delete_asset: success for alias={}", alias);
                Ok(())
            }
            _ => {
                error!("asset remove fail, error code is {}", ret);
                Err(DpError::AssetDeleteFail)
            }
        }
    }

    /// Parse an attribute from an asset result.
    /// In OHOS: calls AssetParseAttr(result, tag).
    pub fn parse_attr(&self, _result: &AssetResult, _tag: u32) -> Option<Vec<u8>> {
        // In OHOS: AssetParseAttr(result, tag)
        None
    }

    /// Free an asset result set.
    /// In OHOS: calls AssetFreeResultSet(resultSet).
    pub fn free_result_set(&self, _result: &AssetResultSet) {
        // In OHOS: AssetFreeResultSet(resultSet)
    }

    // ========================================================================
    // Private platform-specific asset API calls
    // ========================================================================

    fn asset_add(alias: &str, value: &[u8]) -> i32 {
        // In production: calls AssetAdd C API with AssetAttr array
        // Placeholder for the Rust translation.
        let _ = (alias, value);
        SEC_ASSET_SUCCESS
    }

    fn asset_update(alias: &str, value: &[u8]) -> i32 {
        // In production: calls AssetUpdate C API
        let _ = (alias, value);
        SEC_ASSET_SUCCESS
    }

    fn asset_query(alias: &str) -> Option<Vec<u8>> {
        // In production: calls AssetQuery C API and parses results
        let _ = alias;
        None
    }

    fn asset_remove(alias: &str) -> i32 {
        // In production: calls AssetRemove C API
        let _ = alias;
        SEC_ASSET_SUCCESS
    }
}

// ============================================================================
// Asset API result types (models for OHOS Asset API)
// ============================================================================

/// Represents a single asset result returned by the Asset API.
pub struct AssetResult {
    /// Raw result data
    _data: Vec<u8>,
}

/// Represents the result set returned by AssetQuery.
pub struct AssetResultSet {
    /// Number of results in the set
    _count: u32,
    /// Array of results
    _results: Vec<AssetResult>,
}

impl AssetResult {
    pub fn new() -> Self {
        AssetResult {
            _data: Vec::new(),
        }
    }
}

impl AssetResultSet {
    pub fn new() -> Self {
        AssetResultSet {
            _count: 0,
            _results: Vec::new(),
        }
    }
}
