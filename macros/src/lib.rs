use proc_macro::TokenStream;

#[proc_macro_attribute]
pub fn generate_slint_struct(attr: TokenStream, item: TokenStream) -> TokenStream {
    println!("attr: \"{attr}\"");
    println!("item: \"{item}\"");
    let ast: syn::DeriveInput = syn::parse(item.clone()).unwrap();
    print!("ast: {:#?}", ast);
    item
}
