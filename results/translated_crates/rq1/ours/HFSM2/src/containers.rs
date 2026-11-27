pub use crate::*;

// 实现固定容量位集合（BitFlatSet, BitSliceSet）、动态/静态数组和正向迭代器，保证内存安全。

use crate::Short;
use crate::Long;
use crate::hfsm2_assert;


// unit_id: unit.rust.containers.bitflat_set
// description: 固定容量位集合容器，内部字节数组 storage: [u8; N] 存储比特，N 为字节数（总比特容量 8*N）。提供基于 Short 索引的 get、set、clear 操作，所有方法均包含边界检查，越界触发 panic。clear_all 方法将所有位清零。
// requirements_refs: requirements://HFSM2/files/development_hfsm2_detail_containers_bit_flat_set_hpp
// BEGIN GENERATED BODY unit.rust.containers.bitflat_set
pub struct BitFlatSet<const N: usize> {
    storage: [u8; N],
}

impl<const N: usize> Clone for BitFlatSet<N> {
    fn clone(&self) -> Self {
        Self { storage: self.storage }
    }
}

impl<const N: usize> BitFlatSet<N> {
    pub fn new() -> Self {
        Self {
            storage: [0; N],
        }
    }

    pub fn get(&self, index: crate::Short) -> bool {
        let idx = index as usize;
        hfsm2_assert!(idx < N * 8);
        let byte_idx = idx / 8;
        let bit_mask = 1u8 << (idx % 8) as u32;
        (self.storage[byte_idx] & bit_mask) != 0
    }

    pub fn set(&mut self, index: crate::Short) {
        let idx = index as usize;
        hfsm2_assert!(idx < N * 8);
        let byte_idx = idx / 8;
        let bit_mask = 1u8 << (idx % 8) as u32;
        self.storage[byte_idx] |= bit_mask;
    }

    pub fn clear(&mut self, index: crate::Short) {
        let idx = index as usize;
        hfsm2_assert!(idx < N * 8);
        let byte_idx = idx / 8;
        let bit_mask = 1u8 << (idx % 8) as u32;
        self.storage[byte_idx] &= !bit_mask;
    }

    pub fn clear_all(&mut self) {
        self.storage = [0; N];
    }
}

impl<const N: usize> Default for BitFlatSet<N> {
    fn default() -> Self {
        Self::new()
    }
}
// END GENERATED BODY unit.rust.containers.bitflat_set

// unit_id: unit.rust.containers.bitslice_set
// description: 固定容量位集合，与 BitFlatSet 类似但额外支持创建比特切片视图 Bits 和 CBits。提供单个位 get/set/clear 及全部清除，视图创建时检查偏移和宽度有效，失败返回 None。
// calls: unit.rust.containers.bits, unit.rust.containers.cbits
// requirements_refs: requirements://HFSM2/files/development_hfsm2_detail_containers_bit_slice_set_hpp
// BEGIN GENERATED BODY unit.rust.containers.bitslice_set
pub struct BitSliceSet<const N: usize> {
    storage: [u8; N],
}

impl<const N: usize> Clone for BitSliceSet<N> {
    fn clone(&self) -> Self {
        Self { storage: self.storage }
    }
}

impl<const N: usize> BitSliceSet<N> {
    const TOTAL_BITS: usize = N * 8;

    pub fn get(&self, index: crate::Short) -> bool {
        let index = index as usize;
        hfsm2_assert!(index < Self::TOTAL_BITS);
        let byte = index / 8;
        let bit = index % 8;
        let mask = 1u8 << bit;
        (self.storage[byte] & mask) != 0
    }

    pub fn set(&mut self, index: crate::Short) {
        let index = index as usize;
        hfsm2_assert!(index < Self::TOTAL_BITS);
        let byte = index / 8;
        let bit = index % 8;
        let mask = 1u8 << bit;
        self.storage[byte] |= mask;
    }

    pub fn clear(&mut self, index: crate::Short) {
        let index = index as usize;
        hfsm2_assert!(index < Self::TOTAL_BITS);
        let byte = index / 8;
        let bit = index % 8;
        let mask = 1u8 << bit;
        self.storage[byte] &= !mask;
    }

