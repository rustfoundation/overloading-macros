#![feature(splat, tuple_trait)]
#![allow(incomplete_features, unused_braces)]

use splat_overload::overload;

struct Reader;

overload! {
    unsafe fn read(ptr: *const i32) -> i32 { unsafe { *ptr } }
    unsafe fn read(ptr: *const i32, offset: usize) -> i32 { unsafe { *ptr.add(offset) } }
    fn read(ref_: &i32) -> i32 { *ref_ }
}

overload! {
    impl Reader {
        unsafe fn get(&self, ptr: *const i32) -> i32 { unsafe { *ptr } }
        unsafe fn get(&self, ptr: *const i32, offset: usize) -> i32 { unsafe { *ptr.add(offset) } }
        fn get(&self, ref_: &i32) -> i32 { *ref_ }
    }
}

fn main() {
    let x = 42;
    let ptr = &raw const x;
    let ref_ = &x;

    unsafe {
        read(ptr);
    }
    unsafe {
        read(ptr, 0);
    }
    read(ref_);

    unsafe {
        Reader.get(ptr);
    }
    unsafe {
        Reader.get(ptr, 0);
    }
    Reader.get(ref_);
}
