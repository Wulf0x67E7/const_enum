use const_enum::{RawEnum, StrEnum, VariantArray};

#[derive(Debug, PartialEq, Eq, RawEnum, StrEnum, VariantArray)]
#[repr(u8)]
pub enum Foo {
    A = 0,
    B = 1,
    C = 2,
    D = Self::B as u8 | Self::C as u8,
}

#[test]
fn simple() {
    assert_eq!(Foo::VARIANTS, [Foo::A, Foo::B, Foo::C, Foo::D]);

    assert_eq!(Foo::A_RAW, 0);
    assert_eq!(Foo::A.into_raw(), 0);
    assert_eq!(Foo::from_raw(0), Foo::A);
    assert_eq!(Foo::D_RAW, 3);
    assert_eq!(Foo::D.into_raw(), 3);
    assert_eq!(Foo::from_raw(3), Foo::D);
    assert_eq!(Foo::try_from_raw(5), None);

    assert_eq!(Foo::A_STR, "A");
    assert_eq!(Foo::A.into_str(), "A");
    assert_eq!(Foo::from_str("A"), Foo::A);
    assert_eq!(Foo::try_from_str("FA"), None);
    assert_eq!(Foo::try_from_str("AA"), None);
    assert_eq!(Foo::try_from_str("E"), None);
}
