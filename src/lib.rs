use proc_macro2::{Span, TokenStream};
use quote::quote;
use syn::Ident;
use synstructure::{Structure, decl_derive};

fn variant_array(structure: Structure) -> TokenStream {
    let t = &structure.ast().ident;
    let variants = structure
        .variants()
        .iter()
        .map(|vi| {
            vi.construct(|_, _| quote! {compile_error!("VariantArray: all variants must be empty")})
        })
        .collect::<Vec<_>>();
    let count = variants.len();
    quote! {
        impl #t {
            pub const VARIANTS: [Self; #count] = [#(#variants),*];
        }
    }
}

fn raw_enum(structure: Structure) -> TokenStream {
    let t = &structure.ast().ident;
    let Some(attr) = structure.ast().attrs.iter().find(|attr| {
        attr.path()
            .get_ident()
            .is_some_and(|ident| ident.to_string() == "repr")
    }) else {
        return quote! {compile_error!("RawEnum: repr must be a numeric primitive type")};
    };
    let Ok(primitive) = attr.parse_args::<Ident>() else {
        return quote! {compile_error!("RawEnum: repr must be a numeric primitive type")};
    };

    let variant_consts = structure
        .variants()
        .iter()
        .map(|vi| {
            let name = Ident::new(
                &format!("{}_RAW", vi.ast().ident.to_string().to_uppercase()),
                Span::call_site(),
            );
            let value =
                vi.construct(|_, _| quote! {compile_error!("RawEnum: all variants must be empty")});
            quote! {
                #[inline]
                pub const #name: #primitive = #value.into_raw();
            }
        })
        .collect::<Vec<_>>();
    let from_arms = structure
        .variants()
        .iter()
        .map(|vi| {
            let name = Ident::new(
                &format!("{}_RAW", vi.ast().ident.to_string().to_uppercase()),
                Span::call_site(),
            );
            let value =
                vi.construct(|_, _| quote! {compile_error!("RawEnum: all variants must be empty")});
            quote! {
                Self::#name => Some(#value),
            }
        })
        .collect::<Vec<_>>();

    quote! {
        impl #t {
            #(#variant_consts)*
            #[inline]
            pub const fn into_raw(self) -> #primitive {
                self as #primitive

            }
            #[inline]
            pub const fn from_raw(raw: #primitive) -> Self {
                if let Some(this) = Self::try_from_raw(raw) {
                    this
                }else{
                    panic!("No variant with discriminant");
                }
            }
            #[inline]
            pub const fn try_from_raw(raw: #primitive) -> Option<Self> {
                match raw {
                    #(#from_arms)*
                    _ => None,
                }
            }
        }
    }
}

fn str_enum(structure: Structure) -> TokenStream {
    let t = &structure.ast().ident;

    let variant_consts = structure
        .variants()
        .iter()
        .map(|vi| {
            let name = Ident::new(
                &format!("{}_STR", vi.ast().ident.to_string().to_uppercase()),
                Span::call_site(),
            );
            let value =
                vi.construct(|_, _| quote! {compile_error!("StrEnum: all variants must be empty")});
            quote! {
                #[inline]
                pub const #name: &str = #value.into_str();
            }
        })
        .collect::<Vec<_>>();
    let into_arms = structure
        .variants()
        .iter()
        .map(|vi| {
            let pat = vi.pat();
            let ident = vi.ast().ident;
            quote! {
                #pat => stringify!(#ident),
            }
        })
        .collect::<Vec<_>>();
    let from_arms = structure
        .variants()
        .iter()
        .map(|vi| {
            let name = Ident::new(
                &format!("{}_STR", vi.ast().ident.to_string().to_uppercase()),
                Span::call_site(),
            );
            let val =
                vi.construct(|_, _| quote! {compile_error!("StrEnum: all variants must be empty")});
            quote! {
                str_eq(str, Self::#name) { Some(#val) }
            }
        })
        .collect::<Vec<_>>();

    quote! {
        impl #t {
            #(#variant_consts)*
            #[inline]
            pub const fn into_str(self) -> &'static str {
                match self {
                    #(#into_arms)*
                }

            }
            #[inline]
            pub const fn from_str(str: &str) -> Self {
                if let Some(this) = Self::try_from_str(str) {
                    this
                }else{
                    panic!("No variant with identifier");
                }
            }
            #[inline]
            pub const fn try_from_str(str: &str) -> Option<Self> {
                const fn str_eq(lhs: &str, rhs: &str) -> bool {
                    let len = lhs.len();
                    if len != rhs.len() {
                        return false;
                    }
                    let (lhs, rhs) = (lhs.as_bytes(), rhs.as_bytes());
                    let mut i = 0;
                    while i < len {
                        if lhs[i] != rhs[i] {
                            return false;
                        }
                        i += 1;
                    }
                    true
                }
                #(if #from_arms else)*{
                    None
                }
            }
        }
    }
}

decl_derive!([VariantArray] => variant_array);
decl_derive!([RawEnum] => raw_enum);
decl_derive!([StrEnum] => str_enum);
