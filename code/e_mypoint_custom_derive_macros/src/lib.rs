use quote::quote;
use syn::{parse_macro_input, DataStruct, DeriveInput};

#[proc_macro_derive(Greetings)] 
pub fn derive_greetings(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let ast = parse_macro_input!(input as syn::DeriveInput);
    
    let name = &ast.ident;
    
    quote! {
        #[automatically_derived]
        impl #name {
            pub fn greet(&self) {
                println!("Hello from {}!", stringify!(#name))
            }
        }
    }.into()
}

#[proc_macro_derive(Ctor)]
pub fn derive(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let ast = parse_macro_input!(input as syn::DeriveInput);
    match derive_with_error_checks(&ast) {
        Ok(tokens) => tokens.into(),
        Err(err) => err.to_compile_error().into(),
    }
}

fn derive_with_error_checks(ast: &DeriveInput) -> Result<proc_macro2::TokenStream, syn::Error> {
    // 1. check for correct type (struct only)
    let ds = check_right_type(ast)?;

    // 2. generate constructor signature
    let params_sig = ds.fields.iter().map(|f| {
        let name = &f.ident;
        let ty = &f.ty;
        quote!(#name: #ty)
    });

    // 3. generate setters in Self block
    let ctor_setters = ds.fields.iter().map(|f| {
        let name = &f.ident;
        quote!(#name)
    });

    // 4. generate final token stream with impl block and ctor associated function
    let type_name = &ast.ident;
    Ok(quote::quote! {
        #[automatically_derived]
        impl #type_name {
            pub fn ctor(#(#params_sig),*) -> Self {
                Self { #(#ctor_setters),* }
            }
        }
    })
}

fn check_right_type(ast: &DeriveInput) -> Result<&syn::DataStruct, syn::Error> {
    match &ast.data {
        syn::Data::Struct(data_struct) => {
            check_right_type_struct(data_struct)?;
            Ok(data_struct)
        }
        syn::Data::Enum(data_enum) => {
            Err(syn::Error::new_spanned(
                data_enum.enum_token,
                "Ctor cannot be derived for enums",
            ))
        }
        syn::Data::Union(data_union) => {
            Err(syn::Error::new_spanned(
                data_union.union_token,
                "Ctor cannot yet derived for unions",
            ))
        }
    }
}

fn check_right_type_struct(data_struct: &DataStruct) -> Result<(), syn::Error> {
    match data_struct.fields {
        syn::Fields::Named(_) => { /* noop */} 
        syn::Fields::Unnamed(_) => return Err(syn::Error::new_spanned(
            data_struct.struct_token,
            "Ctor cannot be derived for tuple structs, yet",
        )),
        syn::Fields::Unit => 
        return Err(syn::Error::new_spanned(
            data_struct.struct_token,
            "Ctor cannot be derived for unit structs, use Default instead",
        )),
    }
    Ok(())
}