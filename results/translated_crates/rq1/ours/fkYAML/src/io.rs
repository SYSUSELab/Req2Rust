use std::io::{self, Read, BufReader};
use std::fs;
use crate::error::Error;

pub trait Input {
    fn read_char(&mut self) -> Result<Option<char>, Error>;
    fn position(&self) -> (u32, u32);
}

pub(crate) fn skip_utf8_bom(bytes: &[u8]) -> usize {
    if bytes.len() >= 3 && bytes[0] == 0xEF && bytes[1] == 0xBB && bytes[2] == 0xBF {
        3
    } else {
        0
    }
}

pub struct FileInput {
    file: std::io::BufReader<fs::File>,
    line: u32,
    col: u32,
    bom_checked: bool,
    peek_buf: std::collections::VecDeque<u8>,
}

impl FileInput {
    pub fn open(path: &str) -> Result<Self, Error> {
        let f = fs::File::open(path).map_err(|e| Error::Exception {
            msg: format!("Failed to open file: {}", e),
        })?;
        Ok(FileInput {
            file: std::io::BufReader::new(f),
            line: 1,
            col: 0,
            bom_checked: false,
            peek_buf: std::collections::VecDeque::new(),
        })
    }

    fn read_byte(&mut self) -> Result<Option<u8>, Error> {
        if let Some(byte) = self.peek_buf.pop_front() {
            return Ok(Some(byte));
        }
        let mut buf = [0u8; 1];
        match self.file.read(&mut buf) {
            Ok(0) => Ok(None),
            Ok(_) => Ok(Some(buf[0])),
            Err(e) => Err(Error::Exception {
                msg: format!("I/O error: {}", e),
            }),
        }
    }
}

impl Input for FileInput {
    fn read_char(&mut self) -> Result<Option<char>, Error> {
        if !self.bom_checked {
            self.bom_checked = true;
            let mut bom_bytes = Vec::new();
            for _ in 0..3 {
                match self.read_byte()? {
                    Some(b) => bom_bytes.push(b),
                    None => break,
                }
            }
            let skipped = skip_utf8_bom(&bom_bytes);
            for &b in bom_bytes[skipped..].iter().rev() {
                self.peek_buf.push_front(b);
            }
        }

        let b0 = match self.read_byte()? {
            Some(b) => b,
            None => return Ok(None),
        };

        if b0 == b'\r' {
            match self.read_byte()? {
                Some(b'\n') => {
                    self.line += 1;
                    self.col = 1;
                    return Ok(Some('\n'));
                }
                Some(other) => {
                    self.peek_buf.push_front(other);
                    self.line += 1;
                    self.col = 1;
                    return Ok(Some('\r'));
                }
                None => {
                    self.line += 1;
                    self.col = 1;
                    return Ok(Some('\r'));
                }
            }
        }

        let len = if b0 & 0x80 == 0 {
            1
        } else if b0 & 0xE0 == 0xC0 {
            2
        } else if b0 & 0xF0 == 0xE0 {
            3
        } else if b0 & 0xF8 == 0xF0 {
            4
        } else {
            return Err(Error::InvalidEncoding {
                msg: format!("invalid utf-8 start byte: {:#x}", b0),
            });
        };

        let ch = if len == 1 {
            b0 as char
        } else {
            let mut buf = [0u8; 4];
            buf[0] = b0;
            for i in 1..len {
                match self.read_byte()? {
                    Some(b) => buf[i] = b,
                    None => {
                        return Err(Error::InvalidEncoding {
                            msg: "unexpected EOF in utf-8 sequence".to_string(),
                        })
                    }
                }
            }
            let s = std::str::from_utf8(&buf[..len]).map_err(|_| {
                Error::InvalidEncoding {
                    msg: "invalid utf-8 sequence".to_string(),
                }
            })?;
            s.chars().next().unwrap()
        };

        if ch == '\n' {
            self.line += 1;
            self.col = 1;
        } else {
            self.col += 1;
        }
        Ok(Some(ch))
    }

    fn position(&self) -> (u32, u32) {
        (self.line, self.col)
    }
}

