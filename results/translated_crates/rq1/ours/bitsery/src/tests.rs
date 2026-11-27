#[cfg(test)]
mod tests {
    use std::collections::{VecDeque, BTreeMap};
    use crate::adapter::{OutputAdapter, InputAdapter, ReaderError};
    use crate::serializer::Serializer;
    use crate::deserializer::Deserializer;

    // Simple in-memory adapter for testing
    #[derive(Default)]
    struct TestBuffer {
        data: Vec<u8>,
        pos: usize,
    }

    impl TestBuffer {
        fn new() -> Self { Self { data: Vec::new(), pos: 0 } }
        fn bytes(&self) -> &[u8] { &self.data }
    }

    impl OutputAdapter for TestBuffer {
        fn write_bytes(&mut self, data: &[u8]) {
            self.data.extend_from_slice(data);
        }
        fn current_write_pos(&self) -> usize { self.data.len() }
        fn written_bytes_count(&self) -> usize { self.data.len() }
    }

    impl InputAdapter for TestBuffer {
        fn read_bytes(&mut self, data: &mut [u8]) -> Result<(), ReaderError> {
            if self.pos + data.len() > self.data.len() {
                return Err(ReaderError::ReadingError);
            }
            data.copy_from_slice(&self.data[self.pos..self.pos + data.len()]);
            self.pos += data.len();
            Ok(())
        }
        fn error(&self) -> ReaderError { ReaderError::NoError }
        fn current_read_pos(&self) -> usize { self.pos }
        fn current_read_end_pos(&self) -> usize { self.data.len() }
    }

    #[test]
    fn serialize_vec_u8() {
        let v = vec![1u8, 2, 3];
        let mut buf = TestBuffer::new();
        {
            let mut ser = Serializer::new(&mut buf, ());
            ser.container(&v, None);
        }
        // Varint for size 3 is 0x03, then elements
        assert_eq!(buf.bytes(), &[0x03, 1, 2, 3]);
    }

    #[test]
    fn deserialize_vec_u8() {
        let data = vec![0x03u8, 10, 20, 30];
        let mut buf = TestBuffer { data, pos: 0 };
        let mut v: Vec<u8> = Vec::new();
        {
            let mut des = Deserializer::new(&mut buf, ());
            des.container(&mut v, None).unwrap();
        }
        assert_eq!(v, vec![10u8, 20, 30]);
    }

    #[test]
    fn empty_vec_serialize() {
        let v: Vec<u8> = vec![];
        let mut buf = TestBuffer::new();
        {
            let mut ser = Serializer::new(&mut buf, ());
            ser.container(&v, None);
        }
        // Size 0 as varint is 0x00
        assert_eq!(buf.bytes(), &[0x00]);
    }

    #[test]
    fn empty_vec_deserialize() {
        let data = vec![0x00u8];
        let mut buf = TestBuffer { data, pos: 0 };
        let mut v: Vec<u8> = vec![1,2,3]; // non-empty to check clear
        {
            let mut des = Deserializer::new(&mut buf, ());
            des.container(&mut v, None).unwrap();
        }
        assert!(v.is_empty());
    }

    #[test]
    fn serialize_fixed_array_i32() {
        let arr: [i32; 3] = [1, 2, 3];
        let mut buf = TestBuffer::new();
        {
            let mut ser = Serializer::new(&mut buf, ());
            ser.container(&arr, None);
        }
        // No size header; 3 * 4 bytes = 12 bytes
        let expected: Vec<u8> = {
            let mut v = Vec::new();
            for &val in &arr {
                v.extend_from_slice(&val.to_le_bytes());
            }
            v
        };
        assert_eq!(buf.bytes(), expected.as_slice());
        assert_eq!(buf.bytes().len(), 12);
    }

    #[test]
    fn serialize_string_hello() {
        let s = String::from("hello");
        let mut buf = TestBuffer::new();
        {
            let mut ser = Serializer::new(&mut buf, ());
            ser.text(&s, None);
        }
        // Varint for length 5 (0x05), then 'h','e','l','l','o'
        assert_eq!(buf.bytes(), &[0x05, b'h', b'e', b'l', b'l', b'o']);
    }

