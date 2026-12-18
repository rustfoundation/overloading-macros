//! Test that C++ overloads for `std::priority_queue` can be represented in Rust.
//! <https://en.cppreference.com/cpp/container/priority_queue>
//! Failing overloads are in `cpp-overload-test/examples/stdcpp-priority-queue.rs`.

use cpp::cpp;
use splat_overload::overload;
use std::ffi::{c_char, c_size_t, c_void};
use std::marker::PhantomData;

cpp! {{
    #include <queue>
    #include <vector>
    #include <functional>
    #include <ranges>
    #include <cstddef>
}}

/// Workaround for missing generic support in the `overload!` macro.
pub type T = std::ffi::c_int;

/// Wrapper holding a heap-allocated C++ `std::priority_queue<int>` pointer.
#[cfg_attr(not(test), expect(dead_code, reason = "Only used in tests"))]
pub struct StdPriorityQueue(*mut c_void, PhantomData<T>);

pub struct StdLess;

#[cfg_attr(not(test), expect(dead_code, reason = "Only used in tests"))]
#[allow(
    non_upper_case_globals,
    reason = "Triggered by cpp! macro in rust-analyzer"
)]
impl StdPriorityQueue {
    fn as_ptr_or_null(items: &[T]) -> *const T {
        if items.is_empty() {
            std::ptr::null()
        } else {
            items.as_ptr()
        }
    }

    fn default() -> StdPriorityQueue {
        let pq = unsafe {
            cpp!([] -> *mut c_void as "std::priority_queue<int>*" {
                return new std::priority_queue<int>();
            })
        };
        StdPriorityQueue(pq, PhantomData)
    }

    fn from_compare(_compare: &StdLess) -> StdPriorityQueue {
        let pq = unsafe {
            cpp!([] -> *mut c_void as "std::priority_queue<int>*" {
                return new std::priority_queue<int>(std::less<int>());
            })
        };
        StdPriorityQueue(pq, PhantomData)
    }

    fn from_container_copy(_compare: &StdLess, cont: &[T]) -> StdPriorityQueue {
        let len = cont.len();
        let cont: *const T = StdPriorityQueue::as_ptr_or_null(cont);
        let pq = unsafe {
            cpp!([cont as "const int*", len as "size_t"] -> *mut c_void as "std::priority_queue<int>*" {
                const std::vector<int> container(cont, cont + len);
                return new std::priority_queue<int>(std::less<int>(), container);
            })
        };
        StdPriorityQueue(pq, PhantomData)
    }

    fn from_container_move(_compare: &StdLess, cont: Vec<T>) -> StdPriorityQueue {
        let len = cont.len();
        let cont: *const T = StdPriorityQueue::as_ptr_or_null(&cont);
        let pq = unsafe {
            cpp!([cont as "const int*", len as "size_t"] -> *mut c_void as "std::priority_queue<int>*" {
                std::vector<int> container(cont, cont + len);
                return new std::priority_queue<int>(std::less<int>(), std::move(container));
            })
        };
        StdPriorityQueue(pq, PhantomData)
    }

    fn from_slice(items: &[T]) -> StdPriorityQueue {
        let len = items.len();
        let items: *const T = StdPriorityQueue::as_ptr_or_null(items);
        let pq = unsafe {
            cpp!([items as "const int*", len as "size_t"] -> *mut c_void as "std::priority_queue<int>*" {
                return new std::priority_queue<int>(items, items + len);
            })
        };
        StdPriorityQueue(pq, PhantomData)
    }

    fn from_slice_with_compare(items: &[T], _compare: &StdLess) -> StdPriorityQueue {
        let len = items.len();
        let items: *const T = StdPriorityQueue::as_ptr_or_null(items);
        let pq = unsafe {
            cpp!([items as "const int*", len as "size_t"] -> *mut c_void as "std::priority_queue<int>*" {
                return new std::priority_queue<int>(items, items + len, std::less<int>());
            })
        };
        StdPriorityQueue(pq, PhantomData)
    }

    fn from_slice_container_copy(items: &[T], _compare: &StdLess, cont: &[T]) -> StdPriorityQueue {
        let len = items.len();
        let items: *const T = StdPriorityQueue::as_ptr_or_null(items);
        let cont_len = cont.len();
        let cont: *const T = StdPriorityQueue::as_ptr_or_null(cont);
        let pq = unsafe {
            cpp!([items as "const int*", len as "size_t", cont as "const int*", cont_len as "size_t"] -> *mut c_void as "std::priority_queue<int>*" {
                const std::vector<int> container(cont, cont + cont_len);
                return new std::priority_queue<int>(items, items + len, std::less<int>(), container);
            })
        };
        StdPriorityQueue(pq, PhantomData)
    }

