//! Derive macros for Aether's extractor traits.
//!
//! They exist so a custom extractor is a struct declaration instead of a hand-written trait
//! impl. The generated code follows the same contract the framework states for handler
//! arguments:
//!
//! * `#[derive(FromRequestParts)]` requires every field to implement `FromRequestParts`.
//! * `#[derive(FromRequest)]` requires every field but the last to implement
//!   `FromRequestParts`, and the last to implement `FromRequest` (it consumes the request).
//!
//! Only structs with named fields are supported; a tuple struct has no field names to report
//! in an error, and the rule above is stated per field.

use proc_macro::TokenStream;
use quote::quote;
use syn::{Data, DeriveInput, Fields, parse_macro_input};

/// Derives `aether::extract::FromRequestParts` for a struct whose fields are all extractors
/// that borrow the request.
#[proc_macro_derive(FromRequestParts)]
pub fn derive_from_request_parts(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    expand(&input, Mode::Parts)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Derives `aether::extract::FromRequest` for a struct whose last field consumes the request.
#[proc_macro_derive(FromRequest)]
pub fn derive_from_request(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    expand(&input, Mode::Request)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Parts,
    Request,
}

fn expand(input: &DeriveInput, mode: Mode) -> syn::Result<proc_macro2::TokenStream> {
    let name = &input.ident;
    let fields = named_fields(input)?;
    if mode == Mode::Request && fields.is_empty() {
        return Err(syn::Error::new_spanned(
            name,
            "FromRequest needs at least one field: the last field consumes the request",
        ));
    }

    let mut generics = input.generics.clone();
    add_predicates(&mut generics, &fields, mode);
    let (impl_generics, ty_generics, where_clause) = generics.split_for_impl();

    let idents: Vec<&syn::Ident> = fields.iter().map(|(ident, _)| ident).collect();
    let types: Vec<&syn::Type> = fields.iter().map(|(_, ty)| ty).collect();

    match mode {
        Mode::Parts => Ok(quote! {
            impl #impl_generics ::aether::extract::FromRequestParts for #name #ty_generics #where_clause {
                fn from_parts(
                    ctx: &::aether::app::RequestContext,
                ) -> ::core::result::Result<Self, ::aether::prelude::Response> {
                    ::core::result::Result::Ok(Self {
                        #(#idents: <#types as ::aether::extract::FromRequestParts>::from_parts(ctx)?,)*
                    })
                }
            }
        }),
        Mode::Request => {
            let last = idents.len() - 1;
            let parts_idents = &idents[..last];
            let parts_types = &types[..last];
            let last_ident = idents[last];
            let last_type = types[last];
            Ok(quote! {
                impl #impl_generics ::aether::extract::FromRequest for #name #ty_generics #where_clause {
                    fn from_request(
                        ctx: ::aether::app::RequestContext,
                    ) -> ::core::result::Result<Self, ::aether::prelude::Response> {
                        #(
                            let #parts_idents =
                                <#parts_types as ::aether::extract::FromRequestParts>::from_parts(&ctx)?;
                        )*
                        let #last_ident =
                            <#last_type as ::aether::extract::FromRequest>::from_request(ctx)?;
                        ::core::result::Result::Ok(Self { #(#idents,)* })
                    }
                }
            })
        }
    }
}

fn named_fields(input: &DeriveInput) -> syn::Result<Vec<(syn::Ident, syn::Type)>> {
    match &input.data {
        Data::Struct(data) => match &data.fields {
            Fields::Named(named) => Ok(named
                .named
                .iter()
                .map(|field| {
                    (
                        field.ident.clone().expect("named field has an ident"),
                        field.ty.clone(),
                    )
                })
                .collect()),
            _ => Err(syn::Error::new_spanned(
                input,
                "derive supports structs with named fields only",
            )),
        },
        _ => Err(syn::Error::new_spanned(
            input,
            "derive supports structs only",
        )),
    }
}

/// States the bound each field must satisfy, so a generic field is checked by the impl rather
/// than only at its first call site.
fn add_predicates(generics: &mut syn::Generics, fields: &[(syn::Ident, syn::Type)], mode: Mode) {
    let last = fields.len().saturating_sub(1);
    let where_clause = generics.make_where_clause();
    for (index, (_, ty)) in fields.iter().enumerate() {
        let predicate: syn::WherePredicate = if mode == Mode::Request && index == last {
            syn::parse_quote!(#ty: ::aether::extract::FromRequest)
        } else {
            syn::parse_quote!(#ty: ::aether::extract::FromRequestParts)
        };
        where_clause.predicates.push(predicate);
    }
}
