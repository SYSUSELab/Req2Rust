use crate::adapter::{InputAdapter, ReaderError};

pub struct InputStreamAdapter<'a> {
    stream: &'a mut dyn std::io::Read,
    error: ReaderError,
}

impl<'a> InputStreamAdapter<'a> {
    pub fn new(stream: &'a mut dyn std::io::Read) -> Self {
        Self {
            stream,
            error: ReaderError::NoError,
        }
    }
}

impl<'a> InputAdapter for InputStreamAdapter<'a> {
    fn read_bytes(&mut self, data: &mut [u8]) -> Result<(), ReaderError> {
        if self.error != ReaderError::NoError {
            return Err(self.error);
        }
        match std::io::Read::read_exact(self.stream, data) {
            Ok(()) => Ok(()),
            Err(e) => {
                if !data.is_empty() {
                    data[0] = 0;
                }
                if e.kind() == std::io::ErrorKind::UnexpectedEof {
                    self.error = ReaderError::DataOverflow;
                } else {
                    self.error = ReaderError::ReadingError;
                }
                Err(self.error)
            }
        }
    }

    fn read_buffer(&mut self, buf: &mut [u8]) -> Result<(), ReaderError> {
        if self.error != ReaderError::NoError {
            return Err(self.error);
        }
        match std::io::Read::read_exact(self.stream, buf) {
            Ok(()) => Ok(()),
            Err(e) => {
                if e.kind() == std::io::ErrorKind::UnexpectedEof {
                    self.error = ReaderError::DataOverflow;
                } else {
                    self.error = ReaderError::ReadingError;
                }
                Err(self.error)
            }
        }
    }

    fn read_bits(&mut self, _bits: u8) -> Result<u64, ReaderError> {
        Err(ReaderError::InvalidData)
    }

    fn error(&self) -> ReaderError {
        self.error
    }

    fn set_error(&mut self, error: ReaderError) {
        self.error = error;
    }

    fn is_completed_successfully(&self) -> bool {
        self.error == ReaderError::NoError
    }

    fn current_read_pos(&self) -> usize {
        panic!("InputStreamAdapter does not support current_read_pos");
    }

    fn current_read_end_pos(&self) -> usize {
        panic!("InputStreamAdapter does not support current_read_end_pos");
    }
}

pub struct OutputStreamAdapter<'a> {
    stream: &'a mut dyn std::io::Write,
    error: Option<std::io::Error>,
}

impl<'a> OutputStreamAdapter<'a> {
    pub fn new(stream: &'a mut dyn std::io::Write) -> Self {
        Self { stream, error: None }
    }

    /// Return the last I/O error that occurred during writing, if any.
    pub fn take_error(&mut self) -> Option<std::io::Error> {
        self.error.take()
    }
}

impl<'a> crate::adapter::OutputAdapter for OutputStreamAdapter<'a> {
    fn write_bytes(&mut self, data: &[u8]) {
        if self.error.is_some() {
            return;
        }
        if let Err(e) = self.stream.write_all(data) {
            self.error = Some(e);
        }
    }

    fn current_write_pos(&self) -> usize {
        panic!("OutputStreamAdapter does not support current_write_pos");
    }

    fn written_bytes_count(&self) -> usize {
        panic!("OutputStreamAdapter does not support written_bytes_count");
    }
}

pub struct BufferedOutputStreamAdapter<'a> {
    stream: &'a mut dyn std::io::Write,
    buffer: Vec<u8>,
    cursor: usize,
}

impl<'a> BufferedOutputStreamAdapter<'a> {
    pub fn new(stream: &'a mut dyn std::io::Write) -> Self {
        BufferedOutputStreamAdapter {
            stream,
            buffer: Vec::with_capacity(256),
            cursor: 0,
        }
    }
}

impl<'a> crate::adapter::OutputAdapter for BufferedOutputStreamAdapter<'a> {
    fn write_bytes(&mut self, data: &[u8]) {
        let new_cursor = self.cursor + data.len();
        if new_cursor > self.buffer.len() {
            self.buffer.resize(new_cursor, 0);
        }
        self.buffer[self.cursor..new_cursor].copy_from_slice(data);
        self.cursor = new_cursor;
    }

    fn current_write_pos(&self) -> usize {
        self.cursor
    }

    fn written_bytes_count(&self) -> usize {
        self.cursor
    }

    fn flush(&mut self) {
        self.stream.write_all(&self.buffer[..self.cursor]).expect("flush failed");
        self.cursor = 0;
    }
}