    fn from_slice_container_move(
        items: &[T],
        _compare: &StdLess,
        cont: Vec<T>,
    ) -> StdPriorityQueue {
        let len = items.len();
        let items: *const T = StdPriorityQueue::as_ptr_or_null(items);
        let cont_len = cont.len();
        let cont: *const T = StdPriorityQueue::as_ptr_or_null(&cont);
        let pq = unsafe {
            cpp!([items as "const int*", len as "size_t", cont as "const int*", cont_len as "size_t"] -> *mut c_void as "std::priority_queue<int>*" {
                std::vector<int> container(cont, cont + cont_len);
                return new std::priority_queue<int>(items, items + len, std::less<int>(), std::move(container));
            })
        };
        StdPriorityQueue(pq, PhantomData)
    }

    /// ### Limitations
    ///
    /// `overload!` can't take a generic iterator, so callers must cast to `&mut dyn Iterator`.
    /// This stands in for the C++23 `from_range` constructor, whose tag isn't needed in Rust.
    fn from_iter(iter: &mut dyn Iterator<Item = T>) -> StdPriorityQueue {
        let items: Vec<T> = iter.collect();
        let len = items.len();
        let items: *const T = StdPriorityQueue::as_ptr_or_null(&items);
        let pq = unsafe {
            cpp!([items as "const int*", len as "size_t"] -> *mut c_void as "std::priority_queue<int>*" {
                std::vector<int> vec(items, items + len);
                #ifdef __cpp_lib_containers_ranges
                return new std::priority_queue<int>(std::from_range, vec);
                #else
                #error "std::from_range is not available, try using `-std=c++23` or a newer compiler"
                #endif
            })
        };
        StdPriorityQueue(pq, PhantomData)
    }

    fn from_iter_with_compare(
        iter: &mut dyn Iterator<Item = T>,
        _compare: &StdLess,
    ) -> StdPriorityQueue {
        let items: Vec<T> = iter.collect();
        let len = items.len();
        let items: *const T = StdPriorityQueue::as_ptr_or_null(&items);
        let pq = unsafe {
            cpp!([items as "const int*", len as "size_t"] -> *mut c_void as "std::priority_queue<int>*" {
                std::vector<int> vec(items, items + len);
                #ifdef __cpp_lib_containers_ranges
                return new std::priority_queue<int>(std::from_range, vec, std::less<int>());
                #else
                #error "std::from_range is not available, try using `-std=c++23` or a newer compiler"
                #endif
            })
        };
        StdPriorityQueue(pq, PhantomData)
    }

    fn copy_from(other: &StdPriorityQueue) -> StdPriorityQueue {
        let other = other.0 as *const c_void;
        let pq = unsafe {
            cpp!([other as "const std::priority_queue<int>*"] -> *mut c_void as "std::priority_queue<int>*" {
                return new std::priority_queue<int>(*other);
            })
        };
        StdPriorityQueue(pq, PhantomData)
    }

    fn move_from(other: &mut StdPriorityQueue) -> StdPriorityQueue {
        let other: *mut c_void = other.0;
        let pq = unsafe {
            cpp!([other as "std::priority_queue<int>*"] -> *mut c_void as "std::priority_queue<int>*" {
                return new std::priority_queue<int>(std::move(*other));
            })
        };
        StdPriorityQueue(pq, PhantomData)
    }

    fn push_copy(&mut self, value: &T) {
        let slf: *mut c_void = self.0;
        let value = *value;
        unsafe {
            cpp!([slf as "std::priority_queue<int>*", value as "int"] {
                slf->push(value);
            })
        }
    }

    fn push_move(&mut self, value: T) {
        let slf: *mut c_void = self.0;
        unsafe {
            cpp!([slf as "std::priority_queue<int>*", value as "int"] {
                slf->push(std::move(value));
            })
        }
    }

    fn emplace_default(&mut self) {
        let slf: *mut c_void = self.0;
        unsafe {
            cpp!([slf as "std::priority_queue<int>*"] {
                slf->emplace();
            })
        }
    }

    fn emplace_value(&mut self, value: T) {
        let slf: *mut c_void = self.0;
        unsafe {
            cpp!([slf as "std::priority_queue<int>*", value as "int"] {
                slf->emplace(value);
            })
        }
    }

    fn top_const(&self) -> Option<&T> {
        let slf = self.0 as *const c_void;
        unsafe {
            cpp!([slf as "const std::priority_queue<int>*"] -> Option<&T> as "const int*" {
                if (slf->empty()) {
                    return nullptr;
                } else {
                    return &slf->top();
                }
            })
        }
    }

