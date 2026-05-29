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
        impl ::const_enum_traits::VariantArray for #t {
            fn variant_array() -> &'static [Self] {
                const { Self::variant_array() }
            }
        }
        impl #t {
            pub const fn variant_array()-> &'static [Self; #count] {
                &[#(#variants),*]
            }
        }
    }
}

fn variant_minmax_raw(structure: Structure) -> TokenStream {
    let t = &structure.ast().ident;
    let Some(attr) = structure.ast().attrs.iter().find(|attr| {
        attr.path()
            .get_ident()
            .is_some_and(|ident| ident.to_string() == "repr")
    }) else {
        return quote! {compile_error!("VariantMinMaxRaw: repr must be a numeric primitive type")};
    };
    let Ok(primitive) = attr.parse_args::<Ident>() else {
        return quote! {compile_error!("VariantMinMaxRaw: repr must be a numeric primitive type")};
    };
    quote! {
        impl #t where #t: ::const_enum_traits::VariantArray + ::const_enum_traits::RawEnum {
            pub const MIN_RAW: #primitive = {
                let variants = Self::variant_array();
                let mut i = 1;
                let mut min = 0;
                while i < variants.len() {
                    if variants[i].into_raw() < variants[min].into_raw() {
                        min = i;
                    }
                    i += 1;
                }
                variants[min].into_raw()
            };
            pub const MAX_RAW: #primitive = {
                let variants = Self::variant_array();
                let mut i = 1;
                let mut max = 0;
                while i < variants.len() {
                    if variants[i].into_raw() > variants[max].into_raw() {
                        max = i;
                    }
                    i += 1;
                }
                variants[max].into_raw()
            };
        }
    }
}

fn variant_minmax_str(structure: Structure) -> TokenStream {
    let t = &structure.ast().ident;

    quote! {
        impl #t where #t: ::const_enum_traits::VariantArray + ::const_enum_traits::StrEnum {
            const fn str_cmp(lhs: &str, rhs: &str) -> ::std::cmp::Ordering {
                use ::std::cmp::Ordering::*;
                let (lhs, rhs) = (lhs.as_bytes(), rhs.as_bytes());
                let len = if lhs.len() <= rhs.len() {
                    lhs.len()
                } else {
                    rhs.len()
                };
                let mut i = 0;
                while i < len && lhs[i] == rhs[i] {
                    i += 1;
                }
                if i == len {
                    if lhs.len() < rhs.len() {
                        Less
                    } else if lhs.len() > rhs.len() {
                        Greater
                    } else {
                        Equal
                    }
                } else if lhs[i] < rhs[i] {
                    Less
                } else if lhs[i] > rhs[i] {
                    Greater
                } else {
                    Equal
                }
            }
            pub const MIN_STR: &'static str = {
                let variants = Self::variant_array();
                let mut i = 1;
                let mut min = 0;
                while i < variants.len() {
                    if matches!(Self::str_cmp(variants[i].into_str(), variants[min].into_str()), ::std::cmp::Ordering::Less) {
                        min = i;
                    }
                    i += 1;
                }
                variants[min].into_str()
            };
            pub const MAX_STR: &'static str = {
                let variants = Self::variant_array();
                let mut i = 1;
                let mut max = 0;
                while i < variants.len() {
                    if matches!(Self::str_cmp(variants[i].into_str(), variants[max].into_str()), ::std::cmp::Ordering::Greater) {
                        max = i;
                    }
                    i += 1;
                }
                variants[max].into_str()
            };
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
        impl ::const_enum_traits::RawEnum for #t {
            type Raw = #primitive;
            fn into_raw(self) -> Self::Raw {
                Self::into_raw(self)
            }
            fn from_raw(raw: Self::Raw) -> Self {
                Self::from_raw(raw)
            }
            fn try_from_raw(raw: Self::Raw) -> Option<Self> {
                Self::try_from_raw(raw)
            }
        }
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
        impl ::const_enum_traits::StrEnum for #t {
            fn into_str(self) -> &'static str {
                Self::into_str(self)
            }
            fn from_str(str: &'static str) -> Self {
                Self::from_str(str)
            }
            fn try_from_str(str: &'static str) -> Option<Self> {
                Self::try_from_str(str)
            }
        }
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
decl_derive!([VariantMinMaxRaw] => variant_minmax_raw);
decl_derive!([VariantMinMaxStr] => variant_minmax_str);
decl_derive!([RawEnum] => raw_enum);
decl_derive!([StrEnum] => str_enum);
