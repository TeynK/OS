#![no_std]
#![no_main]

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    loop {}
}

#[unsafe(no_mangle)]
#[used]
pub static mut TEST: [u8; 64] = [0; 64];

#[unsafe(no_mangle)]
pub extern "C" fn kmain() -> ! {
    loop {}
}

core::arch::global_asm!(
    r#"
    .section .text._start
    .global _start
_start:
    ldr x0, = __stack_top
    mov sp, x0
    bl kmain
"#
);