pub struct StringInput<'a> {
    bytes: std::iter::Enumerate<std::str::Bytes<'a>>,
    line: u32,
    col: u32,
    bom_checked: bool,
    peek_buf: std::collections::VecDeque<u8>,
}

impl<'a> StringInput<'a> {
    pub fn new(data: &'a str) -> Self {
        StringInput {
            bytes: data.bytes().enumerate(),
            line: 1,
            col: 0,
            bom_checked: false,
            peek_buf: std::collections::VecDeque::new(),
        }
    }

    fn read_byte(&mut self) -> Result<Option<u8>, Error> {
        if let Some(b) = self.peek_buf.pop_front() {
            return Ok(Some(b));
        }
        match self.bytes.next() {
            Some((_, b)) => Ok(Some(b)),
            None => Ok(None),
        }
    }
}

impl<'a> Input for StringInput<'a> {
    fn read_char(&mut self) -> Result<Option<char>, Error> {
        if !self.bom_checked {
            self.bom_checked = true;
            let mut bom_bytes = Vec::new();
            for _ in 0..3 {
                match self.read_byte()? {
                    Some(b) => bom_bytes.push(b),
                    None => break,
                }
            }
            let skipped = skip_utf8_bom(&bom_bytes);
            for &b in bom_bytes[skipped..].iter().rev() {
                self.peek_buf.push_front(b);
            }
        }

        let b0 = match self.read_byte()? {
            Some(b) => b,
            None => return Ok(None),
        };

        if b0 == b'\r' {
            match self.read_byte()? {
                Some(b'\n') => {
                    self.line += 1;
                    self.col = 1;
                    return Ok(Some('\n'));
                }
                Some(other) => {
                    self.peek_buf.push_front(other);
                    self.line += 1;
                    self.col = 1;
                    return Ok(Some('\r'));
                }
                None => {
                    self.line += 1;
                    self.col = 1;
                    return Ok(Some('\r'));
                }
            }
        }

        let len = if b0 & 0x80 == 0 {
            1
        } else if b0 & 0xE0 == 0xC0 {
            2
        } else if b0 & 0xF0 == 0xE0 {
            3
        } else if b0 & 0xF8 == 0xF0 {
            4
        } else {
            return Err(Error::InvalidEncoding {
                msg: format!("invalid utf-8 start byte: {:#x}", b0),
            });
        };

        let ch = if len == 1 {
            b0 as char
        } else {
            let mut buf = [0u8; 4];
            buf[0] = b0;
            for i in 1..len {
                match self.read_byte()? {
                    Some(b) => buf[i] = b,
                    None => {
                        return Err(Error::InvalidEncoding {
                            msg: "unexpected EOF in utf-8 sequence".to_string(),
                        })
                    }
                }
            }
            let s = std::str::from_utf8(&buf[..len]).map_err(|_| {
                Error::InvalidEncoding {
                    msg: "invalid utf-8 sequence".to_string(),
                }
            })?;
            s.chars().next().unwrap()
        };

        if ch == '\n' {
            self.line += 1;
            self.col = 1;
        } else {
            self.col += 1;
        }
        Ok(Some(ch))
    }

    fn position(&self) -> (u32, u32) {
        (self.line, self.col)
    }
}

pub struct StreamInput<R: Read> {
    reader: R,
    line: u32,
    col: u32,
    bom_checked: bool,
    peek_buf: std::collections::VecDeque<u8>,
}

impl<R: Read> StreamInput<R> {
    pub fn new(reader: R) -> Self {
        StreamInput {
            reader,
            line: 1,
            col: 0,
            bom_checked: false,
            peek_buf: std::collections::VecDeque::new(),
        }
    }

    fn read_byte(&mut self) -> Result<Option<u8>, Error> {
        if let Some(b) = self.peek_buf.pop_front() {
            return Ok(Some(b));
        }
        let mut buf = [0u8; 1];
        match self.reader.read(&mut buf) {
            Ok(0) => Ok(None),
            Ok(_) => Ok(Some(buf[0])),
            Err(e) => Err(Error::Exception {
                msg: format!("I/O error: {}", e),
            }),
        }
    }
}