    fn pop_top(&mut self) {
        let slf: *mut c_void = self.0;
        unsafe {
            cpp!([slf as "std::priority_queue<int>*"] {
                if (!slf->empty()) {
                    slf->pop();
                }
            })
        }
    }

    fn len(&self) -> c_size_t {
        let slf = self.0 as *const c_void;
        unsafe {
            cpp!([slf as "const std::priority_queue<int>*"] -> c_size_t as "size_t" {
                return slf->size();
            })
        }
    }

    fn is_empty(&self) -> bool {
        let slf = self.0 as *const c_void;
        let empty = unsafe {
            cpp!([slf as "const std::priority_queue<int>*"] -> c_char as "char" {
                return slf->empty();
            })
        };
        empty != 0
    }
}

overload! {
    impl StdPriorityQueue {
        pub fn new() -> StdPriorityQueue {
            StdPriorityQueue::default()
        }

        pub fn new(compare: &StdLess) -> StdPriorityQueue {
            StdPriorityQueue::from_compare(compare)
        }

        pub fn new(compare: &StdLess, cont: &[T]) -> StdPriorityQueue {
            StdPriorityQueue::from_container_copy(compare, cont)
        }

        pub fn new(compare: &StdLess, cont: Vec<T>) -> StdPriorityQueue {
            StdPriorityQueue::from_container_move(compare, cont)
        }

        pub fn new(items: &[T]) -> StdPriorityQueue {
            StdPriorityQueue::from_slice(items)
        }

        pub fn new(items: &[T], compare: &StdLess) -> StdPriorityQueue {
            StdPriorityQueue::from_slice_with_compare(items, compare)
        }

        pub fn new(items: &[T], compare: &StdLess, cont: &[T]) -> StdPriorityQueue {
            StdPriorityQueue::from_slice_container_copy(items, compare, cont)
        }

        pub fn new(items: &[T], compare: &StdLess, cont: Vec<T>) -> StdPriorityQueue {
            StdPriorityQueue::from_slice_container_move(items, compare, cont)
        }

        pub fn new(iter: &mut dyn Iterator<Item = T>) -> StdPriorityQueue {
            StdPriorityQueue::from_iter(iter)
        }

        pub fn new(iter: &mut dyn Iterator<Item = T>, compare: &StdLess) -> StdPriorityQueue {
            StdPriorityQueue::from_iter_with_compare(iter, compare)
        }

        pub fn new(other: &StdPriorityQueue) -> StdPriorityQueue {
            StdPriorityQueue::copy_from(other)
        }

        pub fn new(other: &mut StdPriorityQueue) -> StdPriorityQueue {
            StdPriorityQueue::move_from(other)
        }
    }
}

overload! {
    impl StdPriorityQueue {
        pub fn push(&mut self, value: T) {
            self.push_move(value)
        }

        pub fn push(&mut self, value: &T) {
            self.push_copy(value)
        }
    }
}

overload! {
    impl StdPriorityQueue {
        /// ### Limitations
        ///
        /// `self` is ignored when picking overloads, the macro only looks at the other arguments.
        /// `int` has the clash: C++ emplace on an int queue accepts long and long long, and both become i64.
        /// `emplace` adds no clash of its own, because its overloads come straight from the item type's constructors.
        /// Where it breaks: Any item type where two different C++ constructor params collapse to the same Rust type.
        /// Where it's fine: Item types whose constructors all map to distinct Rust types.
        /// This wrapper only avoids the clash because it wraps just emplace() and emplace(int).
        pub fn emplace(&mut self) {
            self.emplace_default()
        }

        pub fn emplace(&mut self, value: T) {
            self.emplace_value(value)
        }
    }
}

