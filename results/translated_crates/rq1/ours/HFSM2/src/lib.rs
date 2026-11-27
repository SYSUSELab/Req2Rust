#![allow(missing_docs, non_snake_case, non_camel_case_types, non_upper_case_globals, dead_code, unused_imports, unused_variables, unused_mut)]

// Crate 根模块，声明所有内部模块，重新导出公共类型（Machine, State, Logger, Rng 等），并定义基础类型别名和常量（StateId, Short, Long, Prong, INVALID_STATE_ID 等）。


// unit_id: unit.rust.lib.types
// description: 定义基础类型别名（StateId, Short, Long, Prong）和无效常量（INVALID_SHORT, INVALID_LONG, INVALID_STATE_ID），供其他模块引用。
// BEGIN GENERATED BODY unit.rust.lib.types
pub type StateId = usize;
pub type Short = u16;
pub type Long = u32;
pub type Prong = u16;
pub const INVALID_SHORT: Short = u16::MAX;
pub const INVALID_LONG: Long = u32::MAX;
pub const INVALID_STATE_ID: StateId = usize::MAX;
// END GENERATED BODY unit.rust.lib.types

// unit_id: unit.rust.lib.constants
// description: 定义状态机编译期容量常量，供 Core 和相关组件使用。这些值应由库用户根据具体状态机规模设置。
// BEGIN GENERATED BODY unit.rust.lib.constants
pub const STATE_COUNT: usize = 0;
pub const COMPO_COUNT: usize = 0;
pub const REQUEST_CAP: usize = 0;
pub const INVALID_PRONG: Prong = Prong::MAX;
// END GENERATED BODY unit.rust.lib.constants

// unit_id: unit.rust.lib.modules
// description: 声明所有内部模块，使各模块之间可相互引用，并构成完整的 crate 结构。
// requirements_refs: requirements://HFSM2/files/include_hfsm2_machine_hpp, requirements://HFSM2/files/development_hfsm2_machine_dev_hpp
// BEGIN GENERATED BODY unit.rust.lib.modules
pub mod config;
pub mod machine;
pub mod state;
pub mod logging;
pub mod random;
pub mod containers;
pub mod type_utils;
pub mod registry;
pub mod plan;
pub mod core;
pub mod regions;
pub mod utility;
pub mod structure_report;
pub mod serialization;
pub mod transition;
// END GENERATED BODY unit.rust.lib.modules

// unit_id: unit.rust.lib.exports
// description: 重新导出公共 API 类型，包括 Machine 结构体、State trait、Logger trait 和 Rng trait，为用户提供 crate 入口。
// BEGIN GENERATED BODY unit.rust.lib.exports
pub use machine::Machine;
pub use state::State;
pub use logging::Logger;
pub use random::Rng;
// END GENERATED BODY unit.rust.lib.exports