impl<R: Read> Input for StreamInput<R> {
    fn read_char(&mut self) -> Result<Option<char>, Error> {
        if !self.bom_checked {
            self.bom_checked = true;
            let mut bom_bytes = Vec::new();
            for _ in 0..3 {
                match self.read_byte()? {
                    Some(b) => bom_bytes.push(b),
                    None => break,
                }
            }
            let skipped = skip_utf8_bom(&bom_bytes);
            for &b in bom_bytes[skipped..].iter().rev() {
                self.peek_buf.push_front(b);
            }
        }

        let b0 = match self.read_byte()? {
            Some(b) => b,
            None => return Ok(None),
        };

        if b0 == b'\r' {
            match self.read_byte()? {
                Some(b'\n') => {
                    self.line += 1;
                    self.col = 1;
                    return Ok(Some('\n'));
                }
                Some(other) => {
                    self.peek_buf.push_front(other);
                    self.line += 1;
                    self.col = 1;
                    return Ok(Some('\r'));
                }
                None => {
                    self.line += 1;
                    self.col = 1;
                    return Ok(Some('\r'));
                }
            }
        }

        let len = if b0 & 0x80 == 0 {
            1
        } else if b0 & 0xE0 == 0xC0 {
            2
        } else if b0 & 0xF0 == 0xE0 {
            3
        } else if b0 & 0xF8 == 0xF0 {
            4
        } else {
            return Err(Error::InvalidEncoding {
                msg: format!("invalid utf-8 start byte: {:#x}", b0),
            });
        };

        let ch = if len == 1 {
            b0 as char
        } else {
            let mut buf = [0u8; 4];
            buf[0] = b0;
            for i in 1..len {
                match self.read_byte()? {
                    Some(b) => buf[i] = b,
                    None => {
                        return Err(Error::InvalidEncoding {
                            msg: "unexpected EOF in utf-8 sequence".to_string(),
                        })
                    }
                }
            }
            let s = std::str::from_utf8(&buf[..len]).map_err(|_| {
                Error::InvalidEncoding {
                    msg: "invalid utf-8 sequence".to_string(),
                }
            })?;
            s.chars().next().unwrap()
        };

        if ch == '\n' {
            self.line += 1;
            self.col = 1;
        } else {
            self.col += 1;
        }
        Ok(Some(ch))
    }

    fn position(&self) -> (u32, u32) {
        (self.line, self.col)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn string_input_bom_only_skipped() {
        let bom = "\u{feff}";
        let mut input = StringInput::new(bom);
        assert_eq!(input.read_char().unwrap(), None);
    }

    #[test]
    fn string_input_bom_plus_content() {
        let bom = "\u{feff}hello";
        let mut input = StringInput::new(bom);
        assert_eq!(input.read_char().unwrap(), Some('h'));
        assert_eq!(input.read_char().unwrap(), Some('e'));
        assert_eq!(input.read_char().unwrap(), Some('l'));
        assert_eq!(input.read_char().unwrap(), Some('l'));
        assert_eq!(input.read_char().unwrap(), Some('o'));
        assert_eq!(input.read_char().unwrap(), None);
    }

    #[test]
    fn stream_input_read_error() {
        struct FailingReader;
        impl std::io::Read for FailingReader {
            fn read(&mut self, _buf: &mut [u8]) -> std::io::Result<usize> {
                Err(std::io::Error::new(std::io::ErrorKind::Other, "broken"))
            }
        }
        let mut input = StreamInput::new(FailingReader);
        match input.read_char() {
            Err(Error::Exception { msg }) => assert!(msg.contains("broken")),
            _ => panic!("expected Exception (IoError)"),
        }
    }

    #[test]
    fn string_input_normal() {
        let s = "abc";
        let mut input = StringInput::new(s);
        assert_eq!(input.read_char().unwrap(), Some('a'));
        assert_eq!(input.read_char().unwrap(), Some('b'));
        assert_eq!(input.read_char().unwrap(), Some('c'));
        assert_eq!(input.read_char().unwrap(), None);
    }

    #[test]
    fn string_input_empty() {
        let s = "";
        let mut input = StringInput::new(s);
        assert_eq!(input.read_char().unwrap(), None);
    }
}
