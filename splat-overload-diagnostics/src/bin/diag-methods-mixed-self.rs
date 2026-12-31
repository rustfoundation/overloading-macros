#![feature(splat, tuple_trait)]
#![allow(incomplete_features)]

use splat_overload::overload;

struct Foo;

overload! {
    impl Foo {
        fn method(&self) {}
        fn method(&mut self, _x: i32) {}
    }
}

fn main() {
    let mut foo = Foo;
    // `&mut self` overload called on a value
    foo.method(1_i32);
    // `&self` overload called on a `&mut` reference
    let foo_mut = &mut foo;
    foo_mut.method();
}
