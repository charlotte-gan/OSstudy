use crate::sbi::console_putchar;
use core::fmt::{self, Write};

struct Stdout;

impl Write for Stdout {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        for c in s.chars() {
            console_putchar(c as usize);
        }
        Ok(())
    }
}

pub enum LogLevel {
    ERROR,  //red
    WARN,  // yelloe
    INFO,  //blue
    DEBUG,  //green
    TRACE,  //gray
} 
impl LogLevel {
    fn color_code(&self) -> &str {
        match self {
            LogLevel::ERROR => "\x1b[31m",
            LogLevel::WARN => "\x1b[93m",
            LogLevel::INFO => "\x1b[34m",
            LogLevel::DEBUG => "\x1b[32m",
            LogLevel::TRACE => "\x1b[90m",
        }
    }
}

pub fn print_colored(level: LogLevel, args: fmt::Arguments) {
    let mut stdout = Stdout;
    stdout.write_str(level.color_code()).unwrap();
    stdout.write_fmt(args).unwrap();
    stdout.write_str("\x1b[0m").unwrap();
}

pub fn print(args: fmt::Arguments) {
    Stdout.write_fmt(args).unwrap();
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

#[macro_export]
macro_rules! error {
    ($fmt: literal $(, $($arg: tt)+)?) => {
        $crate::console::print_colored($crate::console::LogLevel::ERROR, format_args!($fmt $(, $($arg)+)?));
    };
}
#[macro_export]
macro_rules! warn {
    ($fmt: literal $(, $($arg: tt)+)?) => {
        $crate::console::print_colored($crate::console::LogLevel::WARN, format_args!($fmt $(, $($arg)+)?));
    };
}
#[macro_export]
macro_rules! info {
    ($fmt: literal $(, $($arg: tt)+)?) => {
        $crate::console::print_colored($crate::console::LogLevel::INFO, format_args!($fmt $(, $($arg)+)?));
    };
}
#[macro_export]
macro_rules! debug {
    ($fmt: literal $(, $($arg: tt)+)?) => {
        $crate::console::print_colored($crate::console::LogLevel::DEBUG, format_args!($fmt $(, $($arg)+)?));
    };
}
#[macro_export]
macro_rules! trace {
    ($fmt: literal $(, $($arg: tt)+)?) => {
        $crate::console::print_colored($crate::console::LogLevel::TRACE, format_args!($fmt $(, $($arg)+)?));
    };
}