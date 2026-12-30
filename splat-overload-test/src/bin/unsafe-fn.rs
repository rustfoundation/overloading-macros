#![feature(splat)]
#![feature(tuple_trait)]
#![allow(incomplete_features)]

use splat_overload::overload;

struct Reader;

overload! {
    unsafe fn read(ptr: *const i32) -> i32 { unsafe { *ptr } }
    unsafe fn read(ptr: *const i32, offset: usize) -> i32 { unsafe { *ptr.add(offset) } }
}

overload! {
    impl Reader {
        unsafe fn get(&self, ptr: *const i32) -> i32 { unsafe { *ptr } }
        unsafe fn get(&self, ptr: *const i32, offset: usize) -> i32 { unsafe { *ptr.add(offset) } }
    }
}

overload! {
    impl Reader {
        unsafe fn peek(&self, ptr: *const i32) -> i32 { unsafe { *ptr } }
        unsafe fn peek(&mut self, ptr: *const i32, offset: usize) -> i32 {
            unsafe { *ptr.add(offset) }
        }
    }
}

fn main() {
    let x = 42;
    let ptr = &raw const x;
    // SAFETY: `ptr` points to `x`, which is live, and the offset is zero.
    unsafe {
        assert_eq!(read(ptr), 42);
        assert_eq!(read(ptr, 0), 42);
        assert_eq!(Reader.get(ptr), 42);
        assert_eq!(Reader.get(ptr, 0), 42);
        assert_eq!(Reader.peek(ptr), 42);
        assert_eq!((&mut Reader).peek(ptr, 0), 42);
    }
}
