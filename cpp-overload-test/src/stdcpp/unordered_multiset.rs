//! Test that C++ overloads for [std::unordered_multiset][unordered_multiset] can be successfully represented in Rust.
//!
//! [unordered_multiset]: https://en.cppreference.com/cpp/container/unordered_multiset

use cpp::cpp;
use splat_overload::overload;
use std::ffi::{c_char, c_size_t, c_void};
use std::marker::PhantomData;

// C++ header includes
cpp! {{
    #include <unordered_set>
    #include <vector>
    #include <cstddef>
}}

/// A wrapper struct to hold the returned C++ `std::unordered_multiset<int>` pointer.
///
/// ### Limitations
///
/// This struct and the impl should be fully generic over the set type.
/// FIXME: make the `overload!` macro support generics.
#[cfg_attr(not(test), expect(dead_code, reason = "Only used in tests"))]
pub struct StdUnorderedMultiset(*mut c_void, PhantomData<T>);

/// Workaround for missing generic support in the `overload!` macro.
///
/// The `overload!` macro does not support generics, so the implementation is hardcoded to `int` type.
pub type T = std::ffi::c_int;

#[cfg_attr(not(test), expect(dead_code, reason = "Only used in tests"))]
#[allow(
    non_upper_case_globals,
    reason = "Triggered by cpp! macro in rust-analyzer"
)]
impl StdUnorderedMultiset {
    fn default() -> StdUnorderedMultiset {
        let set = unsafe {
            cpp!([] -> *mut c_void as "std::unordered_multiset<int>*" {
                return new std::unordered_multiset<int>();
            })
        };
        StdUnorderedMultiset(set, PhantomData)
    }

    fn from_bucket_count(bucket_count: c_size_t) -> StdUnorderedMultiset {
        let set = unsafe {
            cpp!([bucket_count as "size_t"] -> *mut c_void as "std::unordered_multiset<int>*" {
                return new std::unordered_multiset<int>(bucket_count);
            })
        };
        StdUnorderedMultiset(set, PhantomData)
    }

    fn copy_from(other: &StdUnorderedMultiset) -> StdUnorderedMultiset {
        let other_ptr = other.0 as *const c_void;
        let set = unsafe {
            cpp!([other_ptr as "const std::unordered_multiset<int>*"] -> *mut c_void as "std::unordered_multiset<int>*" {
                return new std::unordered_multiset<int>(*other_ptr);
            })
        };
        StdUnorderedMultiset(set, PhantomData)
    }

    fn from_slice(items: &[T]) -> StdUnorderedMultiset {
        let len = items.len();
        let items: *const T = items.as_ptr();
        let set = unsafe {
            cpp!([items as "const int*", len as "size_t"] -> *mut c_void as "std::unordered_multiset<int>*" {
                return new std::unordered_multiset<int>(items, items + len);
            })
        };
        StdUnorderedMultiset(set, PhantomData)
    }

    fn from_initializer_list_2(a: T, b: T) -> StdUnorderedMultiset {
        let set = unsafe {
            cpp!([a as "int", b as "int"] -> *mut c_void as "std::unordered_multiset<int>*" {
                return new std::unordered_multiset<int>{ a, b };
            })
        };
        StdUnorderedMultiset(set, PhantomData)
    }

    fn insert_value(&mut self, value: T) {
        let slf: *mut c_void = self.0;
        unsafe {
            cpp!([slf as "std::unordered_multiset<int>*", value as "int"] {
                slf->insert(value);
            })
        }
    }

    fn insert_range(&mut self, items: &[T]) {
        let slf: *mut c_void = self.0;
        let len = items.len();
        let items: *const T = items.as_ptr();
        unsafe {
            cpp!([slf as "std::unordered_multiset<int>*", items as "const int*", len as "size_t"] {
                slf->insert(items, items + len);
            })
        }
    }

    fn insert_initializer_list_2(&mut self, a: T, b: T) {
        let slf: *mut c_void = self.0;
        unsafe {
            cpp!([slf as "std::unordered_multiset<int>*", a as "int", b as "int"] {
                slf->insert({ a, b });
            })
        }
    }

    fn insert_with_hint(&mut self, hint: c_size_t, value: T) {
        let slf: *mut c_void = self.0;
        unsafe {
            cpp!([slf as "std::unordered_multiset<int>*", hint as "size_t", value as "int"] {
                auto it = slf->begin();
                std::advance(it, hint);
                slf->insert(it, value);
            })
        }
    }

    fn count(&self, value: T) -> c_size_t {
        let slf = self.0 as *const c_void;
        unsafe {
            cpp!([slf as "const std::unordered_multiset<int>*", value as "int"] -> c_size_t as "size_t" {
                return slf->count(value);
            })
        }
    }

