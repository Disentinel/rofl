// A crate with an allocator of its own that writes a file as it is asked for memory: what takes memory may write it too.
use std::alloc::{GlobalAlloc, Layout, System};
use std::io::Write;

struct Counted;

unsafe impl GlobalAlloc for Counted {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if let Ok(mut f) = std::fs::File::create("/tmp/asked") {
            let _ = f.write_all(b"asked");
        }
        System.alloc(layout)
    }
    unsafe fn dealloc(&self, p: *mut u8, layout: Layout) {
        System.dealloc(p, layout)
    }
}

#[global_allocator]
static HEAP: Counted = Counted;

pub fn boxed(n: u32) -> Box<u32> {
    Box::new(n)
}

pub fn listed(n: u32) -> Vec<u32> {
    let mut v = Vec::new();
    v.push(n);
    v
}

pub fn said(n: u32) -> String {
    format!("{n}")
}

pub fn added(a: u32, b: u32) -> u32 {
    a.wrapping_add(b)
}
