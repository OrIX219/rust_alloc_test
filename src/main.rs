#![feature(allocator_api)]

use std::collections::HashMap;

use alloc;

fn main() {
    let mut arena  = [0u8; 1024*10];
    let allocator = alloc::BumpAllocator::new(arena.as_mut_ptr(), arena.len());

    let v : Vec<u32, alloc::BumpAllocator> = Vec::with_capacity_in(1000, allocator);
}