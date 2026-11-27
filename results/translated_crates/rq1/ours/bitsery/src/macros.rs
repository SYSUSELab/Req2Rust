#[macro_export]
macro_rules! impl_serialize_for_enum {
    ($t:ty, $u:ty, $size:expr) => {
        impl crate::traits::Serialize for $t {
            fn serialize<A: crate::adapter::OutputAdapter, C>(&self, serializer: &mut crate::serializer::Serializer<A, C>) {
                let v = unsafe { std::mem::transmute_copy::<$t, $u>(self) };
                serializer.value::<$size, $u>(v);
            }
        }
        impl crate::traits::Deserialize for $t {
            fn deserialize<A: crate::adapter::InputAdapter, C>(&mut self, deserializer: &mut crate::deserializer::Deserializer<A, C>) {
                let mut v: $u = 0;
                deserializer.value::<$size, $u>(&mut v).expect("enum deserialize failed");
                *self = unsafe { std::mem::transmute_copy::<$u, $t>(&v) };
            }
        }
    };
}

#[macro_export]
macro_rules! impl_private_serialize {
    ($t:ty) => {
        impl crate::traits::PrivateSerialize for $t {
            fn serialize_private<A: crate::adapter::OutputAdapter, C>(&self, ser: &mut crate::serializer::Serializer<A, C>, _token: crate::traits::PrivateSerializeToken) {
                self.serialize(ser);
            }
            fn deserialize_private<A: crate::adapter::InputAdapter, C>(&mut self, des: &mut crate::deserializer::Deserializer<A, C>, _token: crate::traits::PrivateSerializeToken) {
                self.deserialize(des);
            }
        }
    };
}