use proc_macro2::{Ident, Span, TokenStream};
use quote::quote;

use crate::util::unsuffixed;

#[derive(Clone, Debug)]
pub enum Accessor {
    Reg(RegAccessor),
    Array(ArrayAccessor),
    ArrayElem(ArrayElemAccessor),
}

impl Accessor {
    /// Accessor method of a register block.
    ///
    /// `offset` is the byte offset of one register. An array accessor uses its own offset.
    pub fn tokens(&self, offset: u32) -> TokenStream {
        match self {
            Self::Reg(RegAccessor { doc, name, ty }) => {
                let offset = unsuffixed(offset);
                quote! {
                    #[doc = #doc]
                    #[inline(always)]
                    pub const fn #name(self) -> #ty {
                        unsafe { <#ty>::from_ptr(self.ptr.wrapping_add(#offset).cast()) }
                    }
                }
            }
            Self::Array(ArrayAccessor {
                doc,
                name,
                ty,
                offset,
                dim,
                increment,
                note,
            }) => {
                let name_iter = Ident::new(&format!("{name}_iter"), Span::call_site());
                let offset = unsuffixed(*offset);
                let dim = unsuffixed(*dim);
                let increment = unsuffixed(*increment);
                let note = note.as_ref().map(|note| {
                    quote! {
                        #[doc = ""]
                        #[doc = #note]
                    }
                });
                let item = quote! {
                    unsafe { <#ty>::from_ptr(self.ptr.wrapping_add(#offset + n * #increment).cast()) }
                };
                quote! {
                    #[doc = #doc]
                    #note
                    #[inline(always)]
                    pub const fn #name(self, n: usize) -> #ty {
                        #[allow(clippy::no_effect)]
                        [(); #dim][n];
                        #item
                    }
                    #[doc = "Iterator for array of:"]
                    #[doc = #doc]
                    #[inline(always)]
                    pub fn #name_iter(self) -> impl Iterator<Item = #ty> {
                        (0..#dim).map(move |n| #item)
                    }
                }
            }
            Self::ArrayElem(ArrayElemAccessor {
                doc,
                name,
                ty,
                basename,
                i,
            }) => {
                let i = unsuffixed(*i as u64);
                quote! {
                    #[doc = #doc]
                    #[inline(always)]
                    pub const fn #name(self) -> #ty {
                        self.#basename(#i)
                    }
                }
            }
        }
    }
}

#[derive(Clone, Debug)]
pub struct RegAccessor {
    pub doc: String,
    pub name: Ident,
    pub ty: syn::Type,
}

#[derive(Clone, Debug)]
pub struct ArrayAccessor {
    pub doc: String,
    pub name: Ident,
    pub ty: syn::Type,
    pub offset: u32,
    pub dim: u32,
    pub increment: u32,
    pub note: Option<String>,
}

#[derive(Clone, Debug)]
pub struct ArrayElemAccessor {
    pub doc: String,
    pub name: Ident,
    pub ty: syn::Type,
    pub basename: Ident,
    pub i: usize,
}