    pub fn bits(&mut self, byte_offset: crate::Long, width: crate::Short) -> Option<Bits<'_>> {
        let byte_offset = byte_offset as usize;
        let width = width as usize;
        let bit_start = byte_offset * 8;
        if width > 0 && bit_start + width <= Self::TOTAL_BITS {
            Some(Bits {
                storage: &mut self.storage,
                byte_offset,
                bit_offset: 0,
                width,
            })
        } else {
            None
        }
    }

    pub fn cbits(&self, byte_offset: crate::Long, width: crate::Short) -> Option<CBits<'_>> {
        let byte_offset = byte_offset as usize;
        let width = width as usize;
        let bit_start = byte_offset * 8;
        if width > 0 && bit_start + width <= Self::TOTAL_BITS {
            Some(CBits {
                storage: &self.storage,
                byte_offset,
                bit_offset: 0,
                width,
            })
        } else {
            None
        }
    }

    pub fn clear_all(&mut self) {
        self.storage = [0; N];
    }
}
impl<const N: usize> BitSliceSet<N> {
    pub fn new() -> Self {
        Self {
            storage: [0; N],
        }
    }
}

impl<const N: usize> Default for BitSliceSet<N> {
    fn default() -> Self {
        Self::new()
    }
}

// END GENERATED BODY unit.rust.containers.bitslice_set

// unit_id: unit.rust.containers.bits
// description: 可变比特切片视图，提供对底层字节数组一个子范围的 get、set、clear 操作。构造时由 BitSliceSet 保证偏移宽度有效，内部方法仅检查相对于视图宽度的索引边界，越界 panic。
// BEGIN GENERATED BODY unit.rust.containers.bits
pub struct Bits<'a> {
    pub(crate) storage: &'a mut [u8],
    pub(crate) byte_offset: usize,
    pub(crate) bit_offset: usize,
    pub(crate) width: usize,
}

impl<'a> Bits<'a> {
    pub fn get(&self, index: crate::Short) -> bool {
        let idx = index as usize;
        hfsm2_assert!(idx < self.width);
        let total_bits = self.byte_offset * 8 + self.bit_offset + idx;
        let byte_idx = total_bits / 8;
        let bit_mask = 1u8 << (total_bits % 8);
        (self.storage[byte_idx] & bit_mask) != 0
    }

    pub fn set(&mut self, index: crate::Short) {
        let idx = index as usize;
        hfsm2_assert!(idx < self.width);
        let total_bits = self.byte_offset * 8 + self.bit_offset + idx;
        let byte_idx = total_bits / 8;
        let bit_mask = 1u8 << (total_bits % 8);
        self.storage[byte_idx] |= bit_mask;
    }

    pub fn clear(&mut self, index: crate::Short) {
        let idx = index as usize;
        hfsm2_assert!(idx < self.width);
        let total_bits = self.byte_offset * 8 + self.bit_offset + idx;
        let byte_idx = total_bits / 8;
        let bit_mask = 1u8 << (total_bits % 8);
        self.storage[byte_idx] &= !bit_mask;
    }

    pub fn clear_all(&mut self) {
        if self.width == 0 {
            return;
        }
        let start_bit = self.byte_offset * 8 + self.bit_offset;
        let end_bit = start_bit + self.width;
        let start_byte = start_bit / 8;
        let end_byte_inclusive = (end_bit - 1) / 8;

        if start_byte == end_byte_inclusive {
            // All bits within a single byte
            let clear_range_mask = if end_bit % 8 == 0 {
                // Clear from start_bit%8 to 7
                !((1u8 << (start_bit % 8)) - 1)
            } else {
                // Clear from start_bit%8 to end_bit%8 - 1
                let num_bits = end_bit % 8 - start_bit % 8;
                ((1u8 << num_bits) - 1) << (start_bit % 8)
            };
            self.storage[start_byte] &= !clear_range_mask;
        } else {
            // Handle first byte
            if start_bit % 8 != 0 {
                let keep_mask = (1u8 << (start_bit % 8)) - 1;
                self.storage[start_byte] &= keep_mask;
            } else {
                self.storage[start_byte] = 0;
            }

            // Handle middle bytes
            for byte_idx in (start_byte + 1)..end_byte_inclusive {
                self.storage[byte_idx] = 0;
            }

            // Handle last byte
            if end_bit % 8 != 0 {
                let clear_mask = (1u8 << (end_bit % 8)) - 1;
                self.storage[end_byte_inclusive] &= !clear_mask;
            } else {
                self.storage[end_byte_inclusive] = 0;
            }
        }
    }
}
// END GENERATED BODY unit.rust.containers.bits

// unit_id: unit.rust.containers.cbits
// description: 不可变比特切片视图，仅提供 get 操作，内部持有底层字节数组的不可变引用。
// BEGIN GENERATED BODY unit.rust.containers.cbits
pub struct CBits<'a> {
    storage: &'a [u8],
    byte_offset: usize,
    bit_offset: usize,
    width: usize,
}

