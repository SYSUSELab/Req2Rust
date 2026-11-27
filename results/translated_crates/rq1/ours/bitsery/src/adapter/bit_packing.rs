#![allow(dead_code, unused_imports)]

use crate::adapter::{InputAdapter, OutputAdapter, ReaderError};

// Bit-packing wrappers
pub struct OutputAdapterBitPackingWrapper<A: OutputAdapter> {
    inner: A,
    scratch: u64,
    bits_left: u8,
}

impl<A: OutputAdapter> OutputAdapterBitPackingWrapper<A> {
    pub fn new(inner: A) -> Self {
        Self { inner, scratch: 0, bits_left: 0 }
    }

    fn align(&mut self) {
        if self.bits_left > 0 {
            let mask = (1u64 << self.bits_left) - 1;
            let pad_byte = (self.scratch & mask) as u8;
            self.inner.write_bytes(&[pad_byte]);
            self.bits_left = 0;
            self.scratch = 0;
        }
    }
}

impl<A: OutputAdapter> OutputAdapter for OutputAdapterBitPackingWrapper<A> {
    fn write_bits(&mut self, mut value: u64, mut bits: u8) {
        while bits > 0 {
            let available = 64 - self.bits_left;
            let take = bits.min(available);
            let mask = if take == 64 { u64::MAX } else { (1u64 << take) - 1 };
            self.scratch |= (value & mask) << self.bits_left;
            self.bits_left += take;
            while self.bits_left >= 8 {
                let byte = (self.scratch & 0xFF) as u8;
                self.inner.write_bytes(&[byte]);
                self.scratch >>= 8;
                self.bits_left -= 8;
            }
            value >>= take;
            bits -= take;
        }
    }

    fn write_bytes(&mut self, data: &[u8]) {
        if self.bits_left > 0 {
            for &byte in data {
                self.write_bits(byte as u64, 8);
            }
        } else {
            self.inner.write_bytes(data);
        }
    }

    fn write_buffer(&mut self, buf: &[u8]) {
        self.write_bytes(buf);
    }

    fn flush(&mut self) {
        self.align();
        self.inner.flush();
    }

    fn current_write_pos(&self) -> usize {
        self.inner.current_write_pos()
    }

    fn written_bytes_count(&self) -> usize {
        self.inner.written_bytes_count()
    }

    fn set_write_pos(&mut self, pos: usize) {
        self.inner.set_write_pos(pos);
    }
}

impl<A: OutputAdapter> Drop for OutputAdapterBitPackingWrapper<A> {
    fn drop(&mut self) {
        self.align();
    }
}

pub struct InputAdapterBitPackingWrapper<A: InputAdapter> {
    inner: A,
    scratch: u64,
    bits_left: u8,
}

impl<A: InputAdapter> InputAdapterBitPackingWrapper<A> {
    pub fn new(inner: A) -> Self {
        Self { inner, scratch: 0, bits_left: 0 }
    }
}

impl<A: InputAdapter> InputAdapter for InputAdapterBitPackingWrapper<A> {
    fn read_bytes(&mut self, data: &mut [u8]) -> Result<(), ReaderError> {
        if self.bits_left > 0 {
            for byte in data.iter_mut() {
                let val = self.read_bits(8)?;
                *byte = (val & 0xFF) as u8;
            }
            Ok(())
        } else {
            self.inner.read_bytes(data)
        }
    }

    fn read_bits(&mut self, bits: u8) -> Result<u64, ReaderError> {
        while self.bits_left < bits {
            let mut byte = 0u8;
            self.inner.read_bytes(std::slice::from_mut(&mut byte))?;
            self.scratch |= (byte as u64) << self.bits_left;
            self.bits_left += 8;
        }
        let mask = if bits == 64 { u64::MAX } else { (1u64 << bits) - 1 };
        let result = self.scratch & mask;
        self.scratch >>= bits;
        self.bits_left -= bits;
        Ok(result)
    }

    fn error(&self) -> ReaderError {
        self.inner.error()
    }

    fn set_error(&mut self, error: ReaderError) {
        self.inner.set_error(error);
    }

    fn is_completed_successfully(&self) -> bool {
        self.inner.is_completed_successfully() && self.bits_left == 0
    }

    fn current_read_pos(&self) -> usize {
        self.inner.current_read_pos()
    }

    fn current_read_end_pos(&self) -> usize {
        self.inner.current_read_end_pos()
    }

    fn set_read_end_pos(&mut self, pos: usize) {
        self.inner.set_read_end_pos(pos);
    }

    fn set_read_pos(&mut self, pos: usize) {
        self.inner.set_read_pos(pos);
    }
}

impl<A: InputAdapter> Drop for InputAdapterBitPackingWrapper<A> {
    fn drop(&mut self) {
        self.bits_left = 0;
        self.scratch = 0;
    }
}

pub fn enable_bit_packing_output<A: OutputAdapter, F: FnOnce(&mut OutputAdapterBitPackingWrapper<&mut A>)>(adapter: &mut A, f: F) {
    let mut wrapper = OutputAdapterBitPackingWrapper::new(adapter);
    f(&mut wrapper);
}

pub fn enable_bit_packing_input<A: InputAdapter, F: FnOnce(&mut InputAdapterBitPackingWrapper<&mut A>)>(adapter: &mut A, f: F) {
    let mut wrapper = InputAdapterBitPackingWrapper::new(adapter);
    f(&mut wrapper);
}
