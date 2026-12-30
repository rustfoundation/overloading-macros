//! A [Rust Foundation *experiment*](https://rustfoundation.org/media/experimenting-with-function-overloading-in-rust-why-it-matters/)
//! in ergonomic function overloading in Rust. Technical details for the current stage of the
//! experiment can be found
//! [on the Inside Rust blog](https://blog.rust-lang.org/inside-rust/2026/08/19/overloading-experiment/).
//!
//! The `overload!` macro improves the ergonomics of the
//! [`splat` Rust language experiment](https://github.com/rust-lang/rust/issues/153629), by
//! allowing functions to be declared as an overload set. This requires a recent nightly Rust
//! compiler.
//!
//! # Example
//!
//! The macro supports methods with return values:
//! ```rust
//! #![feature(splat, tuple_trait)]
//! #![allow(incomplete_features)]
//! # #[macro_use] extern crate splat_overload;
//! use splat_overload::overload;
//! struct Calculator;
//! overload! {
//!     impl Calculator {
//!         fn compute(&self, x: i32) -> i32 { x * 2 }
//!         fn compute(&self, x: i32, y: i32) -> i32 { x + y }
//!     }
//! }
//! # fn main() {
//! let calc = Calculator;
//! assert_eq!(calc.compute(21), 42);
//! assert_eq!(calc.compute(10, 32), 42);
//! # }
//! ```
//!
//! And free functions:
//! ```rust
//! #![feature(splat, tuple_trait)]
//! #![allow(incomplete_features)]
//! # #[macro_use] extern crate splat_overload;
//! use splat_overload::overload;
//! overload! {
//!     fn compute(x: i32) -> i32 { x * 2 }
//!     fn compute(x: i32, y: i32) -> i32 { x + y }
//! }
//! # fn main() {
//! assert_eq!(compute(21), 42);
//! assert_eq!(compute(10, 32), 42);
//! # }
//! ```
//!
//! ### Generated Code
//!
//! FIXME: summarize or link to the templates we're trying to generate, see ticket #91.
//!
//! Detailed macro output is available in `*.macro-rs` files in this repository.

// This should be stabilized soon (#166361), if it takes a long time, there are
// alternative character-based APIs that are already riding the release train.
#![feature(word_to_titlecase)]
#![allow(unstable_features)]
// We don't want panics in our macro code.
#![deny(
    // Return partial/wrong macro output with a compile_error!(), instead of a panicking and
    // returning no macro output.
    clippy::panic,
    // This is ok to use during development, but shouldn't be merged into the main branch.
    clippy::unimplemented,
    // Use expect!() or unreachable!() instead, with a reason why a panic can never happen.
    clippy::unwrap_used
)]

use std::fmt;

use proc_macro::TokenStream;
use quote::{ToTokens, quote};
use syn::{
    FnArg, Ident, ImplItem, Index, Item, ItemFn, ItemImpl, Pat, Result, ReturnType, Token, Type,
    parse::{Parse, ParseStream},
    parse_macro_input,
    spanned::Spanned,
};

enum OverloadInput {
    /// A list of free functions
    Functions(Vec<ItemFn>),
    /// A list of methods or associated functions, with the impl (Self) type.
    /// FIXME: this should be refactored into separate Method and AssociatedFn variants
    Methods {
        /// The impl (Self) type.
        self_ty: Ident,
        functions: Vec<ItemFn>,
    },
}

/// Checks that all the overloaded functions have the same name.
/// Returns `TokenStream` error(s) with the span(s) of the mismatching names.
fn check_overload_names(
    functions: &[ItemFn],
) -> (&proc_macro2::Ident, Vec<proc_macro2::TokenStream>) {
    let first_fn_name = &functions[0].sig.ident;
    for func in functions {
        if &func.sig.ident != first_fn_name {
            return (
                first_fn_name,
                // FIXME: should every different name add another error to the vector?
                vec![
                    syn::Error::new(
                        func.sig.ident.span(),
                        format!(
                            "all overloads must have the same name, got '{}' and '{}'",
                            first_fn_name, func.sig.ident,
                        ),
                    )
                    .to_compile_error(),
                ],
            );
        }
    }

    (first_fn_name, Vec::new())
}