impl<'a> CBits<'a> {
    pub fn get(&self, index: crate::Short) -> bool {
        let idx = index as usize;
        hfsm2_assert!(idx < self.width);
        let abs_bit = self.byte_offset * 8 + self.bit_offset + idx;
        let byte_index = abs_bit / 8;
        let bit_index = abs_bit % 8;
        let byte = self.storage[byte_index];
        (byte & (1u8 << bit_index)) != 0
    }
}
// END GENERATED BODY unit.rust.containers.cbits

// unit_id: unit.rust.containers.dynamic_array
// description: 固定容量动态数组，内部使用 Vec<T> 存储，容量上限 N。提供 emplace、get、get_mut 等安全访问，remove_stable 保持顺序删除，迭代返回正向迭代器。
// calls: unit.rust.containers.iterator
// requirements_refs: requirements://HFSM2/files/development_hfsm2_detail_containers_dynamic_array_hpp
// BEGIN GENERATED BODY unit.rust.containers.dynamic_array
pub struct DynamicArray<T, const N: usize> {
    storage: Vec<T>,
}

impl<T, const N: usize> DynamicArray<T, N> {
    pub fn new() -> Self {
        Self {
            storage: Vec::new(),
        }
    }

    pub fn emplace(&mut self, value: T) {
        hfsm2_assert!(self.storage.len() < N);
        self.storage.push(value);
    }

    pub fn get(&self, index: usize) -> Option<&T> {
        self.storage.get(index)
    }

    pub fn get_mut(&mut self, index: usize) -> Option<&mut T> {
        self.storage.get_mut(index)
    }

    pub fn len(&self) -> usize {
        self.storage.len()
    }

    pub fn is_empty(&self) -> bool {
        self.storage.is_empty()
    }

    pub fn count(&self) -> usize {
        self.storage.len()
    }

    pub fn clear(&mut self) {
        self.storage.clear();
    }

    pub fn remove_stable(&mut self, index: usize) -> Option<T> {
        if index < self.storage.len() {
            Some(self.storage.remove(index))
        } else {
            None
        }
    }

    pub fn iter(&self) -> crate::containers::Iterator<'_, T> {
        crate::containers::Iterator {
            slice: self.storage.as_slice(),
            cursor: 0,
        }
    }
}

impl<T, const N: usize> Default for DynamicArray<T, N> {
    fn default() -> Self {
        Self::new()
    }
}
// END GENERATED BODY unit.rust.containers.dynamic_array

// unit_id: unit.rust.containers.static_array
// description: 固定大小数组，包含 items: [T; N]。提供 fill 填充所有元素，clear 重置为 fill_value（通过 FillValue trait 实现，Short 类型返回 INVALID_SHORT），支持索引访问和正向迭代。
// calls: unit.rust.containers.iterator
// requirements_refs: requirements://HFSM2/files/development_hfsm2_detail_containers_static_array_hpp
// BEGIN GENERATED BODY unit.rust.containers.static_array
pub(crate) trait FillValue {
    fn fill_value() -> Self;
}

macro_rules! impl_fill_value_default {
    ($t:ty) => {
        impl FillValue for $t {
            fn fill_value() -> Self {
                <$t as Default>::default()
            }
        }
    };
}

impl_fill_value_default!(u8);
impl_fill_value_default!(u32);
impl_fill_value_default!(u64);
impl_fill_value_default!(usize);
impl_fill_value_default!(i8);
impl_fill_value_default!(i16);
impl_fill_value_default!(i32);
impl_fill_value_default!(i64);
impl_fill_value_default!(isize);

impl FillValue for crate::Short {
    fn fill_value() -> Self {
        crate::INVALID_SHORT
    }
}

pub struct StaticArray<T, const N: usize> {
    pub(crate) items: [T; N],
}

impl<T, const N: usize> StaticArray<T, N> {
    pub fn len(&self) -> usize {
        N
    }

    pub fn iter(&self) -> Iterator<'_, T> {
        Iterator {
            slice: &self.items[..],
            cursor: 0,
        }
    }
}

impl<T: Default + Copy, const N: usize> Default for StaticArray<T, N> {
    fn default() -> Self {
        Self {
            items: [T::default(); N],
        }
    }
}

impl<T: Clone, const N: usize> Clone for StaticArray<T, N> {
    fn clone(&self) -> Self {
        Self {
            items: self.items.clone(),
        }
    }
}

impl<T: FillValue + Clone, const N: usize> StaticArray<T, N> {
    pub fn fill(&mut self, value: T) {
        for item in self.items.iter_mut() {
            *item = value.clone();
        }
    }

