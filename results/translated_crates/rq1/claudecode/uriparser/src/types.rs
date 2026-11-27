//! 核心类型定义 — RFC 3986 URI 解析库
//!
//! 该模块定义了 URI、路径段、IPv4/IPv6 地址等核心数据结构。

/// IPv4 地址，4 个字节存储 4 个 octet
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UriIp4 {
    pub data: [u8; 4],
}

/// IPv6 地址，16 个字节存储 8 个 quad
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UriIp6 {
    pub data: [u8; 16],
}

/// 主机数据类型：IPv4、IPv6、IPvFuture 或注册名
#[derive(Debug, Clone)]
#[derive(Default)]
pub enum HostData {
    /// 注册名（普通文本主机名）
    #[default]
    RegName,
    /// IPv4 地址
    Ip4(UriIp4),
    /// IPv6 地址
    Ip6(UriIp6),
    /// IPvFuture 地址（文本形式）
    IpFuture(String),
}


/// RFC 3986 URI 结构
///
/// 所有文本组件均为拥有的字符串。缺失组件为 `None`。
#[derive(Debug, Clone)]
pub struct Uri {
    /// 方案（如 "http"、"https"），不含冒号
    pub scheme: Option<String>,
    /// 用户信息（如 "user:pass"），不含 @
    pub user_info: Option<String>,
    /// 主机文本（不含方括号）
    pub host_text: Option<String>,
    /// 结构化主机数据
    pub host_data: HostData,
    /// 端口文本（如 "80"、"443"）
    pub port_text: Option<String>,
    /// 路径段列表
    pub path_segments: Vec<String>,
    /// 是否为绝对路径（以 "/" 开头）
    pub absolute_path: bool,
    /// 查询字符串，不含前导 "?"
    pub query: Option<String>,
    /// 片段标识符，不含前导 "#"
    pub fragment: Option<String>,
}

impl Default for Uri {
    fn default() -> Self {
        Uri {
            scheme: None,
            user_info: None,
            host_text: None,
            host_data: HostData::RegName,
            port_text: None,
            path_segments: Vec::new(),
            absolute_path: false,
            query: None,
            fragment: None,
        }
    }
}

impl Uri {
    /// 检查 URI 是否设置了主机组件
    pub fn has_host(&self) -> bool {
        self.host_text.is_some()
            || matches!(self.host_data, HostData::Ip4(_) | HostData::Ip6(_))
    }
}

/// URI 解析错误
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UriError {
    /// 语法错误
    Syntax,
    /// 空指针
    Null,
    /// 内存分配失败
    Malloc,
    /// 输出缓冲区太小
    OutputTooLarge,
    /// 范围无效
    RangeInvalid,
    /// 未实现
    NotImplemented,
    /// AddBaseUri 中的基础 URI 不是绝对 URI
    AddBaseRelBase,
    /// RemoveBaseUri 中的基础 URI 不是绝对 URI
    RemoveBaseRelBase,
    /// RemoveBaseUri 中的源 URI 不是绝对 URI
    RemoveBaseRelSource,
    /// 设置用户信息时主机未设置
    SetUserInfoHostNotSet,
    /// 设置端口时主机未设置
    SetPortHostNotSet,
    /// 设置主机时用户信息已设置
    SetHostUserInfoSet,
    /// 设置主机时端口已设置
    SetHostPortSet,
}

impl UriError {
    /// 返回错误的数值代码（匹配原始 C 库）
    pub fn code(&self) -> i32 {
        match self {
            UriError::Syntax => 1,
            UriError::Null => 2,
            UriError::Malloc => 3,
            UriError::OutputTooLarge => 4,
            UriError::RangeInvalid => 9,
            UriError::NotImplemented => 8,
            UriError::AddBaseRelBase => 5,
            UriError::RemoveBaseRelBase => 6,
            UriError::RemoveBaseRelSource => 7,
            UriError::SetUserInfoHostNotSet => 12,
            UriError::SetPortHostNotSet => 13,
            UriError::SetHostUserInfoSet => 14,
            UriError::SetHostPortSet => 15,
        }
    }
}

/// URI 解析状态
pub struct ParserState {
    /// 正在填充的 URI
    pub uri: Uri,
    /// 错误位置（发生语法错误的位置）
    pub error_pos: Option<usize>,
    /// 错误码
    pub error_code: Option<UriError>,
}

impl Default for ParserState {
    fn default() -> Self {
        Self::new()
    }
}

impl ParserState {
    pub fn new() -> Self {
        ParserState {
            uri: Uri::default(),
            error_pos: None,
            error_code: None,
        }
    }
}

/// 查询元素（键值对）
#[derive(Debug, Clone)]
pub struct QueryItem {
    /// 键
    pub key: String,
    /// 值，可为空字符串（表示仅键无等号）
    pub value: Option<String>,
}

/// 换行转换模式
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BreakConversion {
    /// 转换为 Unix 换行（LF）
    ToLf,
    /// 转换为 Windows 换行（CRLF）
    ToCrLf,
    /// 转换为 Mac 换行（CR）
    ToCr,
    /// 不修改换行
    DontTouch,
}

/// 归一化掩码 — 指定 URI 中需要归一化的组件
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NormalizationMask(u32);

impl Default for NormalizationMask {
    fn default() -> Self {
        Self::new()
    }
}

impl NormalizationMask {
    pub const NORMALIZED: u32 = 0;
    pub const SCHEME: u32 = 1 << 0;
    pub const USER_INFO: u32 = 1 << 1;
    pub const HOST: u32 = 1 << 2;
    pub const PATH: u32 = 1 << 3;
    pub const QUERY: u32 = 1 << 4;
    pub const FRAGMENT: u32 = 1 << 5;
    pub const PORT: u32 = 1 << 6;

    pub fn new() -> Self {
        NormalizationMask(0)
    }

    pub fn contains(&self, mask: u32) -> bool {
        self.0 & mask != 0
    }

    pub fn set(&mut self, mask: u32) {
        self.0 |= mask;
    }

    pub fn value(&self) -> u32 {
        self.0
    }
}

/// URI 引用解析选项
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[derive(Default)]
pub struct ResolutionOptions(u32);

impl ResolutionOptions {
    /// 严格遵循 RFC
    pub const STRICTLY: u32 = 0;
    /// 将具有相同方案的待解析 URI 视为无方案
    pub const IDENTICAL_SCHEME_COMPAT: u32 = 1 << 0;
}


impl ResolutionOptions {
    pub fn new() -> Self {
        ResolutionOptions(0)
    }

    pub fn with_options(options: u32) -> Self {
        ResolutionOptions(options)
    }

    pub fn contains(&self, opt: u32) -> bool {
        self.0 & opt != 0
    }

    pub fn value(&self) -> u32 {
        self.0
    }
}
