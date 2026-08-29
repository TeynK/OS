#[unsafe(no_mangle)]
pub extern "C" fn rust_sync_handler(tf: *mut TrapFrame) {
    let (esr, elr, far): (u64, u64, u64);
    unsafe {
        core::arch::asm!("mrs {}, FAR_EL1", out(reg) far);
        esr = (*tf).esr;
        elr = (*tf).elr;
    }
    panic!(
        "sync exception: ESR={:#x} FAR={:#x} ELR={:#x}",
        esr, far, elr
    );
}

#[unsafe(no_mangle)]
pub extern "C" fn rust_irq_handler(_tf: *mut TrapFrame) {
    panic!("IRQ Occur");
}

#[repr(C)]
pub struct TrapFrame {
    pub x: [u64; 31],
    pub elr: u64,
    pub spsr: u64,
    pub esr: u64,
}

core::arch::global_asm!(
    r#"
.macro SAVE_REGS
    sub sp, sp, #272
    stp x0, x1, [sp, #0]
    stp x2, x3, [sp, #16]
    stp x4, x5, [sp, #32]
    stp x6, x7, [sp, #48]
    stp x8, x9, [sp, #64]
    stp x10, x11, [sp, #80]
    stp x12, x13, [sp, #96]
    stp x14, x15, [sp, #112]
    stp x16, x17, [sp, #128]
    stp x18, x19, [sp, #144]
    stp x20, x21, [sp, #160]
    stp x22, x23, [sp, #176]
    stp x24, x25, [sp, #192]
    stp x26, x27, [sp, #208]
    stp x28, x29, [sp, #224]
    mrs x1, ELR_EL1
    stp x30, x1, [sp, #240]
    mrs x2, SPSR_EL1
    mrs x3, ESR_EL1
    stp x2, x3, [sp, #256]
.endm

.macro RESTORE_REGS
    ldp x0, x1, [sp, #248]
    msr ELR_EL1, x0
    msr SPSR_EL1, x1
    ldp x0, x1, [sp, #0]
    ldp x2, x3, [sp, #16]
    ldp x4, x5, [sp, #32]
    ldp x6, x7, [sp, #48]
    ldp x8, x9, [sp, #64]
    ldp x10, x11, [sp, #80]
    ldp x12, x13, [sp, #96]
    ldp x14, x15, [sp, #112]
    ldp x16, x17, [sp, #128]
    ldp x18, x19, [sp, #144]
    ldp x20, x21, [sp, #160]
    ldp x22, x23, [sp, #176]
    ldp x24, x25, [sp, #192]
    ldp x26, x27, [sp, #208]
    ldp x28, x29, [sp, #224]
    ldr x30, [sp, #240]
    add sp, sp, #272
.endm

trap_sync:
    SAVE_REGS
    mov x0, sp
    bl rust_sync_handler
    RESTORE_REGS
    eret

trap_irq:
    SAVE_REGS
    mov x0, sp
    bl rust_irq_handler
    RESTORE_REGS
    eret

trap_unhandled:
1: b 1b

.align 11
.global vector_table
vector_table:
    .align 7
        b trap_unhandled
    .align 7
        b trap_unhandled
    .align 7
        b trap_unhandled
    .align 7
        b trap_unhandled
    .align 7
        b trap_sync
    .align 7
        b trap_irq
    .align 7
        b trap_unhandled
    .align 7
        b trap_unhandled
    .align 7
        b trap_unhandled
    .align 7
        b trap_unhandled
    .align 7
        b trap_unhandled
    .align 7
        b trap_unhandled
    .align 7
        b trap_unhandled
    .align 7
        b trap_unhandled        
    .align 7
        b trap_unhandled
    .align 7
        b trap_unhandled
    "#
);
