use crate::adapter::{OutputAdapter, InputAdapter, ReaderError};

/// Extension trait for custom serialization hooks.
/// Implementations should specify their overload capabilities and provide
/// `serialize` / `deserialize` methods for the exact type `T`.
pub trait Extension<T> {
    const SUPPORT_VALUE_OVERLOAD: bool = false;
    const SUPPORT_OBJECT_OVERLOAD: bool = false;
    const SUPPORT_LAMBDA_OVERLOAD: bool = false;

    fn support_value_overload(&self) -> bool { Self::SUPPORT_VALUE_OVERLOAD }
    fn support_object_overload(&self) -> bool { Self::SUPPORT_OBJECT_OVERLOAD }
    fn support_lambda_overload(&self) -> bool { Self::SUPPORT_LAMBDA_OVERLOAD }

    fn serialize<A: OutputAdapter, C, F>(
        &self,
        ser: &mut crate::serializer::Serializer<A, C>,
        value: &T,
        f: F,
    ) -> Result<(), ReaderError>;

    fn deserialize<A: InputAdapter, C, F>(
        &self,
        des: &mut crate::deserializer::Deserializer<A, C>,
        value: &mut T,
        f: F,
    ) -> Result<(), ReaderError>;
}
