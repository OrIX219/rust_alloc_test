#![feature(allocator_api)]

use std::{
    alloc::{AllocError, Layout},
    ptr::NonNull,
    sync::{Arc, atomic::{AtomicUsize, Ordering}}
};

#[derive(Debug)]
pub struct BumpAllocator {
    arena_ptr: *mut u8,
    arena_size: usize,
    offset: Arc<AtomicUsize>,
}

impl BumpAllocator {
    pub fn new(arena: *mut u8, size: usize) -> Self {
        Self {
            arena_ptr: arena,
            arena_size: size,
            offset: Arc::new(AtomicUsize::new(0)),
        }
    }
}

unsafe impl std::alloc::Allocator for BumpAllocator {
    fn allocate(&self, layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
        println!("ALLOCATING {} BYTES", layout.size());
        let size = layout.size();
        let align = layout.align();
        let current = self.offset.load(Ordering::Relaxed);
        let aligned_start = align_up(current, align);
        let end = aligned_start + size;
        if end > self.arena_size {
            eprintln!("NOT ENOUGH MEMORY");
            Err(AllocError{})
        } else {
            self.offset.store(end, Ordering::Relaxed);
            let ptr = unsafe { self.arena_ptr.add(aligned_start) };
            let ptr = NonNull::new(ptr).ok_or(AllocError)?;
            Ok(NonNull::slice_from_raw_parts(ptr, size))
        }
    }

    unsafe fn deallocate(&self, _ptr: NonNull<u8>, _layout: Layout) {

    }
}

const fn align_up(offset: usize, align: usize) -> usize {
    let mask = align - 1;
    if offset & mask == 0 {
        offset
    } else {
        (offset + mask) & !mask
    }
}
