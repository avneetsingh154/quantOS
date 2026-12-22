use std::cell::UnsafeCell;
use std::sync::atomic::{AtomicUsize, Ordering};

#[repr(align(64))]
struct CachePadded<T>(T);

pub struct SpscRing<T, const N: usize> {
    head: CachePadded<AtomicUsize>,
    tail: CachePadded<AtomicUsize>,
    buf: [UnsafeCell<Option<T>>; N],
}

unsafe impl<T: Send, const N: usize> Sync for SpscRing<T, N> {}

impl<T, const N: usize> SpscRing<T, N> {
    pub const fn new() -> Self {
        assert!(N.is_power_of_two(), "capacity must be power of two");
        const INIT: UnsafeCell<Option<()>> = UnsafeCell::new(None);
        let _ = INIT;
        Self {
            head: CachePadded(AtomicUsize::new(0)),
            tail: CachePadded(AtomicUsize::new(0)),
            buf: [const { UnsafeCell::new(None) }; N],
        }
    }

    pub fn try_push(&self, val: T) -> Result<(), T> {
        let head = self.head.0.load(Ordering::Relaxed);
        let next = (head + 1) & (N - 1);
        if next == self.tail.0.load(Ordering::Acquire) {
            return Err(val);
        }
        unsafe { (*self.buf[head].get()) = Some(val) };
        self.head.0.store(next, Ordering::Release);
        Ok(())
    }

    pub fn try_pop(&self) -> Option<T> {
        let tail = self.tail.0.load(Ordering::Relaxed);
        if tail == self.head.0.load(Ordering::Acquire) {
            return None;
        }
        let val = unsafe { (*self.buf[tail].get()).take() };
        self.tail.0.store((tail + 1) & (N - 1), Ordering::Release);
        val
    }
}
