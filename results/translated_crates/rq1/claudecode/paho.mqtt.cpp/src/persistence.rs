// persistence.rs - 持久化接口
// 对应 C++ 文件: include/mqtt/iclient_persistence.h, src/iclient_persistence.cpp

use crate::error::Result;

/// 持久化类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PersistenceType {
    /// 无持久化
    None,
    /// 基于文件的默认持久化
    File,
    /// 用户自定义持久化
    Custom,
}

/// 客户端持久化接口 — 用于在断开连接期间保存/恢复消息
pub trait ClientPersistence: Send + Sync {
    /// 打开持久化存储
    fn open(&mut self, client_id: &str, server_uri: &str) -> Result<()>;

    /// 关闭持久化存储
    fn close(&mut self) -> Result<()>;

    /// 清空持久化数据
    fn clear(&mut self) -> Result<()>;

    /// 检查持久化存储中是否包含指定键
    fn contains_key(&self, key: &str) -> bool;

    /// 获取指定键对应的持久化数据
    fn get(&self, key: &str) -> Result<Vec<Vec<u8>>>;

    /// 获取所有键
    fn keys(&self) -> Result<Vec<String>>;

    /// 放入持久化数据
    fn put(&mut self, key: &str, data: &[Vec<u8>]) -> Result<()>;

    /// 删除指定键的持久化数据
    fn remove(&mut self, key: &str) -> Result<()>;
}

/// 无操作的持久化实现
pub struct NoPersistence;

impl ClientPersistence for NoPersistence {
    fn open(&mut self, _client_id: &str, _server_uri: &str) -> Result<()> {
        Ok(())
    }

    fn close(&mut self) -> Result<()> {
        Ok(())
    }

    fn clear(&mut self) -> Result<()> {
        Ok(())
    }

    fn contains_key(&self, _key: &str) -> bool {
        false
    }

    fn get(&self, _key: &str) -> Result<Vec<Vec<u8>>> {
        Ok(Vec::new())
    }

    fn keys(&self) -> Result<Vec<String>> {
        Ok(Vec::new())
    }

    fn put(&mut self, _key: &str, _data: &[Vec<u8>]) -> Result<()> {
        Ok(())
    }

    fn remove(&mut self, _key: &str) -> Result<()> {
        Ok(())
    }
}
