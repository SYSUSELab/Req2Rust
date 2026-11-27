// YAML 版本类型，对应 fkYAML 的 yaml_version_type
// 所属模块: node

/// YAML 规范版本。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum YamlVersion {
    /// YAML 1.1
    Version1_1,
    /// YAML 1.2（默认）
    Version1_2,
}

impl YamlVersion {
    /// 返回版本字符串。
    pub fn as_str(&self) -> &'static str {
        match self {
            YamlVersion::Version1_1 => "1.1",
            YamlVersion::Version1_2 => "1.2",
        }
    }
}

impl Default for YamlVersion {
    fn default() -> Self {
        YamlVersion::Version1_2
    }
}

impl std::fmt::Display for YamlVersion {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}
