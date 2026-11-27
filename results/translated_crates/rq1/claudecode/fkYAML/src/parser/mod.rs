// YAML 解析器模块入口
// 所属模块: parser, 依赖: lexer, deserializer

mod deserializer;
mod lexer;

use crate::error::Error;
use crate::node::YamlNode;

/// 从 YAML 字符串解析单个文档。
pub fn from_str(input: &str) -> Result<YamlNode, Error> {
    deserializer::Deserializer::new(input).deserialize()
}

/// 从 YAML 字符串解析多个文档。
pub fn from_str_multi(input: &str) -> Result<Vec<YamlNode>, Error> {
    deserializer::Deserializer::new(input).deserialize_docs()
}
