# C++ Overloads in Rust: Experimental Outcomes

_**This document is an initial, partially reviewed draft**_

This table shows how well C++ standard library overloads can be represented in Rust.

These outcomes are based on the current state of the experimental `splat` compiler feature and
overloading macro: they are not Rust language design decisions.

See the Limitations section below the table for more details.

_Key:_<br/>
⛔ Conflicting Overloads<br/>
🦀 Rust Compiler Limitations<br/>
⚙️ Overload Macro Limitations<br/>
🌗 Partial Support or Poor Ergonomics<br/>
✅ Works in Rust<br/>
？ Needs Analysis<br/>
_blank_ No C++ Overloads<br/>

| C++ Standard Library Class | Constructors | Accessors   | Modifiers  | Transforms |
| :------------------------- | :----------- | :---------- | :--------- | :--------- |
| _Free Functions_           | Constructors | Accessors   | Modifiers  | Transforms |
| TODO                       |              | ？          | ？         | ？         |
| _Non-Template Classes_     | Constructors | Accessors   | Modifiers  | Transforms |
| TODO                       | ？           | ？          | ？         | ？         |
| _Template Classes_         | Constructors | Accessors   | Modifiers  | Transforms |
| [array]                    | 🌗⛔⚙️[^ac]  | 🌗⚙️[^aa]   |            |            |
| [forward_list]             | ✅           | 🌗⚙️[^1]    | 🌗⚙️？[^2] | ✅         |
| [hash]                     | ✅           | ✅          |            |            |
| [list]                     | ✅           | 🌗⚙️[^la]   | 🌗[^lm]    | ✅         |
| [multimap]                 | ✅           | 🌗⚙️？[^ma] | 🌗？[^mm]  |            |
| [priority_queue]           | ✅           |             | ✅         |            |
| [stack]                    | ✅           | ⚙️[^6]      | ？         |            |
| [time_point]               | ✅           | ✅          |            | ✅         |
| [u32string_view]           | 🌗⚙️⛔[^uc]  | 🌗[^ua]     |            |            |
| [unordered_map]            | ✅           | 🌗⚙️[^5]    | 🌗⚙️       |            |
| [unordered_multiset]       | ✅           | ✅⚙️[^3]    | ✅         | ？[^4]     |
| [vector]                   | 🌗⛔[^7]     | ⚙️？[^8]    | 🌗？[^9]   | ？[^10]    |

Constructors: Create an instance of the class, called as `Class::Class(...)`<br/>
Accessors: Get information about the class, called as `instance->get(...)`<br/>
Modifiers: Add or change the items in a list class, called as `instance->put(...)`<br/>
Transforms: Rearrange the items in a list class, called as `instance->sort(...)`<br/>

[array]: https://github.com/rustfoundation/overloading-macros/blob/main/cpp-overload-test/src/stdcpp/array.rs
[forward_list]: https://github.com/rustfoundation/overloading-macros/blob/main/cpp-overload-test/src/stdcpp/forward_list.rs
[hash]: https://github.com/rustfoundation/overloading-macros/blob/main/cpp-overload-test/src/stdcpp/hash.rs
[list]: https://github.com/rustfoundation/overloading-macros/blob/main/cpp-overload-test/src/stdcpp/list.rs
[stdcpp-list.rs]: https://github.com/rustfoundation/overloading-macros/blob/main/cpp-overload-test/examples/stdcpp-list.rs
[multimap]: https://github.com/rustfoundation/overloading-macros/blob/main/cpp-overload-test/src/stdcpp/multimap.rs
[priority_queue]: https://github.com/rustfoundation/overloading-macros/blob/main/cpp-overload-test/src/stdcpp/priority_queue.rs
[stack]: https://github.com/rustfoundation/overloading-macros/blob/main/cpp-overload-test/src/stdcpp/stack.rs
[time_point]: https://github.com/rustfoundation/overloading-macros/blob/main/cpp-overload-test/src/stdcpp/time_point.rs
[u32string_view]: https://github.com/rustfoundation/overloading-macros/blob/main/cpp-overload-test/src/stdcpp/u32string_view.rs
[unordered_map]: https://github.com/rustfoundation/overloading-macros/blob/main/cpp-overload-test/src/stdcpp/unordered_map.rs
[unordered_multiset]: https://github.com/rustfoundation/overloading-macros/blob/main/cpp-overload-test/src/stdcpp/unordered_multiset.rs
[vector]: cpp-overload-test/src/stdcpp/vector.rs
[vector-failures]: cpp-overload-test/examples/stdcpp-vector.rs
[vector-diagnostics]: cpp-overload-test/examples/stdcpp-vector.stderr

[^ac]:
    A wrapper type must be provided for each array size, since the macro fails to retain const
    generics. As both C++ default-initialisation and value-initialisation take no arguments, only
    value-initialisation is supported.

[^aa]:
    The Rust `get` takes the index as a tag type argument, with one overload for each index.
    The overloads that return a reference require `'static` lifetimes, since the macro eliminates
    lifetimes. `at`, `front`, and the other accessors which differ only in being `const` cannot
    overload on `self`.

[^1]: Rust and C++ iterators have different semantics, using adapter types is an ergonomic workaround.

[^2]: `insert_after` and `splice_after` still need to be analysed.

[^la]: `front`/`back` have the same `&self`/`&mut self` problem as `forward_list`, see the failing `back` overload in [stdcpp-list.rs].

[^lm]: `insert`, `erase` and `splice` all work, but iterator positions can't borrow the list (otherwise you couldn't insert while holding one), so Rust can't check that an iterator belongs to the list it's used on.

[^ma]: `lower_bound`, `upper_bound`, `equal_range` and `at` still need to be analysed.