/// Checks that all the overloaded functions have the same receiver kind, or a mix of `&self` and
/// `&mut self`.
/// Returns `TokenStream` error(s) with the span(s) of the mismatching receiver kinds.
fn check_overload_receiver_kind(
    functions: &[ItemFn],
) -> (ReceiverKind, Vec<proc_macro2::TokenStream>) {
    let first_receiver = ReceiverKind::from_args(&functions[0].sig.inputs.first());
    let mut receiver_kind = first_receiver;
    for func in functions {
        let next_receiver = ReceiverKind::from_args(&func.sig.inputs.first());
        if matches!(
            (first_receiver, next_receiver),
            (ReceiverKind::Ref, ReceiverKind::RefMut) | (ReceiverKind::RefMut, ReceiverKind::Ref)
        ) {
            receiver_kind = ReceiverKind::MixedRefs;
        } else if next_receiver != first_receiver {
            return (
                receiver_kind,
                vec![
                    syn::Error::new(
                        func.sig.ident.span(),
                        format!(
                            "all overloads must have the same receiver kind \
                            (self, no receiver, or any mix of &self and &mut self), \
                            got '{}: {:?}' and '{}: {:?}'",
                            functions[0].sig.ident, first_receiver, func.sig.ident, next_receiver,
                        ),
                    )
                    .to_compile_error(),
                ],
            );
        }
    }

    (receiver_kind, Vec::new())
}

/// Checks that all the overloaded functions are either `unsafe` or safe, and returns the `unsafe`
/// qualifier if they have one.
///
/// All the overloads are dispatched through a single function, which can only be safe or unsafe.
/// A safe dispatch function would let safe code call the unsafe overloads.
///
/// Returns `TokenStream` error(s) with the span(s) of mismatching safeties.
///
/// FIXME: mixed safe and unsafe overloads can't be supported using the trait-on-receiver-wrapper
/// strategy, because trait method impls can't differ in safety. An ergonomic solution will likely
/// require compiler support.
fn check_overload_unsafety(
    functions: &[ItemFn],
) -> (Option<Token![unsafe]>, Vec<proc_macro2::TokenStream>) {
    let first_unsafety = functions[0].sig.unsafety;
    for func in functions {
        // FIXME: most functions are safe by default, but in an `unsafe extern` block, the default
        // is `unsafe`, and `safe` needs to be specified explicitly. See bug #101.
        // For now, we are assuming that `unsafe` is the only specifier and `safe` is the default,
        // because that's what `syn` does.
        if func.sig.unsafety != first_unsafety {
            return (
                first_unsafety,
                vec ![
                    syn::Error::new(
                        func.sig.ident.span(),
                        format!(
                            "all overloads must have the same safety (all `unsafe fn`, or all `fn`), \
                            got a mixed safety for '{}: {:?}' and '{}: {:?}'",
                            functions[0].sig.ident, first_unsafety, func.sig.ident, func.sig.unsafety,
                        ),
                    )
                    .to_compile_error(),
                ],
            );
        }
    }

    (first_unsafety, Vec::new())
}

