use std::borrow::Cow;
use std::vec::IntoIter;

use darling::util::{Flag, PathList};
use darling::{Error, FromMeta};
use proc_macro2::{Span, TokenStream};
use quote::{ToTokens, TokenStreamExt};
use syn::PathSegment;
use syn::{Generics, Ident, Path};

#[derive(Debug, Clone)]
enum VisibilityAttr {
    Public(Span),
    Private,
    Explicit(syn::Visibility),
    None,
}

impl VisibilityAttr {
    pub fn to_explicit_visibility(&self) -> Option<Cow<syn::Visibility>> {
        match self {
            Self::Public(span) => Some(Cow::Owned(syn::Visibility::Public(
                parse_quote_spanned! (*span=> pub),
            ))),
            Self::Private => Some(Cow::Owned(syn::Visibility::Inherited)),
            Self::Explicit(vis) => Some(Cow::Borrowed(vis)),
            Self::None => None,
        }
    }
}

impl Default for VisibilityAttr {
    fn default() -> Self {
        Self::None
    }
}

impl FromMeta for VisibilityAttr {
    fn from_list(items: &[darling::ast::NestedMeta]) -> darling::Result<Self> {
        #[derive(FromMeta)]
        struct VisibilityAttrInternal {
            public: Flag,
            private: Flag,
            vis: Option<syn::Visibility>,
        }

        let VisibilityAttrInternal {
            public,
            private,
            vis: explicit,
        } = VisibilityAttrInternal::from_list(items)?;

        let mut conflicts = Error::accumulator();

        if public.is_present() {
            if private.is_present() {
                conflicts.push(
                    Error::custom("`public` and `private` cannot be used together")
                        .with_span(&private.span()),
                );
            }

            if let Some(vis) = explicit {
                conflicts.push(
                    Error::custom("`public` and `vis` connot be used together").with_span(&vis),
                );
            }
            conflicts.finish_with(Self::Public(public.span()))
        } else if let Some(vis) = explicit {
            if private.is_present() {
                conflicts.push(
                    Error::custom("`vis` and `private` cannot be used together")
                        .with_span(&private.span()),
                );
            }
            conflicts.finish_with(Self::Explicit(vis))
        } else if private.is_present() {
            conflicts.finish_with(Self::Private)
        } else {
            conflicts.finish_with(Self::None)
        }
    }
}

#[derive(Debug, Clone, FromField)]
#[darling(attributes(converter))]
pub struct Field {
    ident: Option<Ident>,
    ty: syn::Type,
}

pub struct FieldWithDefaults<'a> {
    field: &'a Field,
}

impl<'a> FieldWithDefaults<'a> {
    pub fn from_token(&self) -> TokenStream {
        let ident = &self.field.ident;
        quote! { #ident: value.#ident, }
    }

    pub fn to_token(&self) -> TokenStream {
        let ident = &self.field.ident;
        quote! {
            builder.#ident(value.#ident);
        }
    }
}

pub struct FieldIter<'a>(IntoIter<&'a Field>);

impl<'a> Iterator for FieldIter<'a> {
    type Item = FieldWithDefaults<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        self.0.next().map(|field| FieldWithDefaults { field })
    }
}

#[derive(Debug, Clone, FromDeriveInput)]
#[darling(attributes(converter), supports(struct_named))]
pub struct Options {
    ident: Ident,

    crate_path: Option<Path>,

    generics: Generics,

    name: Ident,

    /// Additional traits to derive on the builder.
    #[darling(default)]
    derive: PathList,

    /// The paresed body of the dervived struct.
    data: darling::ast::Data<darling::util::Ignored, Field>,
}

impl Options {
    pub fn raw_fields(&self) -> Vec<&Field> {
        self.data
            .as_ref()
            .take_struct()
            .expect("only structs supported")
            .fields
    }

    pub fn fields(&self) -> FieldIter {
        FieldIter(self.raw_fields().into_iter())
    }

    pub fn builder_type(&self) -> Path {
        let ty = format_ident!("{}Builder", self.name);
        let crate_path = self.crate_path.clone();
        crate_path.map_or(Path::from(PathSegment::from(ty.clone())), |value| {
            let mut builder_ty = value.clone();
            builder_ty.segments.push(PathSegment::from(ty));
            builder_ty
        })
    }
}

impl<'a> ToTokens for Options {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        let obj_ty = &self.name;
        let self_ty = &self.ident;
        let builder_ty = self.builder_type();
        let bounded_generics = &self.generics;
        let (impl_generics, impl_ty_generics, impl_where_clause) =
            bounded_generics.split_for_impl();
        let (from_tokens, to_tokens): (Vec<TokenStream>, Vec<TokenStream>) = self
            .fields()
            .map(|item| (item.from_token(), item.to_token()))
            .unzip();
        eprintln!(
            "Debug: parsed from = {:?}, to = {:?}",
            quote! {#(#from_tokens)*}.to_string(),
            to_tokens.len()
        );
        tokens.append_all(quote!(
            impl #impl_generics From<#obj_ty> for #self_ty #impl_ty_generics
                #impl_where_clause
            {
                fn from(value: #obj_ty) -> Self {
                    Self {
                        #(#from_tokens)*
                    }
                }
            }

            impl #impl_generics From<#self_ty> for #obj_ty #impl_ty_generics
                #impl_where_clause
            {
                fn from(value: #self_ty) -> Self {
                    let mut builder = #builder_ty::create_empty();
                    #(#to_tokens)*
                    builder.build()
                }
            }
        ));
    }
}
