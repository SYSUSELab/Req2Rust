// HFSM2 Rust Port - 配置系统
// 对应原 C++ G_ 和 M_ 模板，提供类型级别的配置

use crate::types::*;

// ---------------------------------------------------------------------------
// Config trait — 配置组合子
// ---------------------------------------------------------------------------

/// 状态机配置 trait
/// 对应原 C++ G_<...> 模板
pub trait Config: 'static {
    /// 上下文类型
    type Context: 'static;
    /// 激活策略 (Automatic / Manual)
    type Activation: 'static;
    /// 反应顺序 (TopDown / BottomUp)
    type ReactOrder: 'static;
    /// Payload 类型
    type Payload: 'static;

    /// 排名类型 (utility feature)
    type Rank: 'static;
    /// 效用类型 (utility feature)
    type Utility: 'static;

    /// 替换限制
    const SUBSTITUTION_LIMIT: Short;
    /// 任务容量 (plans feature)
    const TASK_CAPACITY: Long;
    /// 特性标记
    const FEATURE_TAG: u16;

    /// 更改上下文类型
    type WithContext<T: 'static>: Config;
    /// 更改 Payload 类型
    type WithPayload<T: 'static>: Config;
    /// 手动激活
    type ManualActivation: Config;
    /// 自底向上反应
    type BottomUpReactions: Config;
}

// ---------------------------------------------------------------------------
// 默认配置参数
// ---------------------------------------------------------------------------

/// 默认配置
/// 对应原 C++ 中的 Config using (默认 G_)
pub struct DefaultConfig;

impl Config for DefaultConfig {
    type Context = EmptyContext;
    type Activation = Automatic;
    type ReactOrder = TopDown;
    type Payload = EmptyPayload;
    type Rank = i8;
    type Utility = f32;

    const SUBSTITUTION_LIMIT: Short = 4;
    const TASK_CAPACITY: Long = INVALID_LONG;
    const FEATURE_TAG: u16 = feature::PLANS | feature::TRANSITION_HISTORY;

    type WithContext<T: 'static> = ConcreteConfig<T, Automatic, TopDown, EmptyPayload, i8, f32, 4, { INVALID_LONG }, { feature::PLANS | feature::TRANSITION_HISTORY }>;
    type WithPayload<T: 'static> = ConcreteConfig<EmptyContext, Automatic, TopDown, T, i8, f32, 4, { INVALID_LONG }, { feature::PLANS | feature::TRANSITION_HISTORY }>;
    type ManualActivation = ConcreteConfig<EmptyContext, Manual, TopDown, EmptyPayload, i8, f32, 4, { INVALID_LONG }, { feature::PLANS | feature::TRANSITION_HISTORY }>;
    type BottomUpReactions = ConcreteConfig<EmptyContext, Automatic, BottomUp, EmptyPayload, i8, f32, 4, { INVALID_LONG }, { feature::PLANS | feature::TRANSITION_HISTORY }>;
}

// ---------------------------------------------------------------------------
// 具体配置 — 将类型参数具体化为一个结构体
// ---------------------------------------------------------------------------

/// 具体配置类型
/// 参数化所有配置维度的具体类型
pub struct ConcreteConfig<
    Ctx = EmptyContext,
    Act = Automatic,
    RO = TopDown,
    P = EmptyPayload,
    R = i8,
    U = f32,
    const SL: Short = 4,
    const TC: Long = { INVALID_LONG },
    const FT: u16 = { feature::PLANS | feature::TRANSITION_HISTORY },
> {
    _phantom: std::marker::PhantomData<(Ctx, Act, RO, P, R, U)>,
}

impl<
    Ctx: 'static,
    Act: 'static,
    RO: 'static,
    P: 'static,
    R: 'static,
    U: 'static,
    const SL: Short,
    const TC: Long,
    const FT: u16,
> Config for ConcreteConfig<Ctx, Act, RO, P, R, U, SL, TC, FT> {
    type Context = Ctx;
    type Activation = Act;
    type ReactOrder = RO;
    type Payload = P;
    type Rank = R;
    type Utility = U;

    const SUBSTITUTION_LIMIT: Short = SL;
    const TASK_CAPACITY: Long = TC;
    const FEATURE_TAG: u16 = FT;

    type WithContext<T: 'static> = ConcreteConfig<T, Act, RO, P, R, U, SL, TC, FT>;
    type WithPayload<T: 'static> = ConcreteConfig<Ctx, Act, RO, T, R, U, SL, TC, FT>;
    type ManualActivation = ConcreteConfig<Ctx, Manual, RO, P, R, U, SL, TC, FT>;
    type BottomUpReactions = ConcreteConfig<Ctx, Act, BottomUp, P, R, U, SL, TC, FT>;
}

// ---------------------------------------------------------------------------
// Config 扩展 trait — 提供便捷的类型别名构建方法
// ---------------------------------------------------------------------------

/// 扩展 Config，提供与 HFSM2 M_ 类似的类型别名
pub trait ConfigExt: Config + Sized {
    /// 带负载的转换类型
    type Transition;
    /// 带负载的 Task 类型
    type Task;

    /// 构建 Composite 区域
    type Composite<Head, SubStates>: Region;
    /// 构建 Resumable 区域
    type Resumable<Head, SubStates>: Region;
    /// 构建 Orthogonal 区域
    type Orthogonal<Head, SubStates>: Region;

    /// Composite Root
    type Root<Head, SubStates>: RootRegion;
    /// Composite PeerRoot (无头区域)
    type PeerRoot<SubStates>: RootRegion;

    /// 状态 ID 查找
    fn state_id_of<T: 'static>() -> Option<StateID>;
    /// 区域 ID 查找
    fn region_id_of<T: 'static>() -> Option<RegionID>;
}

// ---------------------------------------------------------------------------
// 区域 trait
// ---------------------------------------------------------------------------

/// 区域 trait — 任何区域类型都需要实现
pub trait Region: 'static {
    /// 区域头状态类型 (void 表示无头)
    type Head: 'static;
    /// 区域策略
    const STRATEGY: Strategy;
    /// 子状态数量
    const SUB_STATE_COUNT: usize;
}

/// 根区域 trait
pub trait RootRegion: 'static {
    /// 对应的配置类型
    type Cfg: Config;
    /// 内部区域类型
    type Inner: Region;
}

// ---------------------------------------------------------------------------
// 测试
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        assert_eq!(DefaultConfig::SUBSTITUTION_LIMIT, 4);
    }
}
