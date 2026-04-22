#![no_main]
#![no_std]
#![feature(panic_info_message)]

#[macro_use]
mod console;
mod sbi;
use crate::sbi::console_putchar;

mod lang_items;
use core::arch::global_asm;
global_asm!(include_str!("entry.asm"));

#[unsafe(no_mangle)]
pub fn rust_main() -> ! {
    clear_bss();
    println!("\x1b[31mRed text\x1b[0m");
    error!("Error: {}", 123);
    warn!("Warning message");
    info!("Info message");
    debug!("Debug: x = {}", 42);
    trace!("Trace point");
    panic!("Shutdown machine!");
}

fn clear_bss() {
    unsafe extern "C" {
        fn sbss();
        fn ebss();
    }
    (sbss as usize..ebss as usize).for_each(|a| {
        unsafe { (a as *mut u8).write_volatile(0) }
    });
}


