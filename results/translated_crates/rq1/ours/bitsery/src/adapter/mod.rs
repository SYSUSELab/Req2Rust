#![allow(dead_code, unused_imports)]

use crate::adapter::{OutputAdapter as _, InputAdapter as _};

/// Global deserialization error enum for input adapters and library error reporting.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReaderError {
    NoError,
    ReadingError,
    DataOverflow,
    InvalidData,
    InvalidPointer,
}

impl Default for ReaderError {
    fn default() -> Self { ReaderError::NoError }
}

pub trait InputAdapter {
    fn read_bytes(&mut self, data: &mut [u8]) -> Result<(), ReaderError>;
    fn error(&self) -> ReaderError;
    fn current_read_pos(&self) -> usize;
    fn current_read_end_pos(&self) -> usize;

    fn read_buffer(&mut self, buf: &mut [u8]) -> Result<(), ReaderError> {
        self.read_bytes(buf)
    }
    fn is_completed_successfully(&self) -> bool {
        self.error() == ReaderError::NoError && self.current_read_pos() == self.current_read_end_pos()
    }
    fn read_bits(&mut self, _bits: u8) -> Result<u64, ReaderError> {
        Err(ReaderError::InvalidData)
    }
    fn set_error(&mut self, _error: ReaderError) {}
    fn set_read_end_pos(&mut self, _pos: usize) {}
    fn set_read_pos(&mut self, _pos: usize) {}
    fn align(&mut self) {}
}

impl<T: InputAdapter> InputAdapter for &mut T {
    fn read_bytes(&mut self, data: &mut [u8]) -> Result<(), ReaderError> {
        (**self).read_bytes(data)
    }
    fn error(&self) -> ReaderError {
        (**self).error()
    }
    fn current_read_pos(&self) -> usize {
        (**self).current_read_pos()
    }
    fn current_read_end_pos(&self) -> usize {
        (**self).current_read_end_pos()
    }
    fn read_buffer(&mut self, buf: &mut [u8]) -> Result<(), ReaderError> {
        (**self).read_buffer(buf)
    }
    fn is_completed_successfully(&self) -> bool {
        (**self).is_completed_successfully()
    }
    fn read_bits(&mut self, bits: u8) -> Result<u64, ReaderError> {
        (**self).read_bits(bits)
    }
    fn set_error(&mut self, error: ReaderError) {
        (**self).set_error(error)
    }
    fn set_read_end_pos(&mut self, pos: usize) {
        (**self).set_read_end_pos(pos)
    }
    fn set_read_pos(&mut self, pos: usize) {
        (**self).set_read_pos(pos)
    }
}

pub trait OutputAdapter {
    fn write_bytes(&mut self, data: &[u8]);
    fn current_write_pos(&self) -> usize;
    fn written_bytes_count(&self) -> usize;
    fn write_buffer(&mut self, buf: &[u8]) { self.write_bytes(buf); }
    fn flush(&mut self) {}
    fn write_bits(&mut self, _value: u64, _bits: u8) {
        panic!("write_bits not implemented");
    }
    fn set_write_pos(&mut self, _pos: usize) {}
    fn align(&mut self) {}
}

impl<T: OutputAdapter> OutputAdapter for &mut T {
    fn write_bytes(&mut self, data: &[u8]) {
        (**self).write_bytes(data);
    }
    fn current_write_pos(&self) -> usize {
        (**self).current_write_pos()
    }
    fn written_bytes_count(&self) -> usize {
        (**self).written_bytes_count()
    }
    fn write_buffer(&mut self, buf: &[u8]) {
        (**self).write_buffer(buf);
    }
    fn flush(&mut self) {
        (**self).flush();
    }
    fn write_bits(&mut self, value: u64, bits: u8) {
        (**self).write_bits(value, bits);
    }
    fn set_write_pos(&mut self, pos: usize) {
        (**self).set_write_pos(pos);
    }
    fn align(&mut self) {
        (**self).align();
    }
}

pub mod buffer;
pub mod stream;
pub mod measure;
pub mod bit_packing;

pub use buffer::{InputBufferAdapter, OutputBufferAdapter, FixedBufferOutputAdapter};
pub use stream::{InputStreamAdapter, OutputStreamAdapter, BufferedOutputStreamAdapter};
pub use measure::MeasureSizeAdapter;