[^mm]: `erase(key)` and `erase(pos)` conflict unless the iterator is a distinct type. `emplace` and `extract` still need to be analysed.

[^3]: The overload macro can't overload on `&self` vs `&mut self`, which limits representing some accessor overloads.

[^4]: `extract`, `merge`, and `erase_if` still need analysis. These are C++17/C++20 node handle and non-member function overloads.

[^5]: `find` and `max_load_factor` use associated functions instead of methods due to macro limitations with `&self` vs `&mut self`.

[^uc]: All six constructors are wrapped, but iterator/range templates require concrete Rust types; views are limited to `'static` data, and the iterator-pair/pointer-count signature conflict requires a workaround (see example file).

[^ua]: `compare`, `find`, and `starts_with` are wrapped; C++ default arguments and null-terminated strings require ergonomic workarounds, while some equivalent overloads were skipped under the 'Equivalences & Supersets' rule.

[^6]: `top` overloads differ only by `const` (`T& top()` and `const T& top() const`) , `&self` vs `&mut self` in Rust, which the overload macro can't represent.

[^7]:
    Constructor families work together for `T = c_int`, excluding allocator variants.
    Initializer-list input is limited to one, two, or three elements; `from_range` uses a
    buffered Rust iterator and C++ span. With `T = c_size_t`, the translated one- and
    two-element initializer-list signatures conflict with count and fill constructors.
    These are Rust translation conflicts, not conflicting C++ signatures; see the
    [failing example][vector-failures] and [compiler diagnostics][vector-diagnostics].

[^8]:
    The tested `front(&self)` / `front(&mut self)` pair is rejected by the macro's
    receiver restriction. Other accessor overloads were not independently tested.
    Separate method names are a workaround; see [vector failures][vector-failures].

[^9]:
    Both `resize` overloads and both `erase` overloads pass tests. `erase` adapts C++
    iterator arguments and results into checked indices. Other modifier overload sets,
    including `insert`, still need analysis.

[^10]: Vector transforms have not been analysed; this does not assert an absence of overloads.

## Limitations

This section summarises common issues discovered during the analysis, and documents less
interesting overloads that were skipped.

### Typical Overload Conflicts

Overload macro missing functionality:

- methods that only differ by `self` type, for example `get(&self) -> &T` and
  `get(&mut self) -> &mut T`
  - this can be worked around using associated functions, but the ergonomics suffer
- Generic types:
  - this makes representing C++ templated types with generic Rust types impossible
  - const generics are also omitted, so the size `N` in `std::array<T, N>` and the index `I` in
    `std::get<I>` cannot be generic
  - doesn't support `impl Iterator` or `where I: Iterator` as arguments, but supports
    `&dyn Iterator` (which is less ergonomic)
- Lifetimes:
  - generic lifetimes aren't supported
  - when the input method has elided lifetimes, the generated code doesn't add lifetimes where
    needed

### Ergonomics

Some overloads are confusing or hard to use, so we might not want to represent them in Rust:

- `get(&self) -> &T` and `get(&mut self) -> &mut T` is a subtle difference, typical Rust APIs use
  `get` and `get_mut` instead
- in generic list overloads, `new(count: usize)` and `new(item: T)` are easily confused if `T` is
  an integer (and they conflict if `T` is `usize`, which means it can't be fully generic)
  - this can be resolved by skipping overloads for initializer lists
- `&dyn Iterator` overloads require a type cast
  - this could be resolved with improvements to the macro, or with an iterator adapter type
- since C++ move constructors leave the source object in a valid state, the Rust overload takes
  `&mut` rather than taking the value, something that Rust users do not expect from a move

Type inference doesn't work on some overloads: this is likely a macro or compiler experiment limitation.

Some C++ overloads [use a tag argument][cpp-tag-arg] for [overload disambiguation][cpp-tag-type],
a strategy which could be adopted in Rust APIs. But in some cases, the Rust overload
[might not need disambiguation][rust-no-disambig].

[cpp-tag-arg]: https://en.cppreference.com/cpp/container/forward_list/forward_list
[cpp-tag-type]: https://en.cppreference.com/cpp/ranges/from_range
[rust-no-disambig]: https://github.com/rustfoundation/overloading-macros/blob/52c3f3aa5e4e6f11d71d2d832fce733f00d0b087/cpp-overload-test/src/stdcpp/forward_list.rs#L89

### Scope

Some overloads have been ignored or minimised in this analysis.

These overloads are less interesting:

- overloaded operators: already available in stable Rust
- overloads with an allocator argument, or that only differ by noexcept: not an interesting
  difference
- overloads that only differ by `const`/non-`const`, `&`/`&&` (lvalue/rvalue) in C++, or
  `&`/`&mut` in Rust

These overloads have no equivalent in Rust:

- assignment functions, assignment operators, and `swap`: there is no "type move method" in Rust
  (it uses `memcpy` for assignment/swaps)
- legacy iterator pointer-like methods for various positions (`before_begin`/`begin`/`end`)
- initializer list methods: these are also a common source of overload conflicts for C++ templated
  lists
- the cases in which C++ selects overloads based on syntax rather than on the argument types, for
  example the default-initialisation of `std::array` (`std::array<int, 3> a;`) and
  value-initialisation (`a{}`)
- class template argument deduction (CTAD), which determines a template argument such as `N` from
  the constructor arguments

#### Equivalences & Supersets

When the same overloaded functions are available on different classes, we only analyse the overload
on one of those classes.

When one overloaded function takes the same argument sets (or a subset of the argument set) of
another overloaded function, we only analyse one of the argument sets. For example,
`unique()`/`unique(predicate)` and `sort()`/`sort(predicate)`.

In some cases, we focus on the most "difficult" overload in a category, and skip the rest.
