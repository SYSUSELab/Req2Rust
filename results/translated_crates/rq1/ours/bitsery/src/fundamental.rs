#![allow(dead_code, unused_imports)]

use crate::adapter::{OutputAdapter, InputAdapter, ReaderError};
use crate::config::{EndiannessType, should_swap};
use crate::traits::Fundamental;

/// Safe trait for types that can be converted to/from bytes.
/// Blanket implemented for all `Fundamental` types.
pub trait SafeTransmute: Sized {
    /// Copy the byte representation of `self` into `out`.
    /// `out.len()` must equal `size_of::<Self>()`, otherwise this may panic.
    fn as_bytes(&self, out: &mut [u8]);
    /// Construct a value from its byte representation.
    /// `input.len()` must equal `size_of::<Self>()`.
    fn from_bytes(input: &[u8]) -> Self;
}

impl<T: Fundamental> SafeTransmute for T {
    fn as_bytes(&self, out: &mut [u8]) {
        assert_eq!(out.len(), std::mem::size_of::<T>());
        unsafe {
            std::ptr::copy_nonoverlapping(
                self as *const T as *const u8,
                out.as_mut_ptr(),
                std::mem::size_of::<T>(),
            );
        }
    }
    fn from_bytes(input: &[u8]) -> Self {
        assert_eq!(input.len(), std::mem::size_of::<T>());
        let mut value = std::mem::MaybeUninit::<T>::uninit();
        unsafe {
            std::ptr::copy_nonoverlapping(
                input.as_ptr(),
                value.as_mut_ptr() as *mut u8,
                std::mem::size_of::<T>(),
            );
            value.assume_init()
        }
    }
}

/// Write a value as `VSIZE` bytes to the adapter.
/// Panics if `VSIZE` != size_of::<T>().
pub fn write_value<const VSIZE: usize, T: SafeTransmute, A: OutputAdapter>(
    adapter: &mut A,
    value: T,
    endianness: EndiannessType,
) {
    assert_eq!(std::mem::size_of::<T>(), VSIZE, "value size mismatch");
    let mut bits = [0u8; VSIZE];
    value.as_bytes(&mut bits[..]);
    if should_swap(endianness, VSIZE) {
        let mut swapped = bits;
        swapped.reverse();
        adapter.write_bytes(&swapped);
    } else {
        adapter.write_bytes(&bits);
    }
}

/// Read `VSIZE` bytes from the adapter and return the value.
/// Returns Err on adapter error.
pub fn read_value<const VSIZE: usize, T: SafeTransmute, A: InputAdapter>(
    adapter: &mut A,
    endianness: EndiannessType,
) -> Result<T, ReaderError> {
    assert_eq!(std::mem::size_of::<T>(), VSIZE, "value size mismatch");
    let mut buf = [0u8; VSIZE];
    adapter.read_bytes(&mut buf)?;
    if should_swap(endianness, VSIZE) {
        buf.reverse();
    }
    Ok(T::from_bytes(&buf[..]))
}