    #[test]
    fn deserialize_string_hello() {
        let data = vec![0x05u8, b'h', b'e', b'l', b'l', b'o'];
        let mut buf = TestBuffer { data, pos: 0 };
        let mut s = String::new();
        {
            let mut des = Deserializer::new(&mut buf, ());
            des.text(&mut s, None).unwrap();
        }
        assert_eq!(s, "hello");
    }

    #[test]
    fn max_size_violation_vec() {
        let data = vec![0x05u8, 1, 2, 3, 4, 5]; // size 5, but max_size 3
        let mut buf = TestBuffer { data, pos: 0 };
        let mut v: Vec<u8> = Vec::new();
        let res = {
            let mut des = Deserializer::new(&mut buf, ());
            des.container(&mut v, Some(3))
        };
        assert_eq!(res, Err(ReaderError::InvalidData));
        assert!(v.is_empty());
    }

    #[test]
    fn max_size_violation_string() {
        let data = vec![0x06u8, b'w', b'o', b'r', b'l', b'd', b's']; // length 6, max 4
        let mut buf = TestBuffer { data, pos: 0 };
        let mut s = String::from("initial"); // non-empty string, will be cleared on error
        let res = {
            let mut des = Deserializer::new(&mut buf, ());
            des.text(&mut s, Some(4))
        };
        assert_eq!(res, Err(ReaderError::InvalidData));
        assert!(s.is_empty());
    }

    #[test]
    fn vecdeque_roundtrip() {
        let vd = VecDeque::from([7u8, 8, 9]);
        let mut buf = TestBuffer::new();
        {
            let mut ser = Serializer::new(&mut buf, ());
            ser.container(&vd, None);
        }
        let mut buf2 = TestBuffer { data: buf.bytes().to_vec(), pos: 0 };
        let mut vd2: VecDeque<u8> = VecDeque::new();
        {
            let mut des = Deserializer::new(&mut buf2, ());
            des.container(&mut vd2, None).unwrap();
        }
        let v: Vec<_> = vd2.iter().cloned().collect();
        assert_eq!(v, vec![7, 8, 9]);
    }

    #[test]
    fn btreemap_ordered_serialize() {
        let mut m = BTreeMap::new();
        m.insert("z".to_string(), 1u8);
        m.insert("a".to_string(), 2);
        m.insert("m".to_string(), 3);
        let mut buf = TestBuffer::new();
        {
            let mut ser = Serializer::new(&mut buf, ());
            ser.container(&m, None);
        }
        // The serialized stream contains the size (3 varint) then pairs sorted by key.
        // We won't check exact bytes because string serialization includes varint length,
        // but we can deserialize and verify order.
        let mut buf2 = TestBuffer { data: buf.bytes().to_vec(), pos: 0 };
        let mut m2: BTreeMap<String, u8> = BTreeMap::new();
        {
            let mut des = Deserializer::new(&mut buf2, ());
            des.container(&mut m2, None).unwrap();
        }
        let keys: Vec<_> = m2.keys().cloned().collect();
        assert_eq!(keys, vec!["a".to_string(), "m".to_string(), "z".to_string()]);
        assert_eq!(m2["a"], 2);
        assert_eq!(m2["m"], 3);
        assert_eq!(m2["z"], 1);
    }

    #[test]
    fn custom_size_type_u32() {
        // Use u32 as SizeType instead of varint; we need a container that uses u32.
        // Create a wrapper that overrides SizeType.
        // For simplicity, we test separate serialization functions?
        // Actually we can't easily change SizeType on existing types; we can call write_size directly.
        let mut buf = TestBuffer::new();
        let size: usize = 1024;
        <u32 as crate::traits::SizeWrite>::write_size(&mut buf, size);
        assert_eq!(buf.bytes(), &(1024u32).to_le_bytes());

        let mut buf2 = TestBuffer { data: buf.bytes().to_vec(), pos: 0 };
        let read_size = <u32 as crate::traits::SizeRead>::read_size(&mut buf2).unwrap();
        assert_eq!(read_size, 1024);
    }

    #[test]
    fn serialize_vec_string() {
        // Vec of strings
        let v = vec!["hello".to_string(), "world".to_string()];
        let mut buf = TestBuffer::new();
        {
            let mut ser = Serializer::new(&mut buf, ());
            ser.container(&v, None);
        }
        // Verify deserialization
        let mut buf2 = TestBuffer { data: buf.bytes().to_vec(), pos: 0 };
        let mut v2: Vec<String> = vec![];
        {
            let mut des = Deserializer::new(&mut buf2, ());
            des.container(&mut v2, None).unwrap();
        }
        assert_eq!(v2, vec!["hello".to_string(), "world".to_string()]);
    }

