use crate::adapter::OutputAdapter;

pub struct MeasureSizeAdapter {
    cursor: usize,
    max_cursor: usize,
}

impl MeasureSizeAdapter {
    pub fn new() -> Self {
        Self {
            cursor: 0,
            max_cursor: 0,
        }
    }
}

impl OutputAdapter for MeasureSizeAdapter {
    fn write_bytes(&mut self, data: &[u8]) {
        self.cursor += data.len();
    }

    fn write_bits(&mut self, _value: u64, _bits: u8) {
        self.cursor += 1;
    }

    fn write_buffer(&mut self, buf: &[u8]) {
        self.cursor += buf.len();
    }

    fn flush(&mut self) {}

    fn current_write_pos(&self) -> usize {
        self.cursor
    }

    fn written_bytes_count(&self) -> usize {
        self.cursor.max(self.max_cursor)
    }

    fn set_write_pos(&mut self, pos: usize) {
        if pos > self.max_cursor {
            self.max_cursor = pos;
        }
        self.cursor = pos;
    }
}
