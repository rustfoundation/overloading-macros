#![feature(splat, tuple_trait)]
#![allow(incomplete_features)]
#![allow(unused_braces)]

use splat_overload::overload;

overload! {
    trait Trait {
        // A method without a body which must be implemented.
        fn method(&self, _x: i32);
        // A method with a default implementation which can be overridden.
        fn method(&self, _x: f64) {}
    }
}

struct Struct;

overload! {
    impl Trait for Struct {
        // Override both
        fn method(&self, _x: i32) {}
        fn method(&self, _x: f64) {}
    }
}

struct Struct2;

overload! {
    impl Trait for Struct2 {
        // Override only the required method.
        fn method(&self, _x: i32) {}
    }
}

fn main() {
    let s = Struct;
    s.method(1_i32);
    s.method(1.0_f64);

    let s2 = Struct2;
    s2.method(1);
    s2.method(1.0);
}
