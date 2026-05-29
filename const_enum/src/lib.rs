pub use const_enum_derive::*;
pub trait VariantArray: Sized {
    fn variant_array() -> &'static [Self];
}
pub trait RawEnum: Sized {
    type Raw;
    fn into_raw(self) -> Self::Raw;
    fn from_raw(raw: Self::Raw) -> Self;
    fn try_from_raw(raw: Self::Raw) -> Option<Self>;
}
pub trait StrEnum: Sized {
    fn into_str(self) -> &'static str;
    fn from_str(str: &'static str) -> Self;
    fn try_from_str(str: &'static str) -> Option<Self>;
}
