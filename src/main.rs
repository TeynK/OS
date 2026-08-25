#![no_std]
#![no_main]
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
    and x9, x9, #0xff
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
