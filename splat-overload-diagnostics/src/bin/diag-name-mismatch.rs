#![feature(splat, tuple_trait)]
#![allow(incomplete_features)]
#![allow(unused_braces)]

use splat_overload::overload;

struct Test;

overload! {
    impl Test {
        fn method(&self, _x: i32) {}
        fn method_different_name(&self, _x: f64) {}
        fn method_other_name(&self, _x: f64, _y: i32) {}
    }
}

overload! {
    impl Test {
        fn assoc(_x: i32) {}
        fn assoc_different_name(_x: f64) {}
        fn assoc_other_name(_x: f64, _y: i32) {}
    }
}

overload! {
    fn free_fn() {}
    fn free_fn_different_name(_x: f64) {}
    fn free_fn_other_name(_x: f64, _y: i32) {}
}

fn main() {
    let test = Test;
    test.method();
    test.method_different_name(1.0);
    test.method_other_name(1.0, -2);

    Test::assoc();
    Test::assoc_different_name(1.0);
    Test::assoc_other_name(1.0, -2);

    free_fn();
    free_fn_different_name(1.0);
    free_fn_other_name(1.0, -2);
}
