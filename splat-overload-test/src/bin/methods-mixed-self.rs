#![feature(splat, tuple_trait)]
#![allow(incomplete_features)]

use splat_overload::overload;

struct Counter {
    value: i32,
}

// Different arguments for each receiver
overload! {
    impl Counter {
        fn count(&self) -> i32 { self.value }
        fn count(&mut self, x: i32) { self.value += x; }
        fn count(&mut self, x: i32, y: i32) { self.value += x + y; }
    }
}

// The same arguments for both receiver
overload! {
    impl Counter {
        fn receiver_kind(&mut self) -> &'static str { "&mut self" }
        fn receiver_kind(&self) -> &'static str { "&self" }
    }
}

fn main() {
    let mut counter = Counter { value: 0 };

    (&mut counter).count(5i32);
    assert_eq!(counter.count(), 5);
    println!("after count(5): {}", counter.count());

    (&mut counter).count(3i32, 4i32);
    assert_eq!(counter.count(), 12);
    println!("after count(3, 4): {}", counter.count());

    // Following calls reborrow `counter_mut` rather than moving it.
    let counter_mut = &mut counter;
    counter_mut.count(1i32);
    counter_mut.count(2i32);
    // The `&self` overload needs an explicit dereference of `counter_mut`.
    assert_eq!((&*counter_mut).count(), 15);
    assert_eq!((*counter_mut).count(), 15);
    println!("after count(1), count(2): {}", counter.count());

    // Rust would pick the `&self` overload for a value (even if it is mutable).
    assert_eq!(counter.receiver_kind(), "&self");
    assert_eq!((&counter).receiver_kind(), "&self");
    assert_eq!((&mut counter).receiver_kind(), "&mut self");
}