    #[test]
    fn test_optional_serialize_some() {
        use crate::ext::std_types::StdOptional;
        let opt = StdOptional::new();
        let value = Some(42u32);
        let mut buf = TestBuffer::new();
        {
            let mut ser = Serializer::new(&mut buf, ());
            opt.serialize(&mut ser, &value, |ser, val| {
                ser.value::<4, u32>(*val);
                Ok(())
            }).unwrap();
        }
        assert_eq!(buf.bytes(), &[0x01, 0x2A, 0x00, 0x00, 0x00]);
    }

    #[test]
    fn test_optional_serialize_none() {
        use crate::ext::std_types::StdOptional;
        let opt = StdOptional::new();
        let value: Option<u32> = None;
        let mut buf = TestBuffer::new();
        {
            let mut ser = Serializer::new(&mut buf, ());
            opt.serialize(&mut ser, &value, |_ser, _val| {
                Ok(())
            }).unwrap();
        }
        assert_eq!(buf.bytes(), &[0x00]);
    }

    #[test]
    fn test_optional_deserialize_some() {
        use crate::ext::std_types::StdOptional;
        let opt = StdOptional::new();
        let data = vec![0x01u8, 0x2A, 0x00, 0x00, 0x00];
        let mut buf = TestBuffer { data, pos: 0 };
        let mut obj: Option<u32> = None;
        {
            let mut des = Deserializer::new(&mut buf, ());
            opt.deserialize(&mut des, &mut obj, |des, val| {
                des.value::<4, u32>(val)?;
                Ok(())
            }).unwrap();
        }
        assert_eq!(obj, Some(42u32));
    }

    #[test]
    fn test_optional_deserialize_none() {
        use crate::ext::std_types::StdOptional;
        let opt = StdOptional::new();
        let data = vec![0x00u8];
        let mut buf = TestBuffer { data, pos: 0 };
        let mut obj: Option<u32> = Some(7);
        {
            let mut des = Deserializer::new(&mut buf, ());
            opt.deserialize(&mut des, &mut obj, |_des, _val| {
                Ok(())
            }).unwrap();
        }
        assert_eq!(obj, None);
    }

    #[test]
    fn bool_serialize_deserialize() {
        let mut buf = TestBuffer::new();
        {
            let mut ser = Serializer::new(&mut buf, ());
            ser.object(&true);
            ser.object(&false);
        }
        assert_eq!(buf.bytes(), &[1, 0]);

        let mut buf2 = TestBuffer { data: buf.bytes().to_vec(), pos: 0 };
        {
            let mut des = Deserializer::new(&mut buf2, ());
            let mut v1 = false;
            let mut v2 = true;
            des.object(&mut v1);
            des.object(&mut v2);
            assert!(v1);
            assert!(!v2);
        }
    }

    #[test]
    fn bool_deserialize_non_zero() {
        let data = vec![0x02u8];
        let mut buf = TestBuffer { data, pos: 0 };
        let mut b = false;
        {
            let mut des = Deserializer::new(&mut buf, ());
            des.object(&mut b);
        }
        assert!(b);
    }

    #[repr(u8)]
    #[derive(Copy, Clone, Debug, PartialEq, Eq, EnumSerde)]
    enum MyTestEnum {
        X = 1,
        Y = 2,
    }

    // crate::impl_enum_fundamental!(MyTestEnum, u8, 1); // replaced by derive macro

    #[test]
    fn enum_serialize_via_blanket() {
        let e = MyTestEnum::Y;
        let mut buf = TestBuffer::new();
        {
            let mut ser = Serializer::new(&mut buf, ());
            ser.object(&e);
        }
        assert_eq!(buf.bytes(), &[2]);
        let mut buf2 = TestBuffer { data: buf.bytes().to_vec(), pos: 0 };
        {
            let mut des = Deserializer::new(&mut buf2, ());
            let mut e2 = MyTestEnum::X;
            des.object(&mut e2);
            assert_eq!(e2, MyTestEnum::Y);
        }
    }
}
