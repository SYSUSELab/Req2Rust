// HFSM2 Rust Port - 核心类型定义
// 对应原 C++ 中的基本类型别名、枚举和工具结构体

#![allow(dead_code)]

// ---------------------------------------------------------------------------
// 基础数值类型
// ---------------------------------------------------------------------------

/// 短整型，用于 Prong, RegionID
pub type Short = u8;
/// 无效 Short 值
pub const INVALID_SHORT: Short = u8::MAX;

/// 分支索引 (对应原 C++ Prong)
pub type Prong = Short;
/// 无效 Prong 值
pub const INVALID_PRONG: Prong = INVALID_SHORT;

/// 区域 ID
pub type RegionID = Short;
/// 无效 RegionID 值
pub const INVALID_REGION_ID: RegionID = INVALID_SHORT;

/// Fork ID
pub type ForkID = i16;
/// 无效 ForkID 值
pub const INVALID_FORK_ID: ForkID = i16::MIN;

/// 长整型，用于 StateID
pub type Long = u16;
/// 无效 Long 值
pub const INVALID_LONG: Long = u16::MAX;

/// 状态 ID
pub type StateID = Long;
/// 无效 StateID 值
pub const INVALID_STATE_ID: StateID = INVALID_LONG;
/// 根状态 ID
pub const ROOT_ID: StateID = 0;

// ---------------------------------------------------------------------------
// TransitionType — 转换类型
// ---------------------------------------------------------------------------

/// 转换类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransitionType {
    /// 根据区域类型自动选择转换方式
    Change,
    /// 强制重新开始（激活初始状态）
    Restart,
    /// 恢复到之前活跃的子状态
    Resume,
    /// 由区域的 select() 方法选择子状态
    Select,
    /// 由 utility/rank 选择子状态
    Utilize,
    /// 加权随机选择子状态
    Randomize,
    /// 仅调度（等父区域激活时生效）
    Schedule,
}

// ---------------------------------------------------------------------------
// Method — 状态方法类型
// ---------------------------------------------------------------------------

/// 状态方法枚举，用于日志/调试
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Method {
    None,
    Select,
    Rank,
    Utility,
    EntryGuard,
    Enter,
    Reenter,
    PreUpdate,
    Update,
    PostUpdate,
    PreReact,
    React,
    PostReact,
    Query,
    ExitGuard,
    Exit,
    PlanSucceeded,
    PlanFailed,
}

impl Method {
    /// 返回方法名的字符串表示
    pub fn name(&self) -> &'static str {
        match self {
            Method::None => "none",
            Method::Select => "select",
            Method::Rank => "rank",
            Method::Utility => "utility",
            Method::EntryGuard => "entryGuard",
            Method::Enter => "enter",
            Method::Reenter => "reenter",
            Method::PreUpdate => "preUpdate",
            Method::Update => "update",
            Method::PostUpdate => "postUpdate",
            Method::PreReact => "preReact",
            Method::React => "react",
            Method::PostReact => "postReact",
            Method::Query => "query",
            Method::ExitGuard => "exitGuard",
            Method::Exit => "exit",
            Method::PlanSucceeded => "planSucceeded",
            Method::PlanFailed => "planFailed",
        }
    }
}

// ---------------------------------------------------------------------------
// Transition — 转换请求
// ---------------------------------------------------------------------------

/// 转换请求
#[derive(Debug, Clone)]
pub struct Request {
    /// 转换类型
    pub trans_type: TransitionType,
    /// 目标状态在区域内的子状态索引（用于区域级转换）
    pub index: Short,
}

// ---------------------------------------------------------------------------
// 空 Payload 和空 Context
// ---------------------------------------------------------------------------

/// 空 Payload 占位类型
#[derive(Debug, Clone, Copy, Default)]
pub struct EmptyPayload;

/// 空 Context 占位类型（对应原 C++ EmptyContext）
#[derive(Debug, Clone, Copy, Default)]
pub struct EmptyContext;

// ---------------------------------------------------------------------------
// 激活策略标记类型
// ---------------------------------------------------------------------------

/// 自动激活策略标记
#[derive(Debug, Clone, Copy)]
pub struct Automatic;

/// 手动激活策略标记
#[derive(Debug, Clone, Copy)]
pub struct Manual;

// ---------------------------------------------------------------------------
// 反应顺序标记类型
// ---------------------------------------------------------------------------

/// 自顶向下反应顺序标记
#[derive(Debug, Clone, Copy)]
pub struct TopDown;

/// 自底向上反应顺序标记
#[derive(Debug, Clone, Copy)]
pub struct BottomUp;

// ---------------------------------------------------------------------------
// 区域策略枚举
// ---------------------------------------------------------------------------

/// 区域策略
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Strategy {
    Composite,
    Resumable,
    Selectable,
    Utilitarian,
    RandomUtil,
}

// ---------------------------------------------------------------------------
// TaskStatus — 计划任务状态
// ---------------------------------------------------------------------------

/// 任务执行结果
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskResult {
    None,
    Success,
    Failure,
}

/// 计划任务状态
#[derive(Debug, Clone, Copy)]
pub struct TaskStatus {
    pub result: TaskResult,
    pub outer: bool,
}

impl Default for TaskStatus {
    fn default() -> Self {
        TaskStatus {
            result: TaskResult::None,
            outer: false,
        }
    }
}

// ---------------------------------------------------------------------------
// StatusEvent — 计划状态事件
// ---------------------------------------------------------------------------

/// 计划状态事件
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusEvent {
    Succeeded,
    Failed,
}

// ---------------------------------------------------------------------------
// FeatureTag — 特性位标记
// ---------------------------------------------------------------------------

/// 特性标记位
pub mod feature {
    pub const TYPEINDEX: u16 = 1 << 0;
    pub const DEBUG_STATE_TYPE: u16 = 1 << 1;
    pub const PLANS: u16 = 1 << 2;
    pub const SERIALIZATION: u16 = 1 << 3;
    pub const STRUCTURE_REPORT: u16 = 1 << 4;
    pub const TRANSITION_HISTORY: u16 = 1 << 5;
    pub const UTILITY_THEORY: u16 = 1 << 6;
    pub const VERBOSE_DEBUG_LOG: u16 = 1 << 7;
    pub const LOG_INTERFACE: u16 = 1 << 8;
}

// ---------------------------------------------------------------------------
// 工具函数
// ---------------------------------------------------------------------------

/// 计算 ceil(n / to)
pub const fn ceiling_divide(n: u64, to: u64) -> u64 {
    (n + to - 1) / to
}

/// 位宽：计算能表示 v 的最小位数
pub const fn bit_contain(v: Short) -> Short {
    if v <= 1 { 0 }
    else if v <= 2 { 1 }
    else if v <= 4 { 2 }
    else if v <= 8 { 3 }
    else if v <= 16 { 4 }
    else if v <= 32 { 5 }
    else if v <= 64 { 6 }
    else if v <= 128 { 7 }
    else { 8 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bit_contain() {
        assert_eq!(bit_contain(1), 0);
        assert_eq!(bit_contain(2), 1);
        assert_eq!(bit_contain(3), 2);
        assert_eq!(bit_contain(4), 2);
        assert_eq!(bit_contain(7), 3);
        assert_eq!(bit_contain(8), 3);
        assert_eq!(bit_contain(9), 4);
    }

    #[test]
    fn test_ceiling_divide() {
        assert_eq!(ceiling_divide(5, 2), 3);
        assert_eq!(ceiling_divide(4, 2), 2);
        assert_eq!(ceiling_divide(0, 1), 0);
    }
}
