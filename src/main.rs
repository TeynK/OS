#![no_std]
#![no_main]
mod exception;
mod sync;
mod uart;

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    use core::fmt::Write;
    match uart::UART.try_lock() {
        Some(mut g) => {
            let _ = writeln!(g, "[locked] {}", _info);
        }
        None => {
            let mut u = unsafe { uart::Uart::new(0x0900_0000) };
            let _ = writeln!(u, "[bypass] {}", _info);
        }
    }
    loop {
        unsafe { core::arch::asm!("wfe") }
    }
}

#[unsafe(no_mangle)]
#[used]
pub static mut TEST: [u8; 64] = [0; 64];

#[unsafe(no_mangle)]
pub extern "C" fn kmain() -> ! {
    println!("hello world!");
    unsafe {
        core::arch::asm!(
            "adrp {tmp}, vector_table",
            "add {tmp}, {tmp}, :lo12:vector_table",
            "msr VBAR_EL1, {tmp}",
            "isb",
            tmp = out(reg) _,
        );
        core::arch::asm!("brk #0")
    };
    loop {}
}

// cbz부분 코어 체크 아직 못함. 확인필요
// EL2 진입시 EL1 하강 코드 필요. QEMU virt는 EL1 진입이라 검증 불가

core::arch::global_asm!(
    r#"
    .section .text._start
    .global _start
_start:
    mrs x9, MPIDR_EL1
    mrs x10, CurrentEL
    movz x11, #0xffff
    movk x11, #0x00ff, lsl #16    
    movk x11, #0xff, lsl #32
    and x9, x9, x11
    cbnz x9, .Lpark 
    ldr x0, = __bss_start
    ldr x1, = __bss_end
    .Lzero_bss:
        cmp x0, x1
        b.hs .Lset_sp 
        str xzr, [x0], #8
        b .Lzero_bss
    .Lset_sp:
        ldr x0, = __stack_top
        mov sp, x0
        bl kmain
    .Lpark:
        wfe
        b .Lpark
"#
);
