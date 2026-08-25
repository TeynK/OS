use core::mem::ManuallyDrop;

pub struct IrqSafeMutex<T> {
    inner: spin::Mutex<T>,
}

pub struct IrqSafeGuard<'a, T> {
    guard: ManuallyDrop<spin::MutexGuard<'a, T>>,
    saved_daif: u64,
}

impl<T> IrqSafeMutex<T> {
    pub const fn new(val: T) -> Self {
        Self {
            inner: spin::Mutex::new(val),
        }
    }
    pub fn lock(&self) -> IrqSafeGuard<'_, T> {
        let daif: u64;
        unsafe {
            core::arch::asm!(
                "mrs {}, DAIF",
                "msr DAIFSet, #15",
                "isb",
                out(reg) daif,
                options(nomem, nostack));
        };
        IrqSafeGuard {
            guard: ManuallyDrop::new(self.inner.lock()),
            saved_daif: daif,
        }
    }
    pub fn try_lock(&self) -> Option<IrqSafeGuard<'_, T>> {
        let daif: u64;
        unsafe {
            core::arch::asm!(
                    "mrs {}, DAIF",
                    "msr DAIFSet, #15",
                    "isb",
                    out(reg) daif,
                    options(nomem, nostack));
        };
        match self.inner.try_lock() {
            Some(g) => Some(IrqSafeGuard {
                guard: ManuallyDrop::new(g),
                saved_daif: daif,
            }),
            None => {
                unsafe {
                    core::arch::asm!("msr DAIF, {}", in(reg) daif, options(nomem, nostack));
                }
                None
            }
        }
    }
}

impl<'a, T> Drop for IrqSafeGuard<'a, T> {
    fn drop(&mut self) {
        unsafe {
            ManuallyDrop::drop(&mut self.guard);
        }
        let daif: u64 = self.saved_daif;
        unsafe {
            core::arch::asm!("msr DAIF, {}", in(reg) daif, options(nomem, nostack));
        }
    }
}

impl<'a, T> core::ops::Deref for IrqSafeGuard<'a, T> {
    type Target = T;
    fn deref(&self) -> &T {
        &**self.guard
    }
}

impl<'a, T> core::ops::DerefMut for IrqSafeGuard<'a, T> {
    fn deref_mut(&mut self) -> &mut T {
        &mut **self.guard
    }
}