    fn is_empty(&self) -> bool {
        let slf = self.0 as *const c_void;
        let empty = unsafe {
            cpp!([slf as "const std::unordered_multiset<int>*"] -> c_char as "char" {
                return slf->empty();
            })
        };
        empty != 0
    }
}

overload! {
    impl StdUnorderedMultiset {
        /// Construct an empty set.
        ///
        /// ### Limitations
        ///
        /// The `overload!` macro does not support generics, so the implementation is hardcoded to `int` type.
        pub fn new() -> StdUnorderedMultiset {
            StdUnorderedMultiset::default()
        }

        /// Construct a set with at least `bucket_count` buckets.
        ///
        /// ### Limitations
        ///
        /// Rust doesn't have default function arguments. In C++, this constructor accepts
        /// optional hash and key_equal arguments with default values. In Rust, each argument
        /// combination would require a separate overload, which becomes unwieldy.
        pub fn new(bucket_count: c_size_t) -> StdUnorderedMultiset {
            StdUnorderedMultiset::from_bucket_count(bucket_count)
        }

        /// Construct a set with at least `bucket_count` buckets and a custom hash function.
        ///
        /// FIXME: This overload can be implemented using the same pattern as BinaryPredicateRust
        /// in forward_list. The C++ function type needs to be declared in a cpp! block.
        pub fn new(_bucket_count: c_size_t, _hash_fn: extern "C" fn(&T) -> c_size_t) -> StdUnorderedMultiset {
            todo!()
        }

        /// Construct a set with at least `bucket_count` buckets and a custom key equality function.
        ///
        /// FIXME: This overload can be implemented using the same pattern as BinaryPredicateRust
        /// in forward_list. The C++ function type needs to be declared in a cpp! block.
        pub fn new(_bucket_count: c_size_t, _key_equal: extern "C" fn(&T, &T) -> bool) -> StdUnorderedMultiset {
            todo!()
        }

        /// Construct a set by copying from another set.
        pub fn new(other: &StdUnorderedMultiset) -> StdUnorderedMultiset {
            StdUnorderedMultiset::copy_from(other)
        }

        /// Construct a set by copying items from a slice.
        ///
        /// ### Ergonomics
        ///
        /// The `as_slice()` call is required to match the slice overload, as arrays don't automatically coerce.
        pub fn new(items: &[T]) -> StdUnorderedMultiset {
            StdUnorderedMultiset::from_slice(items)
        }

        /// Construct a set from an initializer list.
        ///
        /// ### Ergonomics
        ///
        /// Initializer list overloads require separate functions for each argument count, which is not ergonomic.
        pub fn new(a: T, b: T) -> StdUnorderedMultiset {
            StdUnorderedMultiset::from_initializer_list_2(a, b)
        }
    }
}

overload! {
    impl StdUnorderedMultiset {
        /// Insert a single value into the set.
        pub fn insert(&mut self, value: T) {
            self.insert_value(value)
        }

        /// Insert a range of values from a slice into the set.
        ///
        /// ### Ergonomics
        ///
        /// The `as_slice()` call is required to match the slice overload, as arrays don't automatically coerce.
        pub fn insert(&mut self, items: &[T]) {
            self.insert_range(items)
        }

        /// Insert values from an initializer list.
        ///
        /// ### Ergonomics
        ///
        /// Initializer list overloads require separate functions for each argument count, which is not ergonomic.
        pub fn insert(&mut self, a: T, b: T) {
            self.insert_initializer_list_2(a, b)
        }

        /// Insert a value with a position hint.
        pub fn insert(&mut self, hint: c_size_t, value: T) {
            self.insert_with_hint(hint, value)
        }
    }
}

#[test]
pub fn test_unordered_multiset() {
    let default_set = StdUnorderedMultiset::new();
    assert!(default_set.is_empty());

    let from_slice = StdUnorderedMultiset::new([1, 2, 3].as_slice());
    assert_eq!(from_slice.count(1), 1);

    let from_bucket_count = StdUnorderedMultiset::new(10 as c_size_t);
    assert!(from_bucket_count.is_empty());

    let from_initializer_list = StdUnorderedMultiset::new(2, 1);
    assert_eq!(from_initializer_list.count(2), 1);

    let empty_set = StdUnorderedMultiset::new();
    let copied = StdUnorderedMultiset::new(&empty_set);
    assert!(copied.is_empty());

    let mut insert_set = StdUnorderedMultiset::new();
    insert_set.insert(42);
    assert_eq!(insert_set.count(42), 1);

    let mut insert_set = StdUnorderedMultiset::new();
    insert_set.insert([1, 2, 3].as_slice());
    assert_eq!(insert_set.count(1), 1);

    let mut insert_init = StdUnorderedMultiset::new();
    insert_init.insert(5, 10);
    assert_eq!(insert_init.count(5), 1);

    let mut insert_hint = StdUnorderedMultiset::new();
    insert_hint.insert(0 as c_size_t, 7);
    assert_eq!(insert_hint.count(7), 1);
}
