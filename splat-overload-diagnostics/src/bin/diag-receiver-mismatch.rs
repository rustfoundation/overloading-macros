#![feature(tuple_trait, splat)]
#![allow(incomplete_features)]

use splat_overload::overload;

// `Copy` avoids an extra error from moving `self` out of a reference
#[derive(Copy, Clone)]
struct Test;

overload! {
    impl Test {
        fn method(&self) {}
        fn method(&mut self, _x: i32) {}
        fn method(self, _x: i32, _y: i32) {}
    }
}

overload! {
    impl Test {
        fn assoc(&self) {}
        fn assoc(_x: i32) {}
    }
}

fn main() {
    let test = Test;
    test.method();
    test.method(1_i32, 2_i32);

    test.assoc();
    Test::assoc(1_i32);
}
