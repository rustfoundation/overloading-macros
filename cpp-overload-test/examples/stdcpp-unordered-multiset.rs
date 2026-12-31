//! Test C++ [std::unordered_multiset][unordered_multiset] overloads that can't be represented in Rust.
//! Working overloads are in [unordered_multiset.rs].
//!
//! [unordered_multiset]: https://en.cppreference.com/cpp/container/unordered_multiset
//! [unordered_multiset.rs]: https://github.com/rustfoundation/overloading-macros/blob/main/cpp-overload-test/src/stdcpp/unordered_multiset.rs
//!
//! The `cpp!` macro doesn't work here because examples are built separately from `lib.rs`.

#![feature(splat, tuple_trait, c_size_t)]
#![allow(incomplete_features)]

use splat_overload::overload;
use std::ffi::c_void;
use std::marker::PhantomData;

#[expect(dead_code, reason = "Incompatible overloads can't be used")]
struct StdUnorderedMultiset(*mut c_void, PhantomData<T>);

type T = std::ffi::c_int;

/// A fake iterator that borrows the set, like `StdForwardListIter` in `forward_list.rs`.
#[expect(dead_code, reason = "Incompatible overloads can't be used")]
struct StdUnorderedMultisetIter<ItemRef>(*mut c_void, PhantomData<ItemRef>);

// The overload! macro doesn't add lifetimes to return types
overload! {
    impl StdUnorderedMultiset {
        /// ### Incompatibilities
        ///
        /// The iterators borrow the set, hence the generated code needs a lifetime for them,
        /// but the overload! macro doesn't add one.
        fn begin(&self) -> StdUnorderedMultisetIter<&T> where T: Sized {
            todo!()
        }

        fn begin(&mut self) -> StdUnorderedMultisetIter<&mut T> where T: Sized {
            todo!()
        }
    }
}

pub fn main() {}
