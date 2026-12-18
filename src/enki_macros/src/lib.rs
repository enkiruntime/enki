use proc_macro::TokenStream;
use quote::quote;
use syn::ItemFn;

#[proc_macro_attribute]
pub fn nam(_attr: TokenStream, item: TokenStream) -> TokenStream {
    let parsed_fn = match syn::parse::<ItemFn>(item.clone()) {
        Ok(f) => f,
        Err(_) => return item,
    };

    let expanded = quote! {
        #[unsafe(no_mangle)]
        #[allow(non_snake_case)]
        #parsed_fn
    };

    TokenStream::from(expanded)
}