#[test]
pub fn test_priority_queue() {
    let default_pq = StdPriorityQueue::new();
    assert!(default_pq.is_empty());
    assert_eq!(default_pq.len(), 0);
    assert_eq!(default_pq.top_const(), None);

    let from_compare = StdPriorityQueue::new(&StdLess);
    assert!(from_compare.is_empty());

    let from_container_copy = StdPriorityQueue::new(&StdLess, [3, 1, 4].as_slice());
    assert_eq!(from_container_copy.top_const(), Some(&4));
    assert_eq!(from_container_copy.len(), 3);
    let from_empty_container_copy = StdPriorityQueue::new(&StdLess, [].as_slice());
    assert!(from_empty_container_copy.is_empty());

    let from_container_move = StdPriorityQueue::new(&StdLess, vec![3, 1, 4]);
    assert_eq!(from_container_move.top_const(), Some(&4));
    assert_eq!(from_container_move.len(), 3);
    let from_empty_container_move = StdPriorityQueue::new(&StdLess, Vec::new());
    assert!(from_empty_container_move.is_empty());

    let from_slice: StdPriorityQueue = StdPriorityQueue::new([3, 1, 4, 1, 5].as_slice());
    assert_eq!(from_slice.top_const(), Some(&5));
    assert_eq!(from_slice.len(), 5);
    let from_empty_slice = StdPriorityQueue::new([].as_slice());
    assert!(from_empty_slice.is_empty());

    let from_slice_with_compare = StdPriorityQueue::new([3, 1, 4].as_slice(), &StdLess);
    assert_eq!(from_slice_with_compare.top_const(), Some(&4));
    let from_empty_slice_with_compare = StdPriorityQueue::new([].as_slice(), &StdLess);
    assert!(from_empty_slice_with_compare.is_empty());

    let from_slice_container_copy =
        StdPriorityQueue::new([5, 2].as_slice(), &StdLess, [9, 1].as_slice());
    assert_eq!(from_slice_container_copy.top_const(), Some(&9));
    assert_eq!(from_slice_container_copy.len(), 4);
    let from_empty_slice_container_copy =
        StdPriorityQueue::new([].as_slice(), &StdLess, [].as_slice());
    assert!(from_empty_slice_container_copy.is_empty());

    let from_slice_container_move = StdPriorityQueue::new([5, 2].as_slice(), &StdLess, vec![9, 1]);
    assert_eq!(from_slice_container_move.top_const(), Some(&9));
    assert_eq!(from_slice_container_move.len(), 4);
    let from_empty_slice_container_move =
        StdPriorityQueue::new([].as_slice(), &StdLess, Vec::new());
    assert!(from_empty_slice_container_move.is_empty());

    let mut iter: std::array::IntoIter<T, 3> = [10, 20, 30].into_iter();
    let from_iter = StdPriorityQueue::new(&mut iter as &mut dyn Iterator<Item = _>);
    assert_eq!(from_iter.top_const(), Some(&30));
    let mut empty_iter: std::array::IntoIter<T, 0> = [].into_iter();
    let from_empty_iter = StdPriorityQueue::new(&mut empty_iter as &mut dyn Iterator<Item = _>);
    assert!(from_empty_iter.is_empty());

    let mut compare_iter: std::array::IntoIter<T, 3> = [10, 20, 30].into_iter();
    let from_iter_with_compare =
        StdPriorityQueue::new(&mut compare_iter as &mut dyn Iterator<Item = _>, &StdLess);
    assert_eq!(from_iter_with_compare.top_const(), Some(&30));
    let mut empty_compare_iter: std::array::IntoIter<T, 0> = [].into_iter();
    let from_empty_iter_with_compare = StdPriorityQueue::new(
        &mut empty_compare_iter as &mut dyn Iterator<Item = _>,
        &StdLess,
    );
    assert!(from_empty_iter_with_compare.is_empty());

    let ref_clone = StdPriorityQueue::new(&from_slice);
    assert_eq!(ref_clone.top_const(), Some(&5));
    assert_eq!(ref_clone.len(), 5);
    assert_eq!(from_slice.len(), 5);

    let mut moveable = StdPriorityQueue::new([7, 8, 9].as_slice());
    let moved = StdPriorityQueue::new(&mut moveable);
    assert_eq!(moved.top_const(), Some(&9));
    assert!(moveable.is_empty());

    let mut push_pq = StdPriorityQueue::new();
    push_pq.push(42);
    assert_eq!(push_pq.top_const(), Some(&42));
    push_pq.push(100);
    assert_eq!(push_pq.top_const(), Some(&100));
    push_pq.push(7);
    assert_eq!(push_pq.top_const(), Some(&100));

    let val = 200;
    push_pq.push(&val);
    assert_eq!(push_pq.top_const(), Some(&200));

    // ### Ergonomics
    //
    // `emplace()` with no arguments silently inserts a default value (0 for `int`).
    let mut emplace_pq = StdPriorityQueue::new();
    emplace_pq.emplace();
    assert_eq!(emplace_pq.top_const(), Some(&0));
    emplace_pq.emplace(7);
    assert_eq!(emplace_pq.top_const(), Some(&7));
    assert_eq!(emplace_pq.len(), 2);

    let mut pop_pq = StdPriorityQueue::new([1, 5, 3].as_slice());
    assert_eq!(pop_pq.top_const(), Some(&5));
    pop_pq.pop_top();
    assert_eq!(pop_pq.top_const(), Some(&3));
    pop_pq.pop_top();
    assert_eq!(pop_pq.top_const(), Some(&1));
    pop_pq.pop_top();
    assert!(pop_pq.is_empty());
}
