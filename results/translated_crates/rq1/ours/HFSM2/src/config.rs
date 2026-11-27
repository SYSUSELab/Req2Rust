pub use crate::*;

// 管理编译时特性开关，计算并导出 FeatureTag 位掩码，提供条件编译用断言宏。


// unit_id: unit.rust.config.feature_tag
// description: 定义 FeatureTag 结构体（value: u16），实现 from_features 方法根据 cargo features 计算位掩码，并导出编译时常量 HFSM2_FEATURE_TAG。
// requirements_refs: requirements://HFSM2/files/development_hfsm2_detail_config_hpp
// BEGIN GENERATED BODY unit.rust.config.feature_tag
pub struct FeatureTag {
    pub value: u16,
}

impl FeatureTag {
    pub const fn from_features() -> Self {
        let mut tag: u16 = 0;
        if cfg!(feature = "typeindex") {
            tag |= 1 << 0;
        }
        if cfg!(feature = "debug_state_type") {
            tag |= 1 << 1;
        }
        if cfg!(feature = "plans") {
            tag |= 1 << 2;
        }
        if cfg!(feature = "serialization") {
            tag |= 1 << 3;
        }
        if cfg!(feature = "structure_report") {
            tag |= 1 << 4;
        }
        if cfg!(feature = "transition_history") {
            tag |= 1 << 5;
        }
        if cfg!(feature = "utility_theory") {
            tag |= 1 << 6;
        }
        let mut log_set = false;
        if cfg!(feature = "verbose_debug_log") {
            tag |= 1 << 7;
            tag |= 1 << 8;
            log_set = true;
        }
        if cfg!(feature = "log_interface") && !log_set {
            tag |= 1 << 8;
        }
        FeatureTag { value: tag }
    }
}

pub const HFSM2_FEATURE_TAG: FeatureTag = FeatureTag::from_features();
// END GENERATED BODY unit.rust.config.feature_tag

// unit_id: unit.rust.config.assert
// description: 定义 hfsm2_assert! 宏：当启用了 debug_assertions 和 assert feature 时，展开为 debug_assert!，否则展开为空操作，不评估表达式。
// requirements_refs: requirements://HFSM2/files/development_hfsm2_detail_shared_macros_on_hpp, requirements://HFSM2/files/development_hfsm2_detail_shared_macros_off_hpp
// BEGIN GENERATED BODY unit.rust.config.assert
#[cfg(all(debug_assertions, feature = "assert", target_env = "msvc"))]
#[macro_export]
macro_rules! hfsm2_assert {
    ($x:expr) => {{
        let __hfsm2_assert_val: bool = $x;
        if !__hfsm2_assert_val {
            ::std::intrinsics::breakpoint();
        }
    }};
}

#[cfg(not(all(debug_assertions, feature = "assert", target_env = "msvc")))]
#[macro_export]
macro_rules! hfsm2_assert {
    ($x:expr) => {
        {}
    };
}
// END GENERATED BODY unit.rust.config.assert

// BEGIN REPAIR PATCH unit.rust.config.assert_or
#[cfg(all(debug_assertions, feature = "assert", target_env = "msvc"))]
#[macro_export]
macro_rules! hfsm2_assert_or {
    ($y:expr, $n:expr) => { $y };
}

#[cfg(not(all(debug_assertions, feature = "assert", target_env = "msvc")))]
#[macro_export]
macro_rules! hfsm2_assert_or {
    ($y:expr, $n:expr) => { $n };
}
// END REPAIR PATCH unit.rust.config.assert_or

#[cfg(test)]
mod tests {
    use super::HFSM2_FEATURE_TAG;

    #[cfg(feature = "typeindex")]
    #[test]
    fn feature_tag_typeindex_default_enabled() {
        let tag = HFSM2_FEATURE_TAG;
        assert_eq!(tag.value & (1 << 0), 1 << 0, "bit 0 must be set by default");
    }

    #[cfg(not(feature = "typeindex"))]
    #[test]
    fn feature_tag_typeindex_disabled() {
        let tag = HFSM2_FEATURE_TAG;
        assert_eq!(tag.value & (1 << 0), 0, "bit 0 must be cleared without typeindex");
    }

    #[cfg(all(debug_assertions, feature = "assert", target_env = "msvc"))]
    #[test]
    fn assert_or_active_selects_y() {
        let val = crate::hfsm2_assert_or!(1, 2);
        assert_eq!(val, 1);
    }

    #[cfg(not(all(debug_assertions, feature = "assert", target_env = "msvc")))]
    #[test]
    fn assert_or_inactive_selects_n() {
        let val = crate::hfsm2_assert_or!(1, 2);
        assert_eq!(val, 2);
    }
}

