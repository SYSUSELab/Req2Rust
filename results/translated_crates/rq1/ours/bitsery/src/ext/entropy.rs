pub use crate::*;

// 实现熵编码扩展，对常见值使用紧凑索引编码，可选字节对齐。


// unit_id: unit.rust.ext.entropy.entropy
// description: 定义熵编码扩展结构体，泛型 T，包含常见值切片 common_values 和布尔标志 align_before_data，控制 fallback 路径是否进行字节对齐。
// BEGIN GENERATED BODY unit.rust.ext.entropy.entropy
pub struct Entropy<'a, T> {
    pub common_values: &'a [T],
    pub align_before_data: bool,
}
// END GENERATED BODY unit.rust.ext.entropy.entropy

// unit_id: unit.rust.ext.entropy.impl_extension
// description: 承接 Stage-A 的 codec 和 align 角色。实现 Entropy 的序列化（写入紧凑索引或 fallback）和反序列化（读取索引并赋值或 fallback 读取），包括按需字节对齐逻辑。
// requirements_refs: requirements://bitsery/files/include_bitsery_ext_entropy_h
// BEGIN GENERATED BODY unit.rust.ext.entropy.impl_extension
impl<'a, T: PartialEq> crate::Extension for Entropy<'a, T>
where
    T: Clone,
{
    type Value = T;
    const VALUE_OVERLOAD: bool = true;
    const OBJECT_OVERLOAD: bool = false;
    const LAMBDA_OVERLOAD: bool = false;

    fn serialize<A: crate::adapter::OutputAdapter, C, F>(
        &self,
        serializer: &mut crate::Serializer<A, C>,
        value: &Self::Value,
        f: F,
    ) where
        F: FnOnce(&mut crate::Serializer<A, C>, &Self::Value),
    {
        let len = self.common_values.len();
        let bits = if len == 0 {
            1u32
        } else {
            (len as u32).ilog2() + 1
        };

        if let Some(idx) = self.common_values.iter().position(|cv| cv == value) {
            let index = idx as u32 + 1;
            serializer.adapter_mut().write_bits(index, bits as u8);
        } else {
            serializer.adapter_mut().write_bits(0u32, bits as u8);
            if self.align_before_data {
                serializer.adapter_mut().align();
            }
            f(serializer, value);
        }
    }

    fn deserialize<A: crate::adapter::InputAdapter, C, F>(
        &self,
        deserializer: &mut crate::Deserializer<A, C>,
        value: &mut Self::Value,
        f: F,
    ) where
        F: FnOnce(&mut crate::Deserializer<A, C>, &mut Self::Value),
    {
        let len = self.common_values.len();
        let bits = if len == 0 {
            1u32
        } else {
            (len as u32).ilog2() + 1
        };

        let index = deserializer.adapter_mut().read_bits(bits as u8);
        if index > 0 {
            let target_idx = (index - 1) as usize;
            *value = self.common_values[target_idx].clone();
        } else {
            if self.align_before_data {
                deserializer.adapter_mut().align();
            }
            f(deserializer, value);
        }
    }
}
// END GENERATED BODY unit.rust.ext.entropy.impl_extension
