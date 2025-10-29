# Composite Quote for Constructor

```rust
quote::quote! {
    #[automatically_derived]
    impl #type_name {
        pub fn ctor(#(#params_in_sig),*) -> Self {
            Self { #(#ctor_assignments),* }
        }
    }
}
```
