extern crate proc_macro;

use darling::FromDeriveInput;
use proc_macro::TokenStream;
#[macro_use]
extern crate syn;
#[macro_use]
extern crate darling;
#[macro_use]
extern crate quote;

mod expand;

#[proc_macro_derive(Converter, attributes(converter))]
pub fn derive(input: TokenStream) -> TokenStream {
    let ast = parse_macro_input!(input as syn::DeriveInput);
    let opts = match expand::Options::from_derive_input(&ast) {
        Ok(val) => val,
        Err(err) => {
            return err.write_errors().into();
        }
    };
    quote!(#opts).into()
}
