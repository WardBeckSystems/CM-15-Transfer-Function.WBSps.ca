// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! `process_keyed` in the steady state allocates nothing. Why: it runs on the audio thread of the Audio Tap. A file of
//! its own: it replaces the allocator of the whole test program.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use wbs_transfer_function::CM15;

thread_local! {
    static ALLOCATIONS: Cell<u64> = const { Cell::new(0) };
}

struct Counting;

// SAFETY: every call goes to the system allocator unchanged; only a count of this thread is added.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCATIONS.with(|count| count.set(count.get() + 1));
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        unsafe { System.dealloc(pointer, layout) }
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

#[test]
fn steady_state_allocates_nothing() {
    // white noise, so that the finder and the frames both have something to work on
    let mut state = 7u32;
    let source: Vec<f32> = (0..1 << 18)
        .map(|_| {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            (state as f64 / u32::MAX as f64 - 0.5) as f32 * 0.1
        })
        .collect();
    let mut through = source.clone();
    let mut analyser = CM15::new();
    let mut run = |analyser: &mut CM15| {
        for (block, key) in through.chunks_mut(256).zip(source.chunks(256)) {
            analyser.process_keyed(48_000, &mut [block], &[key]);
        }
    };
    run(&mut analyser);
    assert!(analyser.delay_samples().is_some(), "the finder ran");
    let before = ALLOCATIONS.with(Cell::get);
    run(&mut analyser);
    assert_eq!(ALLOCATIONS.with(Cell::get) - before, 0);
}
