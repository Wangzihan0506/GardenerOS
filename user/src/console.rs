use core::fmt::{self, Write};
use super::{read, write};

const STDIN: usize = 0;
const STDOUT: usize = 1;
const BUFFER_SIZE: usize = 256;

struct Stdout {
    buffer: [u8; BUFFER_SIZE],
    len: usize,
}

impl Stdout {
    fn new() -> Self {
        Self {
            buffer: [0; BUFFER_SIZE],
            len: 0,
        }
    }

    fn flush(&mut self) {
        if self.len > 0 {
            write(STDOUT, &self.buffer[..self.len]);
            self.len = 0;
        }
    }
}

impl Write for Stdout {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        let bytes = s.as_bytes();
        if bytes.len() > self.buffer.len() {
            self.flush();
            write(STDOUT, bytes);
            return Ok(());
        }
        if self.len + bytes.len() > self.buffer.len() {
            self.flush();
        }
        self.buffer[self.len..self.len + bytes.len()].copy_from_slice(bytes);
        self.len += bytes.len();
        Ok(())
    }
}

pub fn print(args: fmt::Arguments) {
    let mut stdout = Stdout::new();
    stdout.write_fmt(args).unwrap();
    stdout.flush();
}

pub fn getchar() -> u8 {
    let mut c = [0u8; 1];
    read(STDIN, &mut c);
    c[0]
}

#[macro_export]
macro_rules! print {
    ($fmt: literal $(, $($arg: tt)+)?) => {
        $crate::console::print(format_args!($fmt $(, $($arg)+)?));
    }
}

#[macro_export]
macro_rules! println {
    ($fmt: literal $(, $($arg: tt)+)?) => {
        $crate::console::print(format_args!(concat!($fmt, "\n") $(, $($arg)+)?));
    }
}
