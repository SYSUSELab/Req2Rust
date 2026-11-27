use crate::adapter::{InputAdapter, OutputAdapter, ReaderError};

pub struct InputBufferAdapter<'a> {
    buffer: &'a [u8],
    cursor: usize,
    end: usize,
    error: ReaderError,
    overflow_on_read_end_pos: bool,
}

impl<'a> InputBufferAdapter<'a> {
    pub fn new(buffer: &'a [u8]) -> Self {
        let len = buffer.len();
        Self {
            buffer,
            cursor: 0,
            end: len,
            error: ReaderError::NoError,
            overflow_on_read_end_pos: false,
        }
    }

    fn set_read_end_pos_inner(&mut self, pos: usize) {
        if self.error != ReaderError::NoError {
            self.error = ReaderError::DataOverflow;
            return;
        }
        let buffer_size = self.buffer.len();
        if buffer_size < pos {
            self.error = ReaderError::DataOverflow;
            return;
        }
        if pos == 0 {
            self.end = buffer_size;
            self.overflow_on_read_end_pos = true;
        } else {
            self.end = pos;
            self.overflow_on_read_end_pos = false;
        }
    }

    pub fn set_read_end_pos(&mut self, pos: usize) {
        self.set_read_end_pos_inner(pos);
    }

    pub fn set_read_pos(&mut self, pos: usize) {
        self.cursor = pos;
    }
}

impl<'a> InputAdapter for InputBufferAdapter<'a> {
    fn read_bytes(&mut self, data: &mut [u8]) -> Result<(), ReaderError> {
        if self.error != ReaderError::NoError {
            return Err(self.error);
        }
        let new_cursor = self.cursor + data.len();
        let buffer_len = self.buffer.len();
        if new_cursor > self.end || (self.overflow_on_read_end_pos && new_cursor > buffer_len) {
            data.fill(0);
            self.error = ReaderError::DataOverflow;
            self.end = 0;
            self.overflow_on_read_end_pos = false;
            return Err(ReaderError::DataOverflow);
        }
        data.copy_from_slice(&self.buffer[self.cursor..new_cursor]);
        self.cursor = new_cursor;
        Ok(())
    }

    fn read_bits(&mut self, _bits: u8) -> Result<u64, ReaderError> {
        Err(ReaderError::InvalidData)
    }

    fn read_buffer(&mut self, buf: &mut [u8]) -> Result<(), ReaderError> {
        self.read_bytes(buf)
    }

    fn error(&self) -> ReaderError {
        self.error
    }

    fn set_error(&mut self, error: ReaderError) {
        self.error = error;
    }

    fn is_completed_successfully(&self) -> bool {
        self.error == ReaderError::NoError && self.cursor == self.end
    }

    fn current_read_pos(&self) -> usize {
        self.cursor
    }

    fn current_read_end_pos(&self) -> usize {
        if self.overflow_on_read_end_pos {
            0
        } else {
            self.end
        }
    }

    fn set_read_end_pos(&mut self, pos: usize) {
        self.set_read_end_pos_inner(pos);
    }

    fn set_read_pos(&mut self, pos: usize) {
        self.cursor = pos;
    }
}

pub struct OutputBufferAdapter<'a> {
    buffer: &'a mut Vec<u8>,
    cursor: usize,
    max_cursor: usize,
}

impl<'a> OutputBufferAdapter<'a> {
    pub fn new(buffer: &'a mut Vec<u8>) -> Self {
        OutputBufferAdapter {
            buffer,
            cursor: 0,
            max_cursor: 0,
        }
    }
}

impl<'a> OutputAdapter for OutputBufferAdapter<'a> {
    fn write_bytes(&mut self, data: &[u8]) {
        let new_cursor = self.cursor + data.len();
        if new_cursor > self.buffer.len() {
            self.buffer.resize(new_cursor, 0);
        }
        self.buffer[self.cursor..new_cursor].copy_from_slice(data);
        self.cursor = new_cursor;
        if self.cursor > self.max_cursor {
            self.max_cursor = self.cursor;
        }
    }

    fn write_bits(&mut self, _value: u64, _bits: u8) {
        panic!("bit writing not supported");
    }

    fn write_buffer(&mut self, buf: &[u8]) {
        self.write_bytes(buf);
    }

    fn flush(&mut self) {
    }

    fn current_write_pos(&self) -> usize {
        self.cursor
    }

    fn written_bytes_count(&self) -> usize {
        std::cmp::max(self.cursor, self.max_cursor)
    }

    fn set_write_pos(&mut self, pos: usize) {
        self.cursor = pos;
    }
}

/// An output adapter that writes into a fixed-size byte slice, panicking on overflow.
pub struct FixedBufferOutputAdapter<'a> {
    buf: &'a mut [u8],
    pos: usize,
}

impl<'a> FixedBufferOutputAdapter<'a> {
    pub fn new(buf: &'a mut [u8]) -> Self {
        Self { buf, pos: 0 }
    }
}

impl<'a> OutputAdapter for FixedBufferOutputAdapter<'a> {
    fn write_bytes(&mut self, data: &[u8]) {
        let end = self.pos + data.len();
        if end > self.buf.len() {
            panic!("FixedBufferOutputAdapter: write overflow ({} > {})", end, self.buf.len());
        }
        self.buf[self.pos..end].copy_from_slice(data);
        self.pos = end;
    }

    fn write_buffer(&mut self, buf: &[u8]) {
        self.write_bytes(buf);
    }

    fn flush(&mut self) {}

    fn current_write_pos(&self) -> usize {
        self.pos
    }

    fn written_bytes_count(&self) -> usize {
        self.pos
    }

    fn set_write_pos(&mut self, pos: usize) {
        if pos > self.buf.len() {
            panic!("FixedBufferOutputAdapter: set_write_pos out of bounds");
        }
        self.pos = pos;
    }

    fn write_bits(&mut self, _value: u64, _bits: u8) {
        panic!("bit writing not supported");
    }
}
