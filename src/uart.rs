use crate::sync;

const UARTDR: usize = 0x000;
const UARTFR: usize = 0x018;
const TXFF: u32 = 1 << 5;

pub struct Uart {
    base: usize,
}

impl Uart {
    pub const unsafe fn new(base: usize) -> Self {
        Uart { base }
    }
    fn reg(&self, offset: usize) -> *mut u32 {
        (self.base + offset) as *mut u32
    }
    pub fn putc(&mut self, c: u8) {
        unsafe {
            while self.reg(UARTFR).read_volatile() & TXFF != 0 {} //빌때까지 대기
            self.reg(UARTDR).write_volatile(c as u32);
        }
    }
    pub fn puts(&mut self, s: &str) {
        for c in s.bytes() {
            self.putc(c);
        }
    }
}

impl core::fmt::Write for Uart {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        self.puts(s);
        Ok(())
    }
}

pub static UART: sync::IrqSafeMutex<Uart> =
    sync::IrqSafeMutex::new(unsafe { Uart::new(0x0900_0000) });

pub fn _print(args: core::fmt::Arguments) {
    use core::fmt::Write;
    UART.lock().write_fmt(args).unwrap();
}

#[macro_export]
macro_rules! print {
    ($($arg:tt)*) => {{
        $crate::uart::_print(format_args!($($arg)*));
    }};
}

#[macro_export]
macro_rules! println {
    () => {{$crate::print!("\n")}};
    ($fmt:expr) => {{$crate::print!(concat!($fmt, "\n"))}};
    ($fmt:expr, $($arg:tt)*) => {{$crate::print!(concat!($fmt, "\n"), $($arg)*)}};
}

#[macro_export]
macro_rules! log_info  { ($($arg:tt)*) => { $crate::println!("[INFO ] {}", format_args!($($arg)*)) }; }
#[macro_export]
macro_rules! log_error { ($($arg:tt)*) => { $crate::println!("\x1b[31m[ERROR]\x1b[0m {}", format_args!($($arg)*)) }; }
#[macro_export]
macro_rules! log_warn  { ($($arg:tt)*) => { $crate::println!("[WARN ] {}", format_args!($($arg)*)) }; }
#[macro_export]
macro_rules! log_debug { ($($arg:tt)*) => { $crate::println!("[DEBUG] {}", format_args!($($arg)*)) }; }
