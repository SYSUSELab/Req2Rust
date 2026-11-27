pub mod config;
pub mod adapter;
pub mod serializer;
pub mod deserializer;
pub mod traits;
pub mod brief_syntax;
pub mod fundamental;
pub mod details;
pub mod container;
pub mod string;
pub mod ext;
pub mod extension;
// Temporarily disable ext module to isolate bool/type_safety compilation; ext subagents will re-enable.
pub mod macros;


pub use adapter::{InputAdapter, OutputAdapter, ReaderError};
pub use serializer::Serializer;
pub use deserializer::Deserializer;
pub use traits::{ContainerTraits, TextTraits, Serialize, Deserialize, Access, ContextAccess, OptionalContext, SizeWrite, SizeRead, DefaultSizeType, VarSize, Fundamental, EnumFundamental, PrivateSerialize, PrivateSerializeToken};
pub use bitsery_derive::EnumSerde;
pub use brief_syntax::{as_text, as_container, max_size, assert_fundamental_type_sizes};
pub use string::{WString, WideString, WideString32};

#[cfg(test)]
mod tests;