    pub fn clear(&mut self) {
        self.fill(T::fill_value());
    }
}

impl<T: FillValue + PartialEq, const N: usize> StaticArray<T, N> {
    pub fn is_empty(&self) -> bool {
        let sentinel = T::fill_value();
        self.items.iter().all(|item| item == &sentinel)
    }
}

impl<T, const N: usize> std::ops::Index<usize> for StaticArray<T, N> {
    type Output = T;

    fn index(&self, index: usize) -> &T {
        hfsm2_assert!(index < N);
        &self.items[index]
    }
}

impl<T, const N: usize> std::ops::IndexMut<usize> for StaticArray<T, N> {
    fn index_mut(&mut self, index: usize) -> &mut T {
        hfsm2_assert!(index < N);
        &mut self.items[index]
    }
}
// END GENERATED BODY unit.rust.containers.static_array

// unit_id: unit.rust.containers.iterator
// description: 通用正向迭代器，持有底层切片的不可变引用和游标。实现标准库 Iterator trait，返回 Option<&T>。支持 DynamicArray 和 StaticArray 的迭代。
// requirements_refs: requirements://HFSM2/files/development_hfsm2_detail_containers_iterator_hpp
// BEGIN GENERATED BODY unit.rust.containers.iterator
pub struct Iterator<'a, T> {
    slice: &'a [T],
    cursor: usize,
}

impl<'a, T> std::iter::Iterator for Iterator<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<Self::Item> {
        if self.cursor < self.slice.len() {
            let item = &self.slice[self.cursor];
            self.cursor += 1;
            Some(item)
        } else {
            None
        }
    }
}
// END GENERATED BODY unit.rust.containers.iterator

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bitslice_set_initial_all_unset() {
        let bs = BitSliceSet::<2>::new();
        for i in 0..16 {
            assert!(!bs.get(i));
        }
    }

    #[test]
    fn bitslice_set_set_get_clear() {
        let mut bs = BitSliceSet::<2>::new();
        bs.set(0);
        assert!(bs.get(0));
        assert!(!bs.get(1));
        bs.clear(0);
        assert!(!bs.get(0));
        bs.set(15);
        assert!(bs.get(15));
    }

    #[test]
    #[cfg_attr(all(debug_assertions, feature = "assert"), should_panic(expected = "assertion failed: index < Self::TOTAL_BITS"))]
    #[cfg_attr(not(all(debug_assertions, feature = "assert")), ignore = "only panics with assert feature")]
    fn bitslice_set_out_of_range_panics() {
        let bs = BitSliceSet::<2>::new();
        let _ = bs.get(16);
    }

    #[test]
    fn bitslice_set_clear_all() {
        let mut bs = BitSliceSet::<2>::new();
        bs.set(0);
        bs.set(5);
        bs.clear_all();
        for i in 0..16 {
            assert!(!bs.get(i));
        }
    }

    #[test]
    fn bitslice_set_bits_view() {
        let mut bs = BitSliceSet::<2>::new();
        {
            let mut bits = bs.bits(0, 8).unwrap();
            bits.set(0);
            bits.set(3);
            assert!(bits.get(0));
            assert!(bits.get(3));
            assert!(!bits.get(7));
        }
        assert!(bs.get(0));
        assert!(bs.get(3));
        assert!(!bs.get(7));
    }

    #[test]
    fn bitslice_set_cbits_view() {
        let mut bs = BitSliceSet::<2>::new();
        bs.set(0);
        bs.set(7);
        let cbits = bs.cbits(0, 8).unwrap();
        assert!(cbits.get(0));
        assert!(cbits.get(7));
        assert!(!cbits.get(3));
    }

    #[test]
    fn dynamic_array_emplace_and_access() {
        let mut arr = DynamicArray::<i32, 3>::new();
        arr.emplace(10);
        arr.emplace(20);
        assert_eq!(arr.len(), 2);
        assert_eq!(*arr.get(0).unwrap(), 10);
        assert_eq!(*arr.get(1).unwrap(), 20);
        *arr.get_mut(0).unwrap() = 30;
        assert_eq!(*arr.get(0).unwrap(), 30);
    }

    #[test]
    #[cfg_attr(all(debug_assertions, feature = "assert"), should_panic(expected = "assertion failed: self.storage.len() < N"))]
    #[cfg_attr(not(all(debug_assertions, feature = "assert")), ignore = "only panics with assert feature")]
    fn dynamic_array_capacity_overflow_panics() {
        let mut arr = DynamicArray::<i32, 1>::new();
        arr.emplace(1);
        arr.emplace(2); // should panic
    }
}
