// SPDX-License-Identifier: MIT OR Apache-2.0
//! "Wiped on drop", observed rather than assumed. A counting global allocator looks at the bytes of one distinctively
//! sized buffer at the moment it is freed (still valid memory, so no undefined behaviour). A plain `Vec` of that size
//! is the positive control: it is freed with its bytes intact, so the probe does see unwiped memory.

use secretant::SecretValue;
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};

/// A size nothing else in this test binary allocates.
const SIZE: usize = 4099;
static FREED: AtomicUsize = AtomicUsize::new(0);
static NONZERO_BYTES: AtomicUsize = AtomicUsize::new(0);

struct Probe;

// SAFETY: every call forwards unchanged to `System`; `dealloc` only reads the block it is about to free.
unsafe impl GlobalAlloc for Probe {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        if l.size() == SIZE {
            let bytes = unsafe { std::slice::from_raw_parts(p, SIZE) };
            NONZERO_BYTES.fetch_add(bytes.iter().filter(|b| **b != 0).count(), SeqCst);
            FREED.fetch_add(1, SeqCst);
        }
        unsafe { System.dealloc(p, l) }
    }
}

#[global_allocator]
static A: Probe = Probe;

#[test]
fn a_secret_value_is_zero_when_freed_and_a_plain_vec_is_not() {
    // Control: a plain vector of the same size is freed with its content.
    drop(vec![0xA5u8; SIZE]);
    assert_eq!(
        FREED.load(SeqCst),
        1,
        "the probe did not see the control buffer freed"
    );
    assert_eq!(
        NONZERO_BYTES.load(SeqCst),
        SIZE,
        "the control buffer was not seen intact"
    );

    // Subject: the same content inside a `SecretValue`.
    drop(SecretValue::new(vec![0xA5u8; SIZE]));
    assert_eq!(
        FREED.load(SeqCst),
        2,
        "the probe did not see the secret buffer freed"
    );
    assert_eq!(
        NONZERO_BYTES.load(SeqCst),
        SIZE,
        "a SecretValue was freed with its bytes not wiped"
    );
}
