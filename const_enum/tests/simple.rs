use const_enum::{RawEnum, StrEnum, VariantArray, VariantMinMaxRaw, VariantMinMaxStr};

#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    RawEnum,
    StrEnum,
    VariantArray,
    VariantMinMaxRaw,
    VariantMinMaxStr,
)]
#[repr(u8)]
enum Foo {
    Z = 0,
    B = 1,
    ZA = 2,
    DZ = Self::B as u8 | Self::ZA as u8,
}

#[test]
fn simple() {
    assert_eq!(
        const { Foo::variant_array() },
        &[Foo::Z, Foo::B, Foo::ZA, Foo::DZ]
    );
    assert_eq!(
        <Foo as VariantArray>::variant_array(),
        &[Foo::Z, Foo::B, Foo::ZA, Foo::DZ]
    );

    assert_eq!(Foo::MIN_RAW, 0);
    assert_eq!(Foo::MAX_RAW, 3);

    assert_eq!(Foo::MIN_STR, "B");
    assert_eq!(Foo::MAX_STR, "ZA");

    assert_eq!(Foo::Z_RAW, 0);
    assert_eq!(const { Foo::Z.into_raw() }, 0);
    assert_eq!(<Foo as RawEnum>::into_raw(Foo::Z), 0);
    assert_eq!(Foo::from_raw(0), Foo::Z);
    assert_eq!(Foo::DZ_RAW, 3);
    assert_eq!(Foo::DZ.into_raw(), 3);
    assert_eq!(Foo::from_raw(3), Foo::DZ);
    assert_eq!(Foo::try_from_raw(5), None);

    assert_eq!(Foo::Z_STR, "Z");
    assert_eq!(const { Foo::Z.into_str() }, "Z");
    assert_eq!(<Foo as StrEnum>::into_str(Foo::Z), "Z");
    assert_eq!(Foo::from_str("ZA"), Foo::ZA);
    assert_eq!(Foo::from_str("Z"), Foo::Z);
    assert_eq!(Foo::try_from_str("FZ"), None);
    assert_eq!(Foo::try_from_str("ZZ"), None);
    assert_eq!(Foo::try_from_str("E"), None);
}
