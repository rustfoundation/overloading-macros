#![feature(splat, tuple_trait)]
#![allow(incomplete_features)]
#![allow(unused_braces)]

use splat_overload::overload;

// These non-fn items don't need to be supported (#94), and we might not want to for ergonomic
// reasons.
overload! {
    fn function(&self, _x: i32) {}
    fn function(&self, _x: f64) {}
    const REQUIRED_FREE: bool = true;
    type Alias = i32;
    fn not_overloaded_function(_y: &Alias);
}

// These non-fn items must be supported to support overload! in traits (#95).
overload! {
    trait Trait {
        fn method(&self, _x: i32);
        fn method(&self, _x: f64);
        const REQUIRED: bool;
        type Assoc;
        fn not_overloaded_method(_y: &Assoc);
    }
}

struct Struct;

overload! {
    impl Trait for Struct {
        fn method(&self, _x: i32) {}
        fn method(&self, _x: f64) {}
        const REQUIRED: bool = true;
        type Assoc = i32;
        fn not_overloaded_method(_y: &Assoc) {}
    }
}

fn main() {
    function(1_i32);
    function(1.0_f64);
    not_overloaded_function(&1_i32);
    let _a: bool = REQUIRED_FREE;
    let _b: Alias = 1_i32;

    let s = Struct;
    s.method(1_i32);
    s.method(1.0_f64);
    s.not_overloaded_method(&1_i32);
    let _a: bool = Struct::REQUIRED;
    let _b: Struct::Assoc = 1_i32;
}