/// Wraps `call` in an `unsafe` block if the overloads are unsafe.
/// Safe overloads are left unchanged, to avoid `unused_unsafe` warnings.
fn wrap_unsafe_call(
    // FIXME: we also need to handle `unsafe extern { safe fn ... }` correctly here, see bug #101.
    unsafety: Option<Token![unsafe]>,
    call: proc_macro2::TokenStream,
) -> proc_macro2::TokenStream {
    match unsafety {
        Some(syn::token::Unsafe { span: _ }) => quote! { unsafe { #call } },
        None => call,
    }
}

impl Parse for OverloadInput {
    /// Parse the input list of functions into different function kind variants.
    fn parse(input: ParseStream) -> Result<Self> {
        if input.peek(Token![impl]) {
            let item_impl: ItemImpl = input.parse()?;

            let self_ty = match &*item_impl.self_ty {
                Type::Path(type_path) => type_path
                    .path
                    .segments
                    .last()
                    .expect("valid paths have at least one segment")
                    .ident
                    .clone(),
                // FIXME: support `impl Trait for Type` overloads (#95). For now providing partial
                // output here would be more confusing than a fatal error, because we'd have to
                // ignore the `for Type`.
                self_ty => {
                    return Err(syn::Error::new(
                        item_impl.self_ty.span(),
                        format!(
                            "overload! impl block must use a plain type name, got '{}'",
                            self_ty.into_token_stream(),
                        ),
                    ));
                }
            };

            let functions = item_impl
                .items
                .into_iter()
                .map(|item| match item {
                    ImplItem::Fn(impl_fn) => Ok(ItemFn {
                        attrs: impl_fn.attrs,
                        vis: impl_fn.vis,
                        sig: impl_fn.sig,
                        block: Box::new(impl_fn.block),
                    }),
                    // We don't want to passthrough other items into the impl block (#94), because
                    // that is much less ergonomic.
                    _ => Err(syn::Error::new(
                        item.span(),
                        format!(
                            "overload! impl block may only contain fn items, got: '{}'",
                            item.into_token_stream(),
                        ),
                    )),
                })
                .collect::<Result<Vec<ItemFn>>>()?;

            Ok(OverloadInput::Methods { self_ty, functions })
        } else {
            let mut functions = Vec::new();
            while !input.is_empty() {
                match input.parse::<Item>() {
                    Ok(Item::Fn(func)) => functions.push(func),
                    Ok(non_fn_item) => {
                        return Err(syn::Error::new(
                            non_fn_item.span(),
                            format!(
                                "overload! impl block may only contain fn items, got: '{}'",
                                non_fn_item.into_token_stream(),
                            ),
                        ));
                    }
                    Err(e) => return Err(e),
                }
            }
            Ok(OverloadInput::Functions(functions))
        }
    }
}

/// Returns a unique trait name for the supplied function name.
fn trait_name_for(fn_name: &Ident) -> Ident {
    quote::format_ident!("{}Args", &fn_name.to_string().word_to_titlecase())
}

/// Returns a unique dispatch trait name for the supplied type and function name.
fn dispatch_trait_name_for(self_ty: &Ident, fn_name: &Ident) -> Ident {
    quote::format_ident!(
        "{}{}Receiver",
        // Use strings here, because `format_ident!` copies the span of an `Ident`.
        self_ty.to_string(),
        fn_name.to_string().word_to_titlecase(),
    )
}

/// Collects the argument types, names, and indices from a function signature.
fn collect_args(
    func: &ItemFn,
) -> (
    // FIXME: turn this into a vector of custom structs.
    Vec<proc_macro2::TokenStream>,
    Vec<proc_macro2::TokenStream>,
    Vec<proc_macro2::TokenStream>,
) {
    let mut arg_types = Vec::new();
    let mut arg_names = Vec::new();
    let mut arg_indices = Vec::new();

    let mut index = 0;
    for arg in &func.sig.inputs {
        if let FnArg::Typed(pat_type) = arg {
            let ty = &pat_type.ty;
            arg_types.push(quote! { #ty });

            let arg_name = if let Pat::Ident(pat_ident) = &*pat_type.pat {
                let ident = &pat_ident.ident;
                quote! { #ident }
            } else {
                quote! { _arg }
            };
            arg_names.push(arg_name);

            let idx = Index::from(index);
            arg_indices.push(quote! { self.#idx });
            index += 1;
        }
    }

    (arg_types, arg_names, arg_indices)
}

/// Returns the output type for a function signature, replacing the default type with `()`.
fn output_ty_for(func: &ItemFn) -> proc_macro2::TokenStream {
    match &func.sig.output {
        ReturnType::Default => quote! { () },
        ReturnType::Type(_, ty) => quote! { #ty },
    }
}

/// Transforms a list of argument types into a single tuple type containing those types.
fn tuple_ty_for(arg_types: &[proc_macro2::TokenStream]) -> proc_macro2::TokenStream {
    if arg_types.is_empty() {
        quote! { () }
    } else {
        quote! { (#(#arg_types),*,) }
    }
}

/// Generates the overladed trait code for a list of free functions.
fn generate_free_functions(functions: Vec<ItemFn>) -> TokenStream {
    let (fn_name, fn_name_error) = check_overload_names(&functions);
    let trait_name = trait_name_for(fn_name);

    // Check all the overloads have the same safety, if not, add an error to the (incorrect)
    // generated code.
    let (unsafety, unsafety_error) = check_overload_unsafety(&functions);
    let dispatch_call = wrap_unsafe_call(unsafety, quote! { args.call() });

    let mut impls = Vec::new();
    for func in &functions {
        let (arg_types, arg_names, arg_indices) = collect_args(func);
        let output_ty = output_ty_for(func);
        let tuple_ty = tuple_ty_for(&arg_types);
        let block = &func.block;

        impls.push(quote! {
            impl #trait_name for #tuple_ty {
                type Output = #output_ty;
                #unsafety fn call(self) -> Self::Output {
                    #(let #arg_names = #arg_indices;)*
                    #block
                }
            }
        });
    }

    let generated = quote! {
        #[diagnostic::on_unimplemented(
            message = "missing overload for arguments `{Self}`",
            label = "the argument types `{Self}` do not match any overload",
            note = "check for missing or extra arguments, and check argument types",
            note = "consider adding a new overload in the overload! {{ ... }} block",
        )]
        trait #trait_name: std::marker::Tuple {
            type Output;
            #unsafety fn call(self) -> Self::Output;
        }

        #(#unsafety_error)*
        #(#fn_name_error)*

        #(#impls)*

        #unsafety fn #fn_name<T: #trait_name>(#[rustc_splat] args: T) -> T::Output {
            #dispatch_call
        }
    };

    generated.into()
}

/// The kind of receiver for a method or associated function.
#[derive(Copy, Clone, PartialEq, Eq)]
enum ReceiverKind {
    /// self
    Owned,
    /// &self
    Ref,
    /// &mut self
    RefMut,
    /// An associated function with no receiver.
    NoReceiver,
    /// A set of overloads with both &self and &mut self.
    MixedRefs,
}

impl ReceiverKind {
    /// Returns the receiver kind for a function argument.
    /// This should be the first argument of the function, which is the only argument that can be
    /// a receiver.
    /// FIXME: take an iterator here, so we can ensure it's the first argument.
    fn from_args(r: &Option<&FnArg>) -> Self {
        match r {
            Some(FnArg::Receiver(r)) => {
                if r.reference.is_some() {
                    if r.mutability.is_some() {
                        Self::RefMut
                    } else {
                        Self::Ref
                    }
                } else {
                    Self::Owned
                }
            }
            None | Some(FnArg::Typed(_)) => Self::NoReceiver,
        }
    }
}

impl fmt::Debug for ReceiverKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ReceiverKind::Owned => write!(f, "self"),
            ReceiverKind::Ref => write!(f, "&self"),
            ReceiverKind::RefMut => write!(f, "&mut self"),
            ReceiverKind::NoReceiver => write!(f, "(no self argument)"),
            ReceiverKind::MixedRefs => write!(f, "&self and &mut self"),
        }
    }
}

/// Generates the overladed trait code for a list of methods or associated functions.
fn generate_methods(self_ty: Ident, functions: Vec<ItemFn>) -> TokenStream {
    let (fn_name, fn_name_error) = check_overload_names(&functions);
    let trait_name = trait_name_for(fn_name);

    // Check all the receiver kinds are compatible, if not, add an error to the (incorrect)
    // generated code.
    let (receiver_kind, receiver_kind_error) = check_overload_receiver_kind(&functions);

    // Check all the overloads have the same safety, if not, add an error to the (incorrect)
    // generated code.
    let (unsafety, unsafety_error) = check_overload_unsafety(&functions);

    // Generate fragments used to generate the trait impmentation.
    // The generic type used for the `this` argument pseudo-receiver.
    let this_generic_ty = match receiver_kind {
        ReceiverKind::RefMut => quote! { , this: &mut R },
        ReceiverKind::Ref => quote! { , this: &R },
        ReceiverKind::Owned => quote! { , this: R },
        ReceiverKind::NoReceiver => quote! {},
        // `R` is already a reference.
        ReceiverKind::MixedRefs => quote! { , this: R },
    };

    let mut impls = Vec::new();
    let mut hidden_methods = Vec::new();

    for (i, func) in functions.iter().enumerate() {
        let (arg_types, arg_names, arg_indices) = collect_args(func);
        let output_ty = output_ty_for(func);
        let tuple_ty = tuple_ty_for(&arg_types);
        let block = &func.block;

        // The concrete type used for `R`. Mixed overloads can have the same argument types, so `R`
        // includes the reference, otherwise their impls would conflict.
        //
        // FIXME: calling a `&self` overload on a `&mut` reference needs explicit `&*reference`,
        // because method lookup picks the `&mut` dispatch method instead (#96).
        let receiver_ty = match func.sig.inputs.first() {
            Some(FnArg::Receiver(recv)) if receiver_kind == ReceiverKind::MixedRefs => {
                let mutability = recv.mutability;
                quote! { &#mutability #self_ty }
            }
            _ => quote! { #self_ty },
        };

        // The concrete type used for the `this` argument pseudo-receiver.
        let this_concrete_ty = match receiver_kind {
            ReceiverKind::RefMut => quote! { , this: &mut #self_ty },
            ReceiverKind::Ref => quote! { , this: &#self_ty },
            ReceiverKind::Owned => quote! { , this: #self_ty },
            ReceiverKind::NoReceiver => quote! {},
            ReceiverKind::MixedRefs => quote! { , this: #receiver_ty },
        };

        // The declaration receiver for the current function, already comes with &/&mut.
        let func_receiver = match func.sig.inputs.first() {
            Some(FnArg::Receiver(r)) => quote! { #r, },
            _ => quote! {},
        };
        // The receiver variable/type in the caller, either `this.` or the `Self::` type for
        // no receiver.
        let caller_receiver = match receiver_kind {
            ReceiverKind::RefMut
            | ReceiverKind::Ref
            | ReceiverKind::Owned
            | ReceiverKind::MixedRefs => quote! { this. },
            ReceiverKind::NoReceiver => quote! { #self_ty:: },
        };

        // The hidden impl method name for the current function.
        let hidden_name = quote::format_ident!("__{}_impl_{}", fn_name, i);
        hidden_methods.push(quote! {
            #unsafety fn #hidden_name(#func_receiver #(#arg_names: #arg_types),*) -> #output_ty {
                #block
            }
        });

        // The call to the hidden impl method, which is unsafe if the overloads are unsafe.
        let hidden_call = wrap_unsafe_call(
            unsafety,
            quote! { #caller_receiver #hidden_name(#(#arg_names),*) },
        );

        // The full trait impl for this specific function overload.
        impls.push(quote! {
            impl #trait_name<#receiver_ty> for #tuple_ty {
                type Output = #output_ty;
                #unsafety fn call(self #this_concrete_ty) -> Self::Output {
                    #(let #arg_names = #arg_indices;)*
                    #hidden_call
                }
            }
        });
    }

    // The receiver for the overload dispatch function, its comma, and the receiver variable passed
    // to it in the caller (either `self` or no argument for associated functions).
    let (receiver, receiver_comma, self_arg) = match functions[0].sig.inputs.first() {
        Some(FnArg::Receiver(_)) if receiver_kind == ReceiverKind::MixedRefs => {
            (quote! { self }, quote! { , }, quote! { self })
        }
        Some(FnArg::Receiver(r)) => (quote! { #r }, quote! { , }, quote! { self }),
        _ => (quote! {}, quote! {}, quote! {}),
    };
    let dispatch_call = wrap_unsafe_call(unsafety, quote! { args.call(#self_arg) });
    let dispatch_fn = quote! {
        #unsafety fn #fn_name<T: #trait_name<Self>>(#receiver #receiver_comma #[rustc_splat] args: T) -> T::Output {
            #dispatch_call
        }
    };

    let (inherent_dispatch_fn, dispatch_trait, receiver_note) =
        if receiver_kind == ReceiverKind::MixedRefs {
            let dispatch_trait_name = dispatch_trait_name_for(&self_ty, fn_name);
            let dispatch_trait = quote! {
                trait #dispatch_trait_name: Sized {
                    #dispatch_fn
                }

                impl #dispatch_trait_name for &#self_ty {}
                impl #dispatch_trait_name for &mut #self_ty {}
            };

            // The argument can be correct for an overload with the other receiver.
            let note = format!(
                "this call only checks `{{R}}` overloads, choose a different receiver with \
                `(&mut value).{fn_name}(...)` or `(&*reference).{fn_name}(...)`",
            );
            (quote! {}, dispatch_trait, quote! { note = #note, })
        } else {
            (dispatch_fn, quote! {}, quote! {})
        };

    let generated = quote! {
        #[diagnostic::on_unimplemented(
            message = "missing overload for arguments `{Self}`",
            label = "the argument types `{Self}` do not match any overload",
            note = "check for missing or extra arguments, and check argument types",
            note = "consider adding a new overload in the overload! {{ ... }} block",
            #receiver_note
        )]
        trait #trait_name<R>: std::marker::Tuple {
            type Output;
            #unsafety fn call(self #this_generic_ty) -> Self::Output;
        }

        #(#unsafety_error)*
        #(#fn_name_error)*
        #(#receiver_kind_error)*

        #(#impls)*

        impl #self_ty {
            #(#hidden_methods)*

            #inherent_dispatch_fn
        }

        #dispatch_trait
    };

    generated.into()
}

/// The main proc macro entry point.
#[proc_macro]
pub fn overload(input: TokenStream) -> TokenStream {
    // Parse the input list of functions into different function kind variants, then generate
    // the overloads for them.
    match parse_macro_input!(input as OverloadInput) {
        OverloadInput::Functions(functions) => generate_free_functions(functions),
        OverloadInput::Methods { self_ty, functions } => generate_methods(self_ty, functions),
    }
}
