// bitsery - 扩展模块
pub mod value_range;
pub mod compact_value;
pub mod growable;
pub mod entropy;
pub mod inheritance;

// 重新导出常用类型
pub use value_range::ValueRange;
pub use compact_value::CompactValue;
pub use growable::Growable;
pub use entropy::Entropy;
pub use inheritance::{BaseClass, VirtualBaseClass, InheritanceContext};
