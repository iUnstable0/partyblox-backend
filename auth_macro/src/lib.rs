extern crate proc_macro;

use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, ItemFn};

#[proc_macro_attribute]
pub fn require_auth(_attr: TokenStream, item: TokenStream) -> TokenStream {
    let item_fn = parse_macro_input!(item as ItemFn);
    let fn_ident = &item_fn.sig.ident;

    let expanded = quote! {
        #item_fn

        impl #fn_ident {
            fn requires_authentication(&self) -> bool {
                true
            }
        }
    };

    TokenStream::from(expanded)
}
