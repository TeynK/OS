#![allow(dead_code)]

pub fn currentEL_DAIF_find() {
    // let el: u64;
    // let daif: u64;
    // let d: u64;
    // unsafe {
    //     core::arch::asm!("mrs {}, currentEL", out(reg) el);
    //     core::arch::asm!("mrs {}, DAIF", out(reg) daif);
    //     core::arch::asm!("msr DAIFClr, #2");
    //     core::arch::asm!("isb");
    //     core::arch::asm!("mrs {}, DAIF", out(reg) d);
    // }
    // println!("currentEL = {:#x}, EL{}", el, el >> 2);
    // println!("DAIF = {:#x}", daif);
    // println!("#1: {:#x}", d);
    // log_error!("크아아악");
    // println!("{} {:x} {:?}", 42, 255, Some(7));
    // panic!("test panic {}", 42);
}

pub fn irqsafe_check() {
    unsafe { core::arch::asm!("msr DAIFClr, #15", "isb") };
    let before: u64;
    unsafe { core::arch::asm!("mrs {}, DAIF", out(reg) before) };
    let during: u64;
    {
        let _g = uart::UART.lock();
        unsafe { core::arch::asm!("mrs {}, DAIF", out(reg) during) };
    }
    let after: u64;
    unsafe { core::arch::asm!("mrs {}, DAIF", out(reg) after) };
    println!(
        "before={:#x} during={:#x} after={:#x}",
        before, during, after
    );
}

//check bypass
use core;
struct Bad;
impl core::fmt::Debug for Bad {
    fn fmt(&self, _f: &mut core::fmt::Formatter) -> core::fmt::Result {
        panic!("debug impl panicked");
    }
}
